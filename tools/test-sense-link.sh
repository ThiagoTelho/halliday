#!/bin/bash
# The optional Bluetooth adapter's decisions in the app: each link's LED timing and when the
# adapter is taken or let go (SenseLink.swift).
set -euo pipefail
repo_dir="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$repo_dir/build/tests" "$repo_dir/build/ModuleCache"
xcrun swiftc -swift-version 6 -parse-as-library -module-cache-path "$repo_dir/build/ModuleCache" \
    "$repo_dir/app/Sources/Halliday/SenseLink.swift" \
    "$repo_dir/tools/tests/SenseLinkTests.swift" \
    -o "$repo_dir/build/tests/sense-link-tests"
"$repo_dir/build/tests/sense-link-tests"
