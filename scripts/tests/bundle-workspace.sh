#!/usr/bin/env bash
# Exercise the real packager with two small packages of the same name and version.
set -euo pipefail
cd "$(dirname "$0")/../.."
root="$PWD"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/opensolo-bundle-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
export CARGO_TARGET_DIR="$tmp/shared target"
export CARGO_BUILD_BUILD_DIR="$tmp/shared intermediates"

make_workspace() {
  local dir="$tmp/checkout $1"
  mkdir -p "$dir/scripts" "$dir/apps/macos/src"
  cp "$root/scripts/"{cargo-dirs,dev,build,bundle}.sh "$dir/scripts/"
  cp "$root/Cargo.toml" "$dir/"
  cp -R "$root/apps/macos/resources" "$dir/apps/macos/"
  cat > "$dir/apps/macos/Cargo.toml" <<'TOML'
[package]
name = "opensolo-studio"
version.workspace = true
edition.workspace = true
publish.workspace = true
rust-version.workspace = true
TOML
  printf 'fn main() { println!("bundle-checkout-%s"); }\n' "$1" > "$dir/apps/macos/src/main.rs"
  (cd "$dir" && cargo generate-lockfile --offline)
}

bundle() {
  local dir="$tmp/checkout $1"
  "$dir/scripts/bundle.sh" > /dev/null
  if ! LC_ALL=C grep -aqF "bundle-checkout-$1" "$dir/dist/OpenSoloStudio.app/Contents/MacOS/opensolo-studio"; then
    echo "FAIL: checkout $1 packaged another workspace's executable" >&2
    return 1
  fi
}

check_checkout() {
  local dir="$tmp/checkout $1"
  test "$("$dir/scripts/dev.sh")" = "bundle-checkout-$1"
  "$dir/scripts/build.sh"
  test "$("$CARGO_TARGET_DIR/release/opensolo-studio")" = "bundle-checkout-$1"
  bundle "$1"
}

make_workspace A
check_checkout A
make_workspace B
check_checkout B
check_checkout A
echo "PASS: dev, release and signed bundles select the correct checkout after A/B/A builds"
"$tmp/checkout A/scripts/build.sh" --target-dir "$tmp/explicit target"
test "$("$tmp/explicit target/release/opensolo-studio")" = "bundle-checkout-A"
echo "PASS: build.sh honors an explicit release output directory"

bundle A &
first=$!
bundle A &
second=$!
wait "$first"
wait "$second"
previous="$tmp/checkout A/dist/OpenSoloStudio.app"
codesign --verify --strict "$previous"
echo "PASS: concurrent builds published one complete signed bundle"

mv "$tmp/checkout A/apps/macos/resources/web" "$tmp/withheld-web"
if "$tmp/checkout A/scripts/bundle.sh" > "$tmp/missing-resource.log" 2>&1; then
  echo "FAIL: packaging succeeded with missing web resources" >&2
  exit 1
fi
codesign --verify --strict "$previous"
test -s "$previous/Contents/Resources/web/hybrid-demo/index.html"
echo "PASS: a failed packaging attempt preserved the previous bundle"
