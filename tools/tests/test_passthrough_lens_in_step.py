#!/usr/bin/env python3
"""Passthrough draws the room through the same lens numbers the controllers are tracked with:
the app's copy (HeadsetAdapter.swift) must equal the core's `PSVR2_BOTTOM_FISHEYE` (stereo.rs).
They were fitted again on 2026-12-07 and the app's copy stayed behind until this check."""
import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
core = (root / "core/halliday-core/src/tracking/stereo.rs").read_text()
app = (root / "app/Sources/Halliday/HeadsetAdapter.swift").read_text()

number = r"(-?\d+\.\d+)"
block = core[core.index("pub const PSVR2_BOTTOM_FISHEYE"):]
block = block[: block.index("];") ]
cameras = re.findall(
    rf"focal: {number},\s*cx: {number},\s*cy: {number},\s*rotation: \[(.*?)\],\s*place:.*?fisheye: Some\(\[{number}, {number}\]\)",
    block,
    re.S,
)
if len(cameras) != 2:
    sys.exit("could not read PSVR2_BOTTOM_FISHEYE from stereo.rs")
theirs = []
for focal, cx, cy, rotation, k1, k2 in cameras:
    rows = [float(v) for v in re.findall(number, rotation)]
    theirs.append(rows + [float(focal), float(cx), float(cy), float(k1), float(k2)])

part = app[app.index("fisheyes: ["):]
part = part[: part.index("let connectionHelp")]
ours = [
    [float(v) for v in re.findall(number, entry)]
    for entry in part.split("([SIMD3(")[1:]
]
if len(ours) != 2 or any(len(o) != 14 for o in ours):
    sys.exit("could not read the fisheyes from HeadsetAdapter.swift")
for view, (o, t) in enumerate(zip(ours, theirs)):
    if any(abs(a - b) > 1e-9 for a, b in zip(o, t)):
        sys.exit(f"fisheye {view}: the app has {o}, the core {t}")
print("passthrough lens numbers: in step with the core")
