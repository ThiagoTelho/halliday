#!/bin/bash
# Where a hand is taken to be while the cameras don't see it (LostHand.swift): carried about
# the elbow by the controller's own turning and along with the head, never a fixed spot in
# front of the body.
set -euo pipefail
repo_dir="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$repo_dir/build/tests" "$repo_dir/build/ModuleCache"
xcrun swiftc -swift-version 6 -parse-as-library -module-cache-path "$repo_dir/build/ModuleCache" \
    "$repo_dir/app/Sources/Halliday/LostHand.swift" \
    "$repo_dir/tools/tests/LostHandTests.swift" \
    -o "$repo_dir/build/tests/lost-hand-tests"
"$repo_dir/build/tests/lost-hand-tests" "$repo_dir/app/Sources/Halliday/AppDelegate.swift"
