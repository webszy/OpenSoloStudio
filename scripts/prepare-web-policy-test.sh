#!/usr/bin/env bash
# Make a disposable, signed copy with fixed negative controls in the page.
set -euo pipefail
cd "$(dirname "$0")/.."

fixture="$(mktemp -d "${TMPDIR:-/tmp}/opensolo-policy.XXXXXX")/OpenSoloStudio.app"
ditto dist/OpenSoloStudio.app "$fixture"
resources="$fixture/Contents/Resources"
page="$resources/web/demo"
cp "$page/assets/workspace.svg" "$resources/outside.svg"
file_url="$(jq -rn --arg path "$resources/outside.svg" '"file://" + ($path | split("/") | map(@uri) | join("/"))')"

cat > "$page/index.html" <<'HTML'
<!doctype html>
<meta charset="utf-8">
<title>Local resource policy test</title>
<link rel="stylesheet" href="styles.css">
<main>
  <h1>Resource policy test</h1>
  <p><a href="https://offline-check.invalid/">Test external navigation</a></p>
  <ul id="results"></ul>
</main>
<script src="main.js"></script>
HTML
printf 'const fileURL = %s;\n' "$(jq -n --arg url "$file_url" '$url')" > "$page/main.js"
cat >> "$page/main.js" <<'JS'
const results = document.getElementById("results");
function record(text) {
  const item = document.createElement("li");
  item.textContent = text;
  results.appendChild(item);
}
document.addEventListener("securitypolicyviolation", event => {
  record(`Policy blocked ${event.effectiveDirective} · ${event.blockedURI}`);
});
for (const [label, url] of [
  ["Listed local image", "assets/workspace.svg"],
  ["Remote image", "https://offline-check.invalid/image.svg"],
  ["Unlisted local image", "opensolo://local/outside.svg"],
  ["File outside demo directory", fileURL],
]) {
  const image = new Image();
  image.onload = () => record(`${label} loaded (${image.naturalWidth}px)`);
  image.onerror = () => record(`${label} refused`);
  image.src = url;
}
fetch("https://offline-check.invalid/data").then(
  () => record("Remote fetch succeeded"), () => record("Remote fetch refused"),
);
JS
codesign --force --sign - --entitlements apps/macos/resources/Entitlements.plist "$fixture"
codesign --verify --strict "$fixture"
printf '%s\n' "$fixture"
