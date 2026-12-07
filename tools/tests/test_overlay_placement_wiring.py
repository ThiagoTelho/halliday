#!/usr/bin/env python3
"""The app really asks OverlayPlacement where its panels go: every panel placed at an overlay's
distance (not a notice, which sits on its own low line) takes its height through `overlayBelow`, never its nominal angle alone (the dock
covered the bottom of Settings on the headset)."""
import os
import re
import sys

root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
with open(os.path.join(root, "app", "Sources", "Halliday", "AppDelegate.swift")) as f:
    source = f.read()

placed = [l.strip() for l in source.splitlines() if ".place(head:" in l and re.search(r"overlayDistance\(\w+\.distance\)", l)]
bare = [l for l in placed if not re.search(r"below: overlayBelow\(\w+, \w+\.below\)", l)]
if len(placed) < 9 or bare:
    sys.exit("overlay panels placed without overlayBelow:\n" + "\n".join(bare or ["(too few overlay placements found)"]))
helper = source[source.index("private func overlayBelow("):]
helper = helper[:helper.index("\n    }\n")]
for needed in ["OverlayPlacement.below(", "panel.surface.height", "Dock.zoneTop"]:
    if needed not in helper:
        sys.exit("overlayBelow no longer uses " + needed)
print("overlay placement wiring: ok (%d placements)" % len(placed))
