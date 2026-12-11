(() => {
  const transport = window.studioTransport;
  const pending = new Map();
  const listeners = new Map();
  const prefix = crypto.getRandomValues(new Uint32Array(2)).join("-");
  const encoder = new TextEncoder();
  let sequence = 0;
  let connected = false;
  const fault = (code, message) => Object.assign(new Error(message), { code });

  function emit(name, payload) {
    for (const handler of [...(listeners.get(name) || [])]) {
      try { handler(payload); } catch { console.error("Studio event listener failed"); }
    }
  }

  function finish(id, error, result) {
    const entry = pending.get(id);
    if (!entry) return;
    pending.delete(id);
    clearTimeout(entry.timer);
    if (error) entry.reject(error);
    else entry.resolve(result);
  }

  function connection(online) {
    const changed = connected !== online;
    connected = online;
    if (!online) {
      for (const id of pending.keys()) finish(id, fault("DISCONNECTED", "Page disconnected"));
    }
    if (changed) emit("studio.connection", { connected: online });
  }

  function response(id, raw) {
    if (!pending.has(id)) return;
    try {
      const msg = JSON.parse(raw);
      // WebKit still correlates this refusal to the submitting promise when the
      // host cannot trust the request ID in the denied envelope.
      if (msg?.version === 1 && msg.id === null && msg.error?.code === "PERMISSION_DENIED" && !("result" in msg)) {
        finish(id, fault("PERMISSION_DENIED", "IPC permission denied"));
        return;
      }
      if (msg?.version !== 1 || msg.id !== id || ("result" in msg) === ("error" in msg)) {
        throw new Error();
      }
      if ("error" in msg) {
        if (typeof msg.error?.code !== "string" || typeof msg.error.message !== "string") throw new Error();
        finish(id, fault(msg.error.code, msg.error.message));
      } else {
        finish(id, null, msg.result);
      }
    } catch {
      finish(id, fault("INVALID_RESPONSE", "Invalid host response"));
    }
  }

  transport.attach({
    connection,
    event(raw) {
      if (!connected) return;
      let msg;
      try { msg = JSON.parse(raw); } catch { return; }
      if (msg?.version === 1 && ["demo.counter.changed", "app.theme.changed"].includes(msg.event)) {
        emit(msg.event, msg.payload);
      }
    },
  });

  window.studio = Object.freeze({
    get connected() { return connected; },
    async invoke(method, params = {}) {
      if (!connected) throw fault("DISCONNECTED", "Host is disconnected");
      if (pending.size >= 16) throw fault("BUSY", "Too many pending requests");
      const id = `${prefix}-${++sequence}`;
      let json;
      try { json = JSON.stringify({ version: 1, id, method, params }); }
      catch { throw fault("INVALID_REQUEST", "Request is not JSON"); }
      if (encoder.encode(json).byteLength > 16384) throw fault("INVALID_REQUEST", "Message too large");
      return new Promise((resolve, reject) => {
        const timer = setTimeout(() => finish(id, fault("TIMEOUT", "Request timed out")), 4000);
        pending.set(id, { resolve, reject, timer });
        try {
          Promise.resolve(transport.send(json)).then(
            raw => response(id, raw),
            () => finish(id, fault("DISCONNECTED", "Transport closed")),
          );
        } catch { finish(id, fault("DISCONNECTED", "Transport closed")); }
      });
    },
    on(event, handler) {
      if (!listeners.has(event)) listeners.set(event, new Set());
      listeners.get(event).add(handler);
    },
    off(event, handler) {
      const group = listeners.get(event);
      group?.delete(handler);
      if (!group?.size) listeners.delete(event);
    },
  });
  window.addEventListener("pagehide", () => {
    connection(false);
    listeners.clear();
  });
})();
