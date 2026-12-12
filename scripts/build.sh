#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/cargo-dirs.sh
exec cargo build --workspace --release "$@"
