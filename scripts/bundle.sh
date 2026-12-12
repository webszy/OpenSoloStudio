#!/usr/bin/env bash
# Build a release .app and sign it locally with the App Sandbox entitlement.
# This machine has no Developer ID or Apple Development certificate, so the
# signature is ad-hoc (`codesign -s -`) unless one of those identities exists.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/cargo-dirs.sh

app_name="OpenSoloStudio"
bin_name="opensolo-studio"
root="${workspace_root}"
app="${root}/dist/${app_name}.app"
entitlements="${root}/apps/macos/resources/Entitlements.plist"

executable="$(cargo build --locked --release \
  --target-dir "${checkout_target}" -p "${bin_name}" --bin "${bin_name}" \
  --message-format=json-render-diagnostics |
  jq -ner --arg bin "${bin_name}" 'last(inputs | select(
    .reason == "compiler-artifact" and .target.kind == ["bin"] and .target.name == $bin
  ) | .executable)')"
if [[ ! -f "${executable}" || ! -x "${executable}" ]]; then
  echo "Cargo did not produce an executable for ${bin_name}" >&2
  exit 1
fi

mkdir -p "${root}/dist"
stage="$(mktemp -d "${root}/dist/.bundle.XXXXXX")"
candidate="${stage}/${app_name}.app"
trap 'rm -rf "${stage}"' EXIT
mkdir -p "${candidate}/Contents/MacOS" "${candidate}/Contents/Resources"
cp "${executable}" "${candidate}/Contents/MacOS/${bin_name}"
cp "${root}/apps/macos/resources/Info.plist" "${candidate}/Contents/Info.plist"
cp "${entitlements}" "${candidate}/Contents/Resources/Entitlements.plist"
cp -R "${root}/apps/macos/resources/web" "${candidate}/Contents/Resources/"
chmod 755 "${candidate}/Contents/MacOS/${bin_name}"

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
codesign --force --sign "${identity}" --entitlements "${entitlements}" "${candidate}"

echo "=== codesign verify ==="
codesign --verify --strict --verbose=2 "${candidate}"
echo "=== entitlements ==="
codesign -d --entitlements - "${candidate}"

# Serialize replacement when two invocations finish signing the same checkout.
exec 9>"${root}/dist/.bundle.lock"
lockf 9
if [[ -e "${app}" ]]; then
  # Readers can launch or verify the old bundle right up to publication.
  # Both directories are on the same volume. A failed swap preserves both.
  /usr/bin/python3 - "${candidate}" "${app}" <<'PY'
import ctypes
import os
import sys

swap = ctypes.CDLL(None, use_errno=True).renamex_np
swap.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint]
swap.restype = ctypes.c_int
RENAME_SWAP = 0x00000002  # Darwin <stdio.h>
if swap(os.fsencode(sys.argv[1]), os.fsencode(sys.argv[2]), RENAME_SWAP) != 0:
    error = ctypes.get_errno()
    raise OSError(error, os.strerror(error))
PY
else
  mv "${candidate}" "${app}"
fi
echo "bundled: ${app}"
