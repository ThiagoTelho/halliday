#!/bin/bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$root/build/tests" "$root/build/ModuleCache"
xcrun swiftc -swift-version 6 -module-cache-path "$root/build/ModuleCache" \
    "$root/app/Sources/Halliday/HeadsetRefreshKeeper.swift" \
    "$root/tools/tests/HeadsetRefreshKeeperTests.swift" \
    -o "$root/build/tests/headset-refresh-keeper-tests"
"$root/build/tests/headset-refresh-keeper-tests"
python3 "$root/tools/tests/test_headset_refresh_wiring.py"
