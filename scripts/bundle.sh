#!/usr/bin/env bash
# Build a release .app and sign it locally with the App Sandbox entitlement.
# This machine has no Developer ID or Apple Development certificate, so the
# signature is ad-hoc (`codesign -s -`) unless one of those identities exists.
set -euo pipefail
cd "$(dirname "$0")/.."

app_name="OpenSoloStudio"
bin_name="opensolo-studio"
root="$(pwd)"
app="${root}/dist/${app_name}.app"
entitlements="${root}/apps/macos/resources/Entitlements.plist"

executable="$(cargo build --release -p "${bin_name}" --bin "${bin_name}" \
  --message-format=json-render-diagnostics |
  jq -ner --arg bin "${bin_name}" 'last(inputs | select(
    .reason == "compiler-artifact" and .target.kind == ["bin"] and .target.name == $bin
  ) | .executable)')"
if [[ ! -f "${executable}" || ! -x "${executable}" ]]; then
  echo "Cargo did not produce an executable for ${bin_name}" >&2
  exit 1
fi

rm -rf "${app}"
mkdir -p "${app}/Contents/MacOS" "${app}/Contents/Resources"
cp "${executable}" "${app}/Contents/MacOS/${bin_name}"
cp "${root}/apps/macos/resources/Info.plist" "${app}/Contents/Info.plist"
cp "${entitlements}" "${app}/Contents/Resources/Entitlements.plist"
cp -R "${root}/apps/macos/resources/web" "${app}/Contents/Resources/"
chmod 755 "${app}/Contents/MacOS/${bin_name}"

identity="$(security find-identity -p codesigning -v \
  | awk -F '"' '/Developer ID Application|Apple Development/ { print $2; exit }')"
if [[ -z "${identity}" ]]; then
  echo "No Developer ID or Apple Development identity found. Using an ad-hoc signature."
  identity="-"
else
  echo "Signing with identity: ${identity}"
fi

# Hardened runtime is intentionally off. It is not required to apply the
# sandbox entitlement, and this environment has no signing identity that can
# carry the extra JIT entitlements a hardened GPUI process may need.
codesign --force --sign "${identity}" --entitlements "${entitlements}" "${app}"

echo "=== codesign verify ==="
codesign --verify --strict --verbose=2 "${app}"
echo "=== entitlements ==="
codesign -d --entitlements - "${app}"
echo "bundled: ${app}"
