#!/usr/bin/env python3
"""The verdict of `make headset-check` (tools/headset-check.sh): reads the log of a Halliday run
started with `--headset-check` and says, check by check, whether the headset path held.

The run writes what it saw as `[check] NAME: key=value ...` lines (AppDelegate.runHeadsetCheck);
the frame lines are Halliday's ordinary ones. Each check names what it guards. The rules are
tested by tools/tests/test_headset_check.py, which `make test` runs.

    headset_check.py LOG [--quiet]     exit status 0 when every check passed
"""
import re
import sys

# A refresh without a present, as a share of the presents: the test display's timer jitters
# (2 to 4 % measured on a quiet Mac); past this the compositor is losing refreshes.
MAX_GAP_SHARE = 0.10
# Frames a second the scene must hold once the first seconds are over.
MIN_FPS = 80.0


def observations(log):
    """The `[check]` lines as {name: {key: value}}; a name seen twice keeps the last."""
    seen = {}
    for line in log.splitlines():
        m = re.match(r"\[check\] (\w+)(?:: (.*))?$", line)
        if not m:
            continue
        fields = {}
        for part in (m.group(2) or "").split(" "):
            key, eq, value = part.partition("=")
            if eq:
                fields[key] = value
        seen[m.group(1)] = fields
    return seen


def judge(log, quiet=False):
    """[(check, passed, detail)] for a run's log. `quiet`: the run posted no click and no keys."""
    seen = observations(log)
    results = []

    def check(name, passed, detail=""):
        results.append((name, bool(passed), detail))

    def said(name, **want):
        got = seen.get(name)
        if got is None:
            return False, "no [check] %s line" % name
        wrong = ["%s=%s (wanted %s)" % (k, got.get(k, "missing"), v) for k, v in want.items() if got.get(k) != v]
        return not wrong, ", ".join(wrong)

    check("the check started", "begin" in seen, "" if "begin" in seen else "no [check] begin line: Halliday didn't start")
    check("Halliday is on the headset's display", *said("start", onHeadset="true", headsetWindow="true"))

    trapped = [l for l in log.splitlines() if "Fatal error" in l or "Must only be used from the main thread" in l]
    check("no fatal error in the log", not trapped, trapped[0][:160] if trapped else "")

    presents = re.findall(r"\[presenter\] .*? (\d+) actual presents: .*?refreshGaps(\d+)", log)
    if not presents:
        check("frames reach the display", False, "no [presenter] line: nothing was presented")
    else:
        total, gaps = (int(v) for v in presents[-1])
        check("frames reach the display", total > 0 and gaps <= total * MAX_GAP_SHARE,
              "%d refreshes without a present in %d" % (gaps, total))
    rates = [float(v) for v in re.findall(r"^\[stat\] fps=([\d.]+)", log, re.M)]
    steady = rates[1:] or rates  # the first line covers the launch
    check("the scene holds its frame rate", steady and min(steady) >= MIN_FPS,
          "fps %s" % ", ".join("%.0f" % r for r in rates) if rates else "no [stat] line")

    if not quiet:
        # Issue #22: the first click of a mouse or trackpad fell through the headset's window to
        # the desktop under it; another program became active and the mouse left VR.
        check("the mouse is locked to Halliday", *said("start", active="true", locked="true", passesClicks="false"))
        ok, why = said("click", active="true", locked="true")
        taken = seen.get("click", {}).get("taken", "0")
        check("a real click stays in VR (issue #22)", ok and taken.isdigit() and int(taken) >= 1,
              why or "the view took %s clicks" % taken)
        # Issue #20: the headset's window could not have the keyboard, so nothing typed on the
        # Mac reached a text field chosen in the headset.
        check("the Mac's keyboard types in a field (issue #20)",
              *said("typing", active="true", key="true", posted="true", text="hal"))

    check("a panel opens", *said("typing", launcher="true"))
    check("it closes, and recentering works", *said("recenter", launcher="false"))
    check("the run ended by itself", "done" in seen, "" if "done" in seen else "no [check] done line: a crash or a hang")
    return results


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    with open(argv[1], errors="replace") as f:
        results = judge(f.read(), quiet="--quiet" in argv[2:])
    for name, passed, detail in results:
        print("  %s  %s%s" % ("ok    " if passed else "FAILED", name, "" if passed or not detail else ": " + detail))
    failed = sum(1 for _, passed, _ in results if not passed)
    print("headset check: %d of %d passed" % (len(results) - failed, len(results)))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
