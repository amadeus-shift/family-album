#!/bin/sh
# Writes the Kotlin side of the Rust code, from the library for this computer.
set -e
cd "$(dirname "$0")"
cargo build --quiet --lib
cargo run --quiet --features bindgen --bin uniffi-bindgen generate --library "${CARGO_TARGET_DIR:-target}/debug/libfamily_album_node.so" --language kotlin --no-format --out-dir ../app/app/src/main/java
