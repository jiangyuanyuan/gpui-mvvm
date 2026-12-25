#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

case "${1:-simulator}" in
    simulator|run) target=aarch64-apple-ios-sim; platform=iPhoneSimulator ;;
    device) target=aarch64-apple-ios; platform=iPhoneOS ;;
    *) echo "Usage: $0 [simulator|run|device]" >&2; exit 1 ;;
esac

export IPHONEOS_DEPLOYMENT_TARGET=16.0
cargo build --locked --target-dir target --target "$target" --bin gpui-mvvm
out="target/$target/debug"
bundle="$out/gpui-mvvm.app"
mkdir -p "$bundle"
cp ios/Info.plist "$bundle/Info.plist"
cp ios/NotoSans-LICENSE.txt "$bundle/"
plutil -insert CFBundleSupportedPlatforms -json "[\"$platform\"]" "$bundle/Info.plist"
cp "$out/gpui-mvvm" "$bundle/gpui-mvvm"

if [[ "$platform" == iPhoneSimulator ]]; then
    codesign --force --sign - "$bundle"
    if [[ "${1:-}" == run ]]; then
        device="${SIMULATOR_UDID:-booted}"
        xcrun simctl install "$device" "$bundle"
        xcrun simctl launch --terminate-running-process "$device" dev.gpui.starter
    fi
else
    echo "Device bundle requires a provisioning profile and development signing before installation."
fi
echo "$bundle"
