#!/usr/bin/env bash
# Builds both zomes into happ/. The checksums decide which network a family is in: a changed
# file means a different network, so they must never change by accident.
set -euo pipefail
cd "$(dirname "$0")"
# Separated by 0x1f because the path of the project may contain spaces.
CARGO_ENCODED_RUSTFLAGS=$(printf '%s\x1f' -Clink-arg=--import-undefined --cfg 'getrandom_backend="custom"' --remap-path-prefix="$HOME=/home")--remap-path-prefix="$(cd .. && pwd)=/src"
export CARGO_ENCODED_RUSTFLAGS
cargo build --release --locked --target wasm32-unknown-unknown
out=${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release
cp "$out/album_integrity.wasm" "$out/album.wasm" ../happ/
