#!/usr/bin/env bash
set -euo pipefail

desktop_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_dir="$(dirname "$desktop_dir")"
target_dir="${CARGO_TARGET_DIR:-$repo_dir/target}"
mkdir -p "$target_dir"
export CARGO_TARGET_DIR="$(cd "$target_dir" && pwd)"

# Keep local account names and checkout paths out of downloadable binaries.
flag_separator=$'\x1f'
rust_flags=( "--remap-path-prefix=$HOME=/build-home"
             "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
             "--remap-path-prefix=$repo_dir=/src/reelsluice"
             "--remap-path-prefix=$CARGO_TARGET_DIR=/build" )
if [[ -z "${CARGO_ENCODED_RUSTFLAGS:-}" && -n "${RUSTFLAGS:-}" ]]; then
    read -r -a caller_flags <<< "$RUSTFLAGS"
    rust_flags=("${caller_flags[@]}" "${rust_flags[@]}")
fi
path_flags="$(IFS="$flag_separator"; printf '%s' "${rust_flags[*]}")"
export CARGO_ENCODED_RUSTFLAGS="${CARGO_ENCODED_RUSTFLAGS:+$CARGO_ENCODED_RUSTFLAGS$flag_separator}$path_flags"

cargo build --manifest-path "$repo_dir/Cargo.toml" --locked --release --bin reelsluice
mkdir -p "$desktop_dir/src-tauri/resources/bin"
install -m 755 "$CARGO_TARGET_DIR/release/reelsluice" "$desktop_dir/src-tauri/resources/bin/reelsluice"

cd "$desktop_dir"
npm ci
npm exec -- tsc --noEmit
cargo tauri build --bundles app -- --locked

app_bundle="$CARGO_TARGET_DIR/release/bundle/macos/ReelSluice.app"
for binary in "$app_bundle/Contents/MacOS/reelsluice-desktop" "$app_bundle/Contents/Resources/bin/reelsluice"; do
    test -f "$binary"
    if LC_ALL=C grep -aFq -e "$HOME/" -e "$repo_dir/" -e "$CARGO_TARGET_DIR/" "$binary"; then
        printf 'Local build path found in %s. Do not distribute this bundle.\n' "$(basename "$binary")" >&2
        exit 1
    fi
done
