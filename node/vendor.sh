#!/usr/bin/env bash
# Fetches Holochain 0.7.3, checks it and applies our patch (memory limit while receiving, albums on hold, finding each other again) into vendor/ (not kept in the repository).
set -euo pipefail
cd "$(dirname "$0")"
[ -e vendor/holochain/.patched ] && exit 0
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
curl -sSfL https://static.crates.io/crates/holochain/holochain-0.7.3.crate -o "$tmp/h.crate"
echo "$(cat patches/holochain-0.7.3.sha256)  $tmp/h.crate" | sha256sum -c --quiet
tar xzf "$tmp/h.crate" -C "$tmp"
patch -sp1 -d "$tmp/holochain-0.7.3" < patches/holochain-0.7.3.patch
mkdir -p vendor && mv "$tmp/holochain-0.7.3" vendor/holochain && touch vendor/holochain/.patched
