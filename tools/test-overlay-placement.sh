#!/bin/bash
# Halliday's panels stay above the dock (OverlayPlacement), and the app asks it for every one.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$root/build/tests" "$root/build/ModuleCache"
xcrun swiftc -swift-version 6 -module-cache-path "$root/build/ModuleCache" \
    "$root/app/Sources/Halliday/OverlayPlacement.swift" \
    "$root/tools/tests/OverlayPlacementTests.swift" \
    -o "$root/build/tests/overlay-placement-tests"
"$root/build/tests/overlay-placement-tests"
python3 "$root/tools/tests/test_overlay_placement_wiring.py"
