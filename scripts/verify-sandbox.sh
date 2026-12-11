#!/usr/bin/env bash
# Run the signed app's sandbox file probe and require a container path.
# Launch the executable inside the signed bundle so its entitlements apply.
# `open(1)` does not return the process stdout.
set -euo pipefail
cd "$(dirname "$0")/.."

bundle_id="app.opensolostudio.macos"
app="dist/OpenSoloStudio.app"
bin="${app}/Contents/MacOS/opensolo-studio"

if [[ ! -x "${bin}" ]]; then
  echo "missing ${bin}; run scripts/bundle.sh first" >&2
  exit 1
fi

echo "=== codesign ==="
codesign --verify --strict --verbose=2 "${app}"
signed_entitlements="$(codesign -d --entitlements - --xml "${app}" | plutil -convert json -o - -- -)"
if ! jq -e '. == {"com.apple.security.app-sandbox": true, "com.apple.security.network.client": true}' <<<"${signed_entitlements}" >/dev/null; then
  echo "unexpected signed entitlements: ${signed_entitlements}" >&2
  exit 1
fi

echo "=== sandbox probe ==="
output="$(OPENSOLOSTUDIO_SANDBOX_PROBE=only "${bin}" 2>&1)" || {
  status=$?
  printf '%s\n' "${output}"
  echo "probe exit=${status}" >&2
  exit "${status}"
}
printf '%s\n' "${output}"

grep -q 'sandbox-probe: status=ok' <<<"${output}"
grep -q "/Library/Containers/${bundle_id}/" <<<"${output}"

file_path="$(awk -F= '/^sandbox-probe: file=/ { print substr($0, index($0, "=") + 1) }' <<<"${output}")"
if [[ -z "${file_path}" || ! -f "${file_path}" ]]; then
  echo "probe file is not readable outside the process: ${file_path}" >&2
  exit 1
fi
if [[ "$(cat "${file_path}")" != "opensolo-studio sandbox probe ok" ]]; then
  echo "probe file contents mismatch" >&2
  exit 1
fi
echo "sandbox probe passed: ${file_path}"
