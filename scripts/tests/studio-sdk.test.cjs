const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { webcrypto } = require('node:crypto');

// Execute the shipped scripts. Only WebKit's reply channel and clock are replaced.
function documentFixture() {
  const requests = [], timers = new Map(), lifecycle = new Map();
  let timerID = 0;
  const window = {
    crypto: webcrypto, TextEncoder, console,
    setTimeout(fn, delay) { timers.set(++timerID, { fn, delay }); return timerID; },
    clearTimeout(id) { timers.delete(id); },
    addEventListener(type, fn) { lifecycle.set(type, [...(lifecycle.get(type) || []), fn]); },
    webkit: { messageHandlers: { studio: { postMessage([token, body]) {
      if (body === 'ready') return Promise.resolve();
      return new Promise((resolve, reject) => requests.push({ token, body: JSON.parse(body), resolve, reject }));
    } } } },
  };
  window.window = window;
  const context = vm.createContext(window);
  for (const name of ['transports/wkwebview.js', 'studio.js']) {
    vm.runInContext(fs.readFileSync(path.join(__dirname, '../../apps/macos/resources/web/sdk', name), 'utf8'), context);
  }
  function answer(index, result) {
    const item = requests[index];
    item.resolve(JSON.stringify({ version: 1, id: item.body.id, result }));
  }
  return { window, sdk: window.studio, adapter: window.studioTransport, requests, timers, answer,
    unload(persisted = false) { for (const fn of lifecycle.get('pagehide')) fn({ persisted }); } };
}

const code = expected => e => e.code === expected;

test('concurrent requests match unique IDs when replies arrive in reverse', async () => {
  const { sdk, adapter, requests, answer } = documentFixture();
  await assert.rejects(sdk.invoke('demo.getState'), code('DISCONNECTED'));
  await adapter.connect('one');
  const a = sdk.invoke('demo.echo', { message: '中文 "\\\n🙂' });
  const b = sdk.invoke('app.getTheme');
  assert.notEqual(requests[0].body.id, requests[1].body.id);
  assert.equal(requests[0].body.params.message, '中文 "\\\n🙂');
  answer(1, 'dark'); answer(0, 'echo'); answer(0, 'duplicate');
  assert.deepEqual(await Promise.all([a,b]), ['echo','dark']);
});

test('mismatched ID, invalid envelope and host error', async () => {
  const { sdk, adapter, requests } = documentFixture();
  await adapter.connect('one');
  const a = sdk.invoke('a'), b = sdk.invoke('b');
  requests[0].resolve(JSON.stringify({version:1,id:requests[1].body.id,result:0}));
  requests[1].resolve(JSON.stringify({version:1,id:requests[1].body.id,result:0,error:{}}));
  await Promise.all([assert.rejects(a, code('INVALID_RESPONSE')),assert.rejects(b,code('INVALID_RESPONSE'))]);
  const c = sdk.invoke('unknown');
  requests[2].resolve(JSON.stringify({version:1,id:requests[2].body.id,error:{code:'METHOD_NOT_FOUND',message:'Unsupported IPC method'}}));
  await assert.rejects(c,code('METHOD_NOT_FOUND'));
});

test('timeout removes the request; late and duplicate replies cannot settle a later call', async () => {
  const { sdk, adapter, timers, answer } = documentFixture();
  await adapter.connect('one');
  const a = sdk.invoke('demo.getState');
  const [timer] = timers.values(); assert.equal(timer.delay,4000); timer.fn();
  await assert.rejects(a, code('TIMEOUT')); assert.equal(timers.size,0);
  const b = sdk.invoke('demo.getState'); answer(0,'old'); answer(1,'new'); assert.equal(await b,'new');
});

test('message size is in UTF-8 bytes and at most 16 calls are pending', async () => {
  const { sdk, adapter, requests, unload } = documentFixture();
  await adapter.connect('one');
  await assert.rejects(sdk.invoke('demo.echo',{message:'汉'.repeat(5500)}), code('INVALID_REQUEST'));
  const calls = Array.from({length:16}, () => sdk.invoke('demo.getState'));
  await assert.rejects(sdk.invoke('demo.getState'),code('BUSY')); assert.equal(requests.length,16);
  unload(); await Promise.all(calls.map(call => assert.rejects(call,code('DISCONNECTED'))));
});

