#!/usr/bin/env bash
# Run the unsandboxed development binary. Sandbox enforcement is the bundled app.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/cargo-dirs.sh
# A shared final path can be replaced between building and launching.
if [[ "${configured_target}" != "${workspace_root}/target" ]]; then
  export CARGO_TARGET_DIR="${checkout_target}"
fi
exec cargo run -p opensolo-studio -- "$@"
