#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

case "$(uname -s)" in
    Darwin) host=darwin-x86_64 ;;
    Linux) host=linux-x86_64 ;;
    *) echo "This build script supports macOS and Linux hosts." >&2; exit 1 ;;
esac
ndk="${ANDROID_NDK_HOME:-${ANDROID_HOME:?Set ANDROID_HOME}/ndk/28.2.13676358}"
tools="$ndk/toolchains/llvm/prebuilt/$host/bin"
export CC_aarch64_linux_android="$tools/aarch64-linux-android26-clang"
export CXX_aarch64_linux_android="$tools/aarch64-linux-android26-clang++"
export AR_aarch64_linux_android="$tools/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
test -x "$CC_aarch64_linux_android" || { echo "Android NDK missing at $ndk" >&2; exit 1; }

target=aarch64-linux-android
profile="${1:-debug}"
args=(--locked --target "$target" --target-dir target)
case "$profile" in
    debug) ;;
    release) args+=(--release) ;;
    *) echo "Expected debug or release" >&2; exit 1 ;;
esac
cargo build "${args[@]}"
output="build/generated/gpui/$profile"
mkdir -p "$output/jniLibs/arm64-v8a" "$output/java/dev/gpui/mobile"
cp "target/$target/$profile/libgpui_mvvm_android.so" "$output/jniLibs/arm64-v8a/"
# Use the IME bridge from the exact same checkout as the Rust backend.
backend=$(cargo metadata --format-version 1 --locked --filter-platform "$target" | python3 -c '
import json, pathlib, sys
crate = next(p for p in json.load(sys.stdin)["packages"] if p["name"] == "gpui-mobile")
print(pathlib.Path(crate["manifest_path"]).parent)
')
cp "$backend/src/android/java/dev/gpui/mobile/"{GpuiInputActivity,GpuiPlatformView}.java "$output/java/dev/gpui/mobile/"
