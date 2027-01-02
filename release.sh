#!/usr/bin/env bash
# Builds everything that belongs to a release into dist/: the small app, the Holochain part it fetches, and the app for GNOME.
set -euo pipefail
cd "$(dirname "$0")"
(cd node && ./vendor.sh && ./android.sh arm64-v8a x86_64 && ./bind.sh)
(cd app && ./gradlew :app:testDebugUnitTest :app:assembleRelease)
version=$(sed -n 's/.*versionName = "\(.*\)"/\1/p' app/app/build.gradle.kts)
rm -rf dist && mkdir dist
cp app/app/build/outputs/apk/release/app-release.apk "dist/leporello-$version.apk"
for abi in arm64-v8a x86_64; do
  lib=app/app/src/main/jniLibs/$abi/libfamily_album_node.so
  # The app's decoder needs as much memory as the dictionary; 8 MB suits every phone.
  xz -6 -T1 -c "$lib" > "dist/holochain-$abi-$(sha256sum "$lib" | cut -c1-12).xz"
done
# Where installed Linux apps look for updates. Goes online with ./updates.sh, after the release.
rm -rf dist/pages && mkdir dist/pages
if git fetch -q origin gh-pages 2>/dev/null; then git archive FETCH_HEAD | tar -x -C dist/pages; fi
UPDATES="$PWD/dist/pages" CARGO_TARGET_DIR="${LINUX_TARGET_DIR:-$PWD/linux/target}" linux/flatpak.sh
cp linux/dist/leporello.flatpak "dist/leporello-$version.flatpak"
ls -l dist
