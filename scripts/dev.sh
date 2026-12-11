#!/usr/bin/env bash
# Run the unsandboxed development binary. Sandbox enforcement is the bundled app.
set -euo pipefail
cd "$(dirname "$0")/.."
exec cargo run -p opensolo-studio -- "$@"
