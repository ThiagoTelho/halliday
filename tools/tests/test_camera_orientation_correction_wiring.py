#!/usr/bin/env python3
"""The app must ask the tested type how much of a fix to take, and the setting must reach
both it and the controllers' filter."""
from pathlib import Path
root = Path(__file__).resolve().parents[2]
app = (root / 'app/Sources/Halliday/AppDelegate.swift').read_text()
sense = (root / 'app/Sources/Halliday/SenseControllers.swift').read_text()
settings = (root / 'app/Sources/Halliday/Settings.swift').read_text()
assert 'headingWeight(difference:' in app and 'leanWeight(difference:' in app
assert 'step * 0.2' not in app, 'the heading is eased by a fixed part again'
assert 'SIMD3(repeating: 0.3)), CACurrentMediaTime())' not in app, 'the lean is eased by a fixed part again'
assert 'CameraOrientationCorrection(compensates: Settings.shared.senseMotionCompensation)' in app
assert 'sense.setMotionCompensation(s.senseMotionCompensation)' in app
assert 'halliday_sense_set_reconstruction' in sense
assert '"senseMotionCompensation") as? Bool ?? true' in settings, 'on unless switched off'
print('camera orientation correction wiring: ok')
