// The WebKit reply promise belongs to the originating frame and document.
(() => {
  let session = null;
  let listener;
  let cancelHandshake;
  const channel = () => window.webkit?.messageHandlers?.studio;

  function disconnect() {
    session = null;
    cancelHandshake?.();
    cancelHandshake = undefined;
    listener?.connection(false);
  }

  window.studioTransport = Object.freeze({
    attach(callbacks) { listener = callbacks; },
    async connect(token) {
      disconnect();
      session = token;
      let timer;
      try {
        const reply = channel().postMessage([token, "ready"]);
        const deadline = new Promise((_, reject) => {
          cancelHandshake = () => reject(new Error("Disconnected during handshake"));
          timer = setTimeout(() => reject(new Error("Handshake timed out")), 4000);
        });
        const ack = await Promise.race([reply, deadline]);
        if (ack != null) throw new Error("Handshake rejected");
        if (session === token) listener.connection(true);
      } catch (error) {
        if (session === token) disconnect();
        throw error;
      } finally {
        clearTimeout(timer);
        if (session === token) cancelHandshake = undefined;
      }
    },
    async send(json) {
      const token = session;
      if (!token) throw new Error("Disconnected");
      try {
        return await channel().postMessage([token, json]);
      } catch (error) {
        if (session === token) disconnect();
        throw error;
      }
    },
    disconnect(token) {
      if (session === token) disconnect();
    },
    receive(token, packet) {
      if (session && session === token) listener.event(packet);
    },
  });
  window.addEventListener("pagehide", disconnect);
})();
