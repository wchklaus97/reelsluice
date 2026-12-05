#!/usr/bin/env bash
set -euo pipefail

desktop_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_dir="$(dirname "$desktop_dir")"
target_dir="${CARGO_TARGET_DIR:-$repo_dir/target}"
mkdir -p "$target_dir"
export CARGO_TARGET_DIR="$(cd "$target_dir" && pwd)"

cargo build --manifest-path "$repo_dir/Cargo.toml" --locked --release --bin reelsluice
mkdir -p "$desktop_dir/src-tauri/resources/bin"
install -m 755 "$CARGO_TARGET_DIR/release/reelsluice" "$desktop_dir/src-tauri/resources/bin/reelsluice"

cd "$desktop_dir"
npm ci
npm exec -- tsc --noEmit
cargo tauri build --bundles app -- --locked
