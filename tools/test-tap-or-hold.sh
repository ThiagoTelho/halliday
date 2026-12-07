#!/bin/bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$root/build/tests" "$root/build/ModuleCache"
xcrun swiftc -swift-version 6 -module-cache-path "$root/build/ModuleCache" \
    "$root/app/Sources/Halliday/TapOrHold.swift" \
    "$root/tools/tests/TapOrHoldTests.swift" \
    -o "$root/build/tests/tap-or-hold-tests"
"$root/build/tests/tap-or-hold-tests"
