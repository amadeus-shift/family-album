#!/usr/bin/env bash
# Builds everything that belongs to a release into dist/: the small app and the Holochain part it fetches.
set -euo pipefail
cd "$(dirname "$0")"
(cd node && ./vendor.sh && ./android.sh arm64-v8a && ./bind.sh)
(cd app && ./gradlew :app:testDebugUnitTest :app:assembleRelease)
version=$(sed -n 's/.*versionName = "\(.*\)"/\1/p' app/app/build.gradle.kts)
rm -rf dist && mkdir dist
cp app/app/build/outputs/apk/release/app-release.apk "dist/leporello-$version.apk"
lib=app/app/src/main/jniLibs/arm64-v8a/libfamily_album_node.so
sum=$(sha256sum "$lib" | cut -c1-12)
# The app's decoder needs as much memory as the dictionary; 8 MB suits every phone.
xz -6 -T1 -c "$lib" > "dist/holochain-arm64-v8a-$sum.xz"
ls -l dist
