// The WebKit reply promise belongs to the originating frame and document.
(() => {
  let session = null;
  let listener;
  const channel = () => window.webkit?.messageHandlers?.studio;

  function disconnect() {
    session = null;
    listener?.connection(false);
  }

  window.studioTransport = Object.freeze({
    attach(callbacks) { listener = callbacks; },
    async connect(token) {
      disconnect();
      session = token;
      let timer;
      try {
        const deadline = new Promise((_, reject) => {
          timer = setTimeout(() => reject(new Error("Handshake timed out")), 4000);
        });
        const ack = await Promise.race([channel().postMessage([token, "ready"]), deadline]);
        if (ack != null) throw new Error("Handshake rejected");
        if (session === token) listener.connection(true);
      } catch (error) {
        if (session === token) disconnect();
        throw error;
      } finally {
        clearTimeout(timer);
      }
    },
    send(json) {
      if (!session || !channel()) throw new Error("Disconnected");
      return channel().postMessage([session, json]);
    },
    receive(token, packet) {
      if (session && session === token) listener.event(packet);
    },
  });
  window.addEventListener("pagehide", disconnect);
})();
