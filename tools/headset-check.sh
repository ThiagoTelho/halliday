#!/bin/bash
# `make headset-check`: the headset path, run as a person would use it, before a release.
#
# CI has no headset and no window server to click through, and both input bugs that reached
# people (issues #20 and #22) only failed there. This starts the built Halliday.app on a display
# of the headset's size, lets it post a real click and real keys through macOS, open and close a
# panel and recenter (AppDelegate.runHeadsetCheck), then judges its log (tools/headset_check.py).
#
#   make headset-check            the whole check. Halliday becomes the active app and holds the
#                                 mouse and keyboard for about 15 s: leave them alone meanwhile.
#   make headset-check QUIET=1    in the background, no click and no keys: frames, a panel,
#                                 recentering. Takes nothing from whoever is using the Mac.
#   make headset-check REAL=1     on the connected headset instead of the test display (worn
#                                 or lying still); HZ=90|120 for the test display's rate.
#
# The run's log goes to build/headset-check/run.log; the real logs are left alone.
set -uo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
app="$root/build/Halliday.app"
out="$root/build/headset-check"
log="$out/run.log"
hz="${HZ:-120}"

[ -d "$app" ] || { echo "headset check: build the app first (make)"; exit 2; }
if pgrep -f 'Halliday.app/Contents/MacOS/halliday' > /dev/null; then
    echo "headset check: Halliday is running. Quit it first: this starts its own."; exit 2
fi
mkdir -p "$out"; rm -f "$log"

args=(--mute --no-companion --setup-done --sample-home --log-file "$log")
if [ -z "${REAL:-}" ]; then
    (cd "$root/core" && cargo run -q --release -p halliday-probe -- synth "$out/head.hrec" -s 40) > /dev/null \
        || { echo "headset check: couldn't make the recording"; exit 2; }
    args+=(--test-headset "$hz" --replay "$out/head.hrec")
fi
if [ -n "${QUIET:-}" ]; then
    open -g -n "$app" --args "${args[@]}" --no-activate --headset-check quiet
else
    echo "headset check: Halliday takes the mouse and the keyboard for about 15 s. Hands off until it quits."
    sleep 3
    open -n "$app" --args "${args[@]}" --headset-check
fi

for _ in $(seq 1 45); do
    sleep 1
    grep -q '^\[check\] done' "$log" 2> /dev/null && break
    # Gone before its end: a crash.
    [ -s "$log" ] && ! pgrep -f 'Halliday.app/Contents/MacOS/halliday' > /dev/null && break
done
sleep 1
if pgrep -f 'Halliday.app/Contents/MacOS/halliday' > /dev/null; then
    echo "headset check: Halliday didn't quit by itself; ending it"
    pkill -f 'Halliday.app/Contents/MacOS/halliday'
fi
[ -s "$log" ] || { echo "headset check: no log was written ($log)"; exit 1; }
python3 "$root/tools/headset_check.py" "$log" ${QUIET:+--quiet}
status=$?
echo "log: $log"
exit $status
