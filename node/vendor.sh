#!/usr/bin/env bash
# Fetches two parts of Holochain 0.7.3, checks them and applies our patches into vendor/ (not kept in the repository):
# holochain: memory limit while receiving, albums on hold, finding each other again.
# kitsune2_transport_iroh: being told that the network is back.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir -p vendor
fetch() {
  local name=$1 full=$1-$2
  [ -e "vendor/$name/.patched" ] && return
  curl -sSfL "https://static.crates.io/crates/$name/$full.crate" -o "$tmp/$full.crate"
  echo "$(cat "patches/$full.sha256")  $tmp/$full.crate" | sha256sum -c --quiet
  tar xzf "$tmp/$full.crate" -C "$tmp"
  patch -sp1 -d "$tmp/$full" < "patches/$full.patch"
  mv "$tmp/$full" "vendor/$name"
  touch "vendor/$name/.patched"
}
fetch holochain 0.7.3
fetch kitsune2_transport_iroh 0.5.4
