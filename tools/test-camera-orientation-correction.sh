#!/bin/bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$root/build/tests" "$root/build/ModuleCache"
xcrun swiftc -swift-version 6 -module-cache-path "$root/build/ModuleCache" \
    "$root/app/Sources/Halliday/CameraOrientationCorrection.swift" \
    "$root/tools/tests/CameraOrientationCorrectionTests.swift" \
    -o "$root/build/tests/camera-orientation-correction-tests"
"$root/build/tests/camera-orientation-correction-tests"

python3 "$root/tools/tests/test_camera_orientation_correction_wiring.py"
