#!/usr/bin/env python3
"""The rules of `make headset-check` (tools/headset_check.py), on made-up logs: a good run
passes, and each fault it is there to catch fails its own check: a click that leaves VR (issue
#22), keys that don't reach a field (issue #20), a crash at launch (`--test-headset` stopped
Halliday at its first tick), lost refreshes."""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from headset_check import judge  # noqa: E402

STATE = "onHeadset=true headsetWindow=true active=true locked=true key=%s passesClicks=false"
GOOD = "\n".join([
    "[check] begin: input=true",
    "[stat] fps=75.5 cpu=0.24/8.48ms",
    "[stat] fps=120.0 cpu=0.30/0.43ms",
    "[check] start: " + STATE % "true",
    "[check] click: " + STATE % "true" + " taken=1",
    "[presenter] epoch4 600 actual presents: realImage600 generatedImage0 refreshGaps25 rejectedCallbacks1; interval",
    "[check] typing: " + STATE % "true" + " launcher=true posted=true text=hal",
    "[check] recenter: " + STATE % "true" + " launcher=false",
    "[stat] fps=119.4 cpu=0.30/0.40ms",
    "[check] done",
])
QUIET = GOOD.replace("active=true locked=true key=true passesClicks=false", "active=false locked=false key=false passesClicks=true") \
    .replace(" taken=1", "").replace("posted=true text=hal", "posted=false text=")


def failed(log, quiet=False):
    return [name for name, passed, _ in judge(log, quiet) if not passed]


class HeadsetCheckVerdict(unittest.TestCase):
    def test_a_good_run_passes(self):
        self.assertEqual(failed(GOOD), [])

    def test_a_quiet_run_is_not_asked_for_input(self):
        self.assertEqual(failed(QUIET, quiet=True), [])
        self.assertIn("the mouse is locked to Halliday", failed(QUIET))

    def test_a_click_that_leaves_vr_fails(self):
        gone = GOOD.replace("[check] click: " + STATE % "true" + " taken=1",
                            "[check] click: onHeadset=true headsetWindow=true active=false locked=false key=false passesClicks=true taken=0")
        self.assertIn("a real click stays in VR (issue #22)", failed(gone))

    def test_a_click_the_view_never_got_fails(self):
        self.assertIn("a real click stays in VR (issue #22)", failed(GOOD.replace("taken=1", "taken=0")))

    def test_keys_that_reach_no_field_fail(self):
        self.assertIn("the Mac's keyboard types in a field (issue #20)", failed(GOOD.replace("text=hal", "text=")))
        nokey = GOOD.replace("[check] typing: " + STATE % "true", "[check] typing: " + STATE % "false").replace("posted=true", "posted=false")
        self.assertIn("the Mac's keyboard types in a field (issue #20)", failed(nokey))

    def test_a_crash_at_launch_fails(self):
        names = failed("[display] frames paced at 120 Hz by a timer\n")
        for name in ["the check started", "frames reach the display", "the run ended by itself"]:
            self.assertIn(name, names)

    def test_lost_refreshes_fail(self):
        self.assertIn("frames reach the display", failed(GOOD.replace("refreshGaps25", "refreshGaps90")))
        self.assertIn("the scene holds its frame rate", failed(GOOD.replace("fps=119.4", "fps=61.0")))

    def test_the_last_presenter_line_counts(self):
        late = GOOD + "\n[presenter] epoch4 600 actual presents: realImage600 generatedImage0 refreshGaps200 x"
        self.assertIn("frames reach the display", failed(late))

    def test_a_panel_left_open_fails(self):
        self.assertIn("it closes, and recentering works", failed(GOOD.replace("launcher=false", "launcher=true")))

    def test_a_fatal_error_fails(self):
        self.assertIn("no fatal error in the log", failed(GOOD + "\nhalliday/X.swift:3: Fatal error: nope"))


class HeadsetWindowStays(unittest.TestCase):
    """AppKit moved the headset's window onto the Mac's main screen at a change of displays and
    nothing brought it back: the locked cursor was left over the bare desktop of the headset's
    display, and the first click made another program active (found by the headset check with
    a headset connected). The app must put the window back after every change."""

    def test_the_display_change_handler_puts_the_window_back(self):
        root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
        with open(os.path.join(root, "app", "Sources", "Halliday", "AppDelegate.swift")) as f:
            source = f.read()
        handler = source[source.index("didChangeScreenParametersNotification"):]
        handler = handler[:handler.index("updateTitle()")]
        self.assertIn("keepHeadsetWindowOnItsDisplay()", handler)
        body = source[source.index("private func keepHeadsetWindowOnItsDisplay()"):]
        body = body[:body.index("\n    }\n")]
        self.assertIn("headsetWindow.setFrame(screen.frame", body)
        self.assertIn("setPointerLock(true, force: true)", body)


if __name__ == "__main__":
    unittest.main()
