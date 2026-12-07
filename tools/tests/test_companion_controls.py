#!/usr/bin/env python3
"""CPU-only guard for the controls' guide and the companion's Controls page (source checks:
the page itself is looked at with `halliday --companion-controls-snapshot OUT.png [WIDTH]`,
which `make smoke` draws)."""
import re
from pathlib import Path
root = Path(__file__).resolve().parents[2]
src = root / 'app/Sources/Halliday'
guide = (src / 'ControlsGuide.swift').read_text()
companion = (src / 'CompanionWindow.swift').read_text()
app = (src / 'AppDelegate.swift').read_text()

def body(source, signature):
    start = source.index(signature)
    opened = source.index('{', start)
    depth = 1
    for at in range(opened + 1, len(source)):
        depth += (source[at] == '{') - (source[at] == '}')
        if not depth:
            return source[opened + 1:at]
    raise AssertionError('unbalanced source body: ' + signature)

# The panel in VR has a fixed height: its rows are 42 high under about 200 of header, in 668.
topics = re.split(r'\n        Topic\(', guide.split('static let topics')[1].split('\n    ]\n')[0])[1:]
assert len(topics) == 4
rows = {re.search(r'id: "(\w+)"', t).group(1): t.count('Entry(input:') for t in topics}
assert all(n <= 11 for n in rows.values()), f'a topic no longer fits the Controls panel in VR: {rows}'
inputs = [re.findall(r'Entry\(input: "([^"]+)"', t) for t in topics]
assert all(len(set(names)) == len(names) for names in inputs), 'the companion lists a topic by its inputs: each once'
print(f'PASS: every topic of the guide fits the panel in VR ({rows}) and names each input once')

# Fn under the visor: tapped, passthrough; held, a recenter. The guide and the page say both,
# and the app asks the tested gesture (tools/test-tap-or-hold.sh).
assert 'Fn under the visor · tap' in guide and 'Fn under the visor · hold' in guide
assert '"Fn, underneath", "tap: passthrough · hold: recenter"' in companion
passthrough = body(app, 'private func updatePassthrough()')
assert 'fnButton.update(down: headset.status?.functionButton == true' in passthrough
assert re.search(r'case \.tap: togglePassthrough\(\)\s+case \.hold: recenterUI\(\)', passthrough)
assert 'fnButton.cancel()' in passthrough, 'a headset that leaves must drop a press under way'
assert 'TapOrHold(holdSeconds: AppDelegate.recenterHoldSeconds)' in app, 'Fn is held as long as R and PS'
print('PASS: Fn tapped is passthrough and held is a recenter, in the app, the guide and the page')

# The drawings' legends ran out of their card as a grid beside the drawings (its wrapped lines
# were not counted): they are stacks that take the width left, under the drawing when narrow.
legend = body(companion, 'private func legend(')
assert 'Grid' not in legend and 'VStack' in legend and 'maxWidth: .infinity' in legend
drawing = body(companion, 'private func drawing<')
assert 'ViewThatFits(in: .horizontal)' in drawing and 'idealWidth' in drawing
pane = body(companion, 'private struct ControlsPane: View')
assert pane.count('drawing(legend:') == 2 and 'HeadsetSchematic()' in pane and 'SenseSchematic(mirrored: true)' in pane
print('PASS: the legends are width-taking stacks beside or under their drawings')

# A page scrolled under the clear title bar ran through its title: a solid strip lies under it.
# The bar is clear at the page's top and gets a strip of the window's own colour once the page
# is scrolled, as the Mac's own apps do (always there before macOS 15).
sections = body(companion, 'private var sections: some View')
assert '.modifier(TitleBarBacking(page:' in sections
backing = body(companion, 'private struct TitleBarBacking: ViewModifier')
assert 'static func shows(offset: CGFloat) -> Bool { offset > 2 }' in backing
assert 'Self.shows(offset: $0.contentOffset.y + $0.contentInsets.top)' in backing
assert 'Color(nsColor: .windowBackgroundColor), ignoresSafeAreaEdges: .top' in backing
assert '.opacity(scrolled ? 1 : 0)' in backing and 'content.onAppear { scrolled = true }' in backing
print('PASS: the companion page\'s title bar is clear at the top and backed by the window\'s colour once scrolled')
