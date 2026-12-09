#!/usr/bin/env python3
"""The app asks the tested keeper after every change of displays, before it takes on
whatever rate macOS left the headset at."""
from pathlib import Path
root = Path(__file__).resolve().parents[2]
app = (root / 'app/Sources/Halliday/AppDelegate.swift').read_text()
start = app.index('NSApplication.didChangeScreenParametersNotification')
observer = app[start:app.index('keepHeadsetWindowOnItsDisplay()', start)]
assert 'restoreHeadsetRefresh(' in observer, 'a change of displays must ask the keeper'
assert observer.index('restoreHeadsetRefresh(') < observer.index('adoptHeadsetRefresh('), \
    'the chosen rate is asked for before the changed one is taken on'
assert 'refreshKeeper.reset()' in observer, 'a headset that left starts the count again'
start = app.index('private func restoreHeadsetRefresh(')
restore = app[start:app.index('\n    }\n', start)]
assert 'refreshKeeper.shouldRestore(' in restore
assert 'requestHeadsetRefresh(' in restore
print('headset refresh wiring: ok')
