#!/usr/bin/env bash
# Usage: ./messen.sh transfer <count> <bytes> <late|live> <max s>  |  networks <n> <idle s>
export WASM_DIR=/tmp/claude-1001/s/797929992656/scratchpad/target-wasm/wasm32-unknown-unknown/release TMPDIR=/tmp/claude-1001/s/797929992656/scratchpad/messdaten RUST_LOG=${RUST_LOG:-error}
mkdir -p "$TMPDIR"
exec ${BIN:-/tmp/claude-1001/s/797929992656/scratchpad/messung-original} "$@"
