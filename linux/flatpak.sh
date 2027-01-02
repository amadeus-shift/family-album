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
# With UPDATES, a folder with the branch gh-pages, the version also goes where installed apps look for updates: signed, and
# with the one before, so that only the difference is loaded. The key lies outside the project.
url=https://amadeus-shift.github.io/leporello/repo
repo=$tmp/repo
sign=()
if [ -n "${UPDATES:-}" ]; then
  repo=$UPDATES/repo
  sign=(--gpg-homedir="${SIGNING:-$HOME/.config/leporello-signing}/flatpak-gnupg" --gpg-sign=72898399883377EE7B25A397F2FFB890685113BA)
  # Git forgets empty folders.
  [ ! -d "$repo" ] || mkdir -p "$repo"/{extensions,state,tmp/cache,refs/{heads,mirrors,remotes}}
fi
flatpak build-export "${sign[@]}" --update-appstream "$repo" "$tmp/app" >/dev/null
if [ -n "${UPDATES:-}" ]; then
  flatpak build-update-repo "${sign[@]}" --title=Leporello --homepage=https://github.com/amadeus-shift/leporello --generate-static-deltas --prune --prune-depth=1 "$repo" >/dev/null
fi
# Whoever installs this file gets the address and the key along with it.
flatpak build-bundle "$repo" dist/leporello.flatpak $id --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo --repo-url=$url --gpg-keys=updates.gpg
ls -la dist/leporello.flatpak
