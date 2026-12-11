(() => {
  const el = id => document.getElementById(id);
  let stateRevision = -1;
  let themeRevision = -1;

  function counter(state) {
    if (state.revision < stateRevision) return;
    stateRevision = state.revision;
    el("counter").textContent = state.value;
  }
  function theme(state) {
    if (state.revision < themeRevision) return;
    themeRevision = state.revision;
    document.documentElement.dataset.theme = state.mode;
    el("theme").textContent = `Theme · ${state.mode}`;
  }
  function error(e) { el("response").textContent = `${e.code} · ${e.message}`; }
  studio.on("demo.counter.changed", state => {
    counter(state);
    el("event").textContent = `demo.counter.changed · ${state.value}`;
  });
  studio.on("app.theme.changed", state => {
    theme(state);
    el("event").textContent = `app.theme.changed · ${state.mode}`;
  });
  studio.on("studio.connection", async ({ connected }) => {
    el("connection").textContent = connected ? "Connected" : "Disconnected";
    el("connection").dataset.ready = connected;
    el("increment").disabled = el("send").disabled = !connected;
    if (!connected) return;
    try {
      const [state, info, appearance] = await Promise.all([
        studio.invoke("demo.getState"), studio.invoke("app.getInfo"), studio.invoke("app.getTheme"),
      ]);
      counter(state);
      theme(appearance);
      el("version").textContent = `${info.name} ${info.version} · IPC ${info.protocolVersion}`;
    } catch (e) { error(e); }
  });
  el("increment").addEventListener("click", async () => {
    try {
      const state = await studio.invoke("demo.increment");
      counter(state);
      el("response").textContent = `demo.increment · ${state.value}`;
    } catch (e) { error(e); }
  });
  el("echo-form").addEventListener("submit", async event => {
    event.preventDefault();
    try {
      const { message } = await studio.invoke("demo.echo", { message: el("message").value });
      el("response").textContent = message;
    } catch (e) { error(e); }
  });
})();
