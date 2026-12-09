#!/bin/bash
# Which camera mode is asked of the headset (CameraModePolicy.swift): all four cameras for the
# hands, the bottom pair's pictures while passthrough is on.
set -euo pipefail
repo_dir="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$repo_dir/build/tests" "$repo_dir/build/ModuleCache"
xcrun swiftc -swift-version 6 -parse-as-library -module-cache-path "$repo_dir/build/ModuleCache" \
    "$repo_dir/app/Sources/Halliday/CameraModePolicy.swift" \
    "$repo_dir/tools/tests/CameraModePolicyTests.swift" \
    -o "$repo_dir/build/tests/camera-mode-policy-tests"
"$repo_dir/build/tests/camera-mode-policy-tests"
