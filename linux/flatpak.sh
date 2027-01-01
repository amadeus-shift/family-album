#!/usr/bin/env bash
# Packs the app for GNOME as one file, without flatpak-builder: ./flatpak.sh, then flatpak install --user dist/leporello.flatpak
set -euo pipefail
cd "$(dirname "$0")"
id=io.github.amadeus_shift.leporello
target=${CARGO_TARGET_DIR:-target}
./build.sh build --release
tmp=$(mktemp -d -p "$target"); trap 'rm -rf "$tmp"' EXIT
mkdir -p dist
flatpak build-init "$tmp/app" $id org.gnome.Sdk org.gnome.Platform 51
install -Dm755 -s "$target/release/leporello" "$tmp/app/files/bin/leporello"
install -Dm644 data/$id.desktop -t "$tmp/app/files/share/applications"
install -Dm644 data/$id.metainfo.xml -t "$tmp/app/files/share/metainfo"
install -Dm644 data/$id.svg -t "$tmp/app/files/share/icons/hicolor/scalable/apps"
# What the app may do stands in the manifest only.
mapfile -t may < <(python3 -c "import json; print(*json.load(open('$id.json'))['finish-args'], sep='\n')")
flatpak build-finish "$tmp/app" --command=leporello "${may[@]}"
flatpak build-export "$tmp/repo" "$tmp/app" >/dev/null
flatpak build-bundle "$tmp/repo" dist/leporello.flatpak $id --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo
ls -la dist/leporello.flatpak
