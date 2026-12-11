// Executed only in a separately signed copy made by prepare-hybrid-test.sh.
(() => {
  const main = document.querySelector('main');
  const title = document.createElement('h1');
  title.textContent = 'WebKit acceptance';
  const results = document.createElement('ol');
  const reload = document.createElement('button');
  reload.textContent = 'Test document reload'; reload.disabled = true;
  main.replaceChildren(title, results, reload);
  let index = 0;
  const request = (method, params = {}) => JSON.stringify({version:1, id:`check-${++index}`, method, params});
  const raw = async (json, token = window.fixtureSession, handler = window.webkit.messageHandlers.studio) =>
    JSON.parse(await handler.postMessage([token, json]));

  function report(name, ok, detail = '') {
    const row = document.createElement('li');
    row.textContent = `${ok ? 'PASS' : 'FAIL'} · ${name}${detail ? ' · ' + detail : ''}`;
    results.appendChild(row);
  }
  async function check(name, run) {
    try { const ok = await run(); report(name, ok === true); }
    catch (e) { report(name, false, String(e)); }
  }
  studio.on('studio.connection', async ({ connected }) => {
    if (!connected) return;
    if (window.name) {
      const last = JSON.parse(window.name);
      await check('Previous document token rejected', async () =>
        (await raw(request('app.getInfo'), last.token)).error?.code === 'PERMISSION_DENIED');
      report('Pending promise cancelled on pagehide', last.code === 'DISCONNECTED', last.code);
      await check('New document reads Rust state', async () => Number.isInteger((await studio.invoke('demo.getState')).value));
      window.name = ''; return;
    }
    await check('Live WebKit replies matched out of order', async () => {
      const order = [];
      await Promise.all(['fixture-slow','fast','中文 "\\🙂'].map(async text => {
        const result = await studio.invoke('demo.echo', {message:text});
        if (result.message !== text) throw Error('Echo mismatch');
        order.push(text);
      }));
      return order[2] === 'fixture-slow';
    });
    const valid = request('app.getInfo');
    await check('Trusted main document accepted', async () => (await raw(valid)).result?.protocolVersion === 1);
    await check('Child frame refused with current token', async () => {
      const frame = document.createElement('iframe');
      frame.hidden = true; main.appendChild(frame);
      try {
        const handler = frame.contentWindow.webkit.messageHandlers.studio;
        return (await raw(valid, window.fixtureSession, handler)).error?.code === 'PERMISSION_DENIED';
      } finally { frame.remove(); }
    });
    await check('Wrong session refused', async () => (await raw(valid,'outdated')).error?.code === 'PERMISSION_DENIED');
    for (const [label, body, code] of [
      ['Malformed JSON', '{', 'INVALID_REQUEST'],
      ['Oversized UTF-8', request('demo.echo',{message:'汉'.repeat(6000)}), 'INVALID_REQUEST'],
      ['Unknown protocol', valid.replace('"version":1','"version":2'), 'UNSUPPORTED_VERSION'],
      ['Unknown method', request('demo.unknown'), 'METHOD_NOT_FOUND'],
      ['Invalid parameters', request('demo.increment',{amount:4}), 'INVALID_PARAMS'],
    ]) await check(label, async () => (await raw(body)).error?.code === code);
    await check('Request timeout with delayed WebKit reply', async () => {
      try { await studio.invoke('demo.echo',{message:'fixture-timeout'}); return false; }
      catch(e) { return e.code === 'TIMEOUT'; }
    });
    await check('Channel usable after timeout', async () => (await studio.invoke('app.getInfo')).protocolVersion === 1);
    const link = document.createElement('a'); link.href='https://offline-check.invalid/'; link.textContent='Test external navigation';
    main.append(' ',link); reload.disabled = false;
  });
  reload.onclick = () => {
    const record = {token:window.fixtureSession, code:'pending'};
    window.name = JSON.stringify(record);
    studio.invoke('demo.echo',{message:'fixture-timeout'}).catch(error => {
      record.code = error.code; window.name = JSON.stringify(record);
    });
    location.reload();
  };
})();