test('events, unsubscribe, unload, reconnect and stale session isolation', async () => {
  const { sdk, adapter, unload, answer } = documentFixture();
  const events=[]; const listener = payload => events.push(payload.value);
  const packet = JSON.stringify({version:1,event:'demo.counter.changed',payload:{value:3}});
  await adapter.connect('old'); sdk.on('demo.counter.changed',listener);
  adapter.receive('old',packet); sdk.off('demo.counter.changed',listener); adapter.receive('old',packet);
  sdk.on('demo.counter.changed',listener); const old = sdk.invoke('demo.getState'); unload();
  await assert.rejects(old,code('DISCONNECTED')); assert.equal(sdk.connected,false);
  await adapter.connect('new'); adapter.receive('new',packet); // listeners from the unloaded document are gone
  sdk.on('demo.counter.changed',listener); adapter.receive('old',packet); adapter.receive('new',packet);
  const fresh = sdk.invoke('demo.getState'); answer(0,'obsolete'); answer(1,'fresh');
  assert.equal(await fresh,'fresh'); assert.deepEqual(events,[3,3]);
});

test('only a well-formed admission error may omit a trusted request ID', async () => {
  const { sdk, adapter, requests } = documentFixture();
  await adapter.connect('one');
  for (const [fields, expected] of [
    [{ error: { code: 'INVALID_REQUEST', message: 'Invalid IPC request' } }, 'INVALID_REQUEST'],
    [{ error: { code: 'PERMISSION_DENIED', message: 'IPC permission denied' } }, 'PERMISSION_DENIED'],
    [{ error: { code: 'PERMISSION_DENIED' } }, 'INVALID_RESPONSE'],
    [{ error: { code: 'INTERNAL_ERROR', message: 'Unexpected' } }, 'INVALID_RESPONSE'],
    [{ result: 1 }, 'INVALID_RESPONSE'],
    [{ result: 1, error: { code: 'INVALID_REQUEST', message: 'Unexpected' } }, 'INVALID_RESPONSE'],
  ]) {
    const call = sdk.invoke('demo.getState');
    requests.at(-1).resolve(JSON.stringify({ version: 1, id: null, ...fields }));
    await assert.rejects(call, code(expected));
  }
});

test('a cached document keeps its subscriptions and resumes with a fresh session', async () => {
  const { sdk, adapter, unload, answer } = documentFixture();
  const changes = [], counters = [];
  sdk.on('studio.connection', ({ connected }) => changes.push(connected));
  sdk.on('demo.counter.changed', ({ value }) => counters.push(value));
  await adapter.connect('before');
  const old = sdk.invoke('demo.getState');
  unload(true);
  await assert.rejects(old, code('DISCONNECTED'));
  await adapter.connect('after');
  const fresh = sdk.invoke('demo.getState');
  const event = JSON.stringify({ version: 1, event: 'demo.counter.changed', payload: { value: 2 } });
  adapter.receive('before', event);
  adapter.receive('after', event);
  answer(0, 'stale'); answer(1, 'current');
  assert.equal(await fresh, 'current');
  assert.deepEqual(changes, [true, false, true]);
  assert.deepEqual(counters, [2]);
});

test('revocation disconnects a live document and late revocation spares the new session', async () => {
  const { sdk, adapter, timers, answer } = documentFixture();
  await adapter.connect('first');
  const old = sdk.invoke('demo.getState');
  adapter.disconnect('first');
  await assert.rejects(old, code('DISCONNECTED'));
  assert.equal(timers.size, 0);
  await adapter.connect('next');
  const fresh = sdk.invoke('demo.getState');
  adapter.disconnect('first');
  answer(0, 'old'); answer(1, 'new');
  assert.equal(await fresh, 'new');
  assert.equal(sdk.connected, true);
});

test('leaving during the handshake releases the timer and ignores a late acknowledgement', async () => {
  const { window, sdk, adapter, timers, unload } = documentFixture();
  const channel = window.webkit.messageHandlers.studio;
  const original = channel.postMessage;
  let acknowledge;
  channel.postMessage = () => new Promise(resolve => { acknowledge = resolve; });
  const cancelled = assert.rejects(adapter.connect('leaving'));
  unload(true);
  channel.postMessage = original;
  await adapter.connect('restored');
  assert.equal(timers.size, 0);
  acknowledge();
  await cancelled;
  assert.equal(sdk.connected, true);
});

test('a closed WebKit channel disconnects the SDK and releases all pending calls', async () => {
  const { sdk, adapter, requests, timers } = documentFixture();
  await adapter.connect('active');
  const first = assert.rejects(sdk.invoke('demo.getState'), code('DISCONNECTED'));
  const second = assert.rejects(sdk.invoke('app.getTheme'), code('DISCONNECTED'));
  requests[0].reject(new Error('channel closed'));
  await first;
  assert.equal(sdk.connected, false);
  await second;
  assert.equal(timers.size, 0);
});
