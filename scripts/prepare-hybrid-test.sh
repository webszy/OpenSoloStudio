#!/usr/bin/env bash
# Run read-only origin checks and protocol probes against a disposable signed bundle.
set -euo pipefail
cd "$(dirname "$0")/.."
app="$(mktemp -d "${TMPDIR:-/tmp}/opensolo-hybrid.XXXXXX")/OpenSoloStudio.app"
ditto "${1:-dist/OpenSoloStudio.app}" "$app"
web="$app/Contents/Resources/web"
cat >> "$web/sdk/transports/wkwebview.js" <<'JS'
// Test copy only. Delay selected *real replies* after WebKit delivers them.
(() => {
  const transport = window.studioTransport;
  window.studioTransport = Object.freeze({ ...transport,
    connect(token) { window.fixtureSession = token; return transport.connect(token); },
    async send(json) {
      const result = await transport.send(json);
      const message = JSON.parse(json).params?.message;
      if (message === 'fixture-slow' || message === 'fixture-timeout') {
        await new Promise(resolve => setTimeout(resolve, message === 'fixture-slow' ? 150 : 4500));
      }
      return result;
    },
  });
})();
JS
cp scripts/tests/wk-fixture.js "$web/hybrid-demo/main.js"
cat > "$web/demo/main.js" <<'JS'
const section = document.createElement('h2');
section.textContent = window.webkit?.messageHandlers?.studio === undefined
  ? 'PASS · Ordinary WebView has no IPC handler' : 'FAIL · Unexpected privileged handler';
document.body.prepend(section);
JS
codesign --force --sign - --entitlements apps/macos/resources/Entitlements.plist "$app"
codesign --verify --strict "$app"
printf '%s\n' "$app"
