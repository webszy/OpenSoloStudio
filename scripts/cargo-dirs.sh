# Sourced from the workspace root by dev.sh, build.sh and bundle.sh.
# Cargo can reuse a package fingerprint from another checkout of the same project.
workspace_root="$(pwd -P)"
metadata="$(cargo metadata --format-version=1 --no-deps)"
configured_target="$(jq -er .target_directory <<<"${metadata}")"
configured_build="$(jq -er .build_directory <<<"${metadata}")"
checkout="$(printf '%s' "${workspace_root}" | shasum -a 256 | cut -d ' ' -f 1)"
cache_subdir="opensolo-workspaces/${checkout}"
checkout_target="${configured_target}/${cache_subdir}"
export CARGO_BUILD_BUILD_DIR="${configured_build}/${cache_subdir}"
