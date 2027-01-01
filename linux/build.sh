#!/bin/sh
# Builds inside the GNOME 51 development files, because most systems lack the newest libadwaita.
# Needs: flatpak install --user flathub org.gnome.Sdk//51
set -e
cd "$(dirname "$0")"
target=${CARGO_TARGET_DIR:-$PWD/target}
mkdir -p "$target"
exec flatpak run --share=network --filesystem="$(cd .. && pwd)" --filesystem="$target" --filesystem="$HOME/.cargo" --filesystem="$HOME/.rustup:ro" \
  --env=CARGO_TARGET_DIR="$target" --env=CARGO_HOME="$HOME/.cargo" --env=RUSTUP_HOME="$HOME/.rustup" --command=sh org.gnome.Sdk//51 \
  -c 'export PATH="$CARGO_HOME/bin:$PATH"; exec cargo "$@"' cargo "$@"
