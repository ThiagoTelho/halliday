#!/bin/bash
# The app's own tests (`make app-test`, part of `make test`, which CI runs): every
# tools/test-*.sh, each a CPU-only suite that compiles pieces of the app with its tests
# (tools/tests/) and runs them; no headset, no window, no permission. A script added to tools/
# under that name is run from then on: a test that no target runs is not a test (one here
# failed unseen for days before this script existed).
#
# Not run, each for a reason to be taken away, not added to:
#   test-game-upscaler-metal, test-projection-desktop-metal: their tests no longer compile
#     with the current Swift compiler (a type-check time-out, a data-race error).
#   test-native-openxr-dispatch: needs the OpenXR runtime built first (`make openxr`).
# Two need full Xcode (they set DEVELOPER_DIR): skipped, and said so, where there is none.
set -uo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
logs="$root/build/tests/logs"
mkdir -p "$logs"
broken=" test-game-upscaler-metal test-projection-desktop-metal test-native-openxr-dispatch "
ran=0; skipped=0; failed=0
for script in "$root"/tools/test-*.sh; do
    name="$(basename "$script" .sh)"
    if [[ "$broken" == *" $name "* ]]; then
        skipped=$((skipped + 1)); continue
    fi
    if grep -q 'Xcode.app' "$script" && [ -z "${DEVELOPER_DIR:-}" ] && [ ! -d /Applications/Xcode.app ]; then
        echo "skipped (needs Xcode): $name"; skipped=$((skipped + 1)); continue
    fi
    if bash "$script" > "$logs/$name.log" 2>&1; then
        ran=$((ran + 1))
    else
        failed=$((failed + 1))
        echo "FAILED: $name"; tail -n 30 "$logs/$name.log"
    fi
done
echo "app tests: $ran passed, $failed failed, $skipped not run (logs in build/tests/logs)"
[ "$failed" -eq 0 ]
