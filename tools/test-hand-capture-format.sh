#!/bin/bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$root/build/tests" "$root/build/ModuleCache"
xcrun swiftc -swift-version 6 -module-cache-path "$root/build/ModuleCache" \
    "$root/app/Sources/Halliday/HandCapture.swift" \
    "$root/tools/tests/HandCaptureFormatTests.swift" \
    -o "$root/build/tests/hand-capture-format-tests"
"$root/build/tests/hand-capture-format-tests"
