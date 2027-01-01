#!/bin/sh
# Builds the Rust half of the app into the Android project: ./android.sh x86_64 arm64-v8a
set -e
cd "$(dirname "$0")"
out="../app/app/src/main/jniLibs"
for abi in "$@"; do
    cargo ndk -t "$abi" -P 26 -o "$out" build --release --lib
    # Side products of other crates, already contained in ours.
    find "$out/$abi" -name "*.so" ! -name libfamily_album_node.so -delete
done
# The app checks the checksum of exactly this file, so nothing may be stripped later on.
strip="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip"
for abi in "$@"; do "$strip" --strip-unneeded "$out/$abi/libfamily_album_node.so"; done
