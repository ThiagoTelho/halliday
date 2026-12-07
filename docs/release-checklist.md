# Before a release

CI runs the logic's tests on every pull request. It has no headset and no window server to
click through, and the faults that reached people in 0.1.2 and 0.1.3 (a click that left VR, a
keyboard that typed nowhere: issues #22 and #20) only showed there. So a release passes three
gates, in this order. Each takes minutes.

## 1. What CI runs

```sh
make lint test smoke
```

## 2. The headset check, unworn

```sh
make headset-check            # takes the mouse and keyboard for about 15 s: hands off
make headset-check REAL=1     # the same on the connected headset, lying still
```

Halliday starts on a display of the headset's size, posts a real click and real keys through
macOS, opens and closes a panel, recenters and quits; `tools/headset_check.py` judges its log.
What it guards: the app starts on the headset's display and ends by itself (no crash, no hang),
frames reach the display at its rate, the mouse is locked to Halliday, a real click stays in VR
(#22), the Mac's keyboard types in a chosen field (#20), a panel opens and closes, recentering.
A fault found on the headset that this could have seen gets a check here in the same change
that fixes it (`AppDelegate.runHeadsetCheck`, the rule in `tools/headset_check.py`, its case in
`tools/tests/test_headset_check.py`).

When the click check fails, the log's `[check] cursor:` line says what the window server has
under the locked cursor, front to back: no `halliday@…` there means Halliday's window is not
where the cursor is.

`QUIET=1` is the part that takes nothing from whoever is using the Mac (no click, no keys): for
runs while working, not for a release.

## 3. Ten minutes worn

What only eyes and hands can say. With the release build (`make release`), headset on:

| # | Do | See |
|---|---|---|
| 1 | Start Halliday with the headset connected | Home in front, the dock below, the companion on the Mac's screen |
| 2 | Turn the head, quickly and slowly; nod | The place and the panels stay put: nothing swims, trails or steps |
| 3 | Mouse or trackpad: move, click a Home tile, click empty space | The pointer follows; every click stays in VR |
| 4 | Open the launcher, type on the Mac's keyboard | The letters arrive in its search |
| 5 | Sense controller: point, trigger on a button, stick to scroll | The beam lands where it shows; one press, one click |
| 6 | Hold PS, hold R, hold the Fn button under the visor | Each recenters; Fn tapped switches passthrough |
| 7 | Bring a Mac window in, click and type in it, drag it, send it back | The window is sharp, takes input, and is back on the Mac after |
| 8 | Open the browser, load a page, scroll, play a video in VR | Text is sharp; the video plays with sound in the headset |
| 9 | Play a local video, seek, close it | Picture and sound in step; the bar hides and comes back |
| 10 | Start a game or a Quest app, Esc or PS over it, go back, quit it | Hands where the controllers are; Halliday's bar over the game; a clean return |
| 11 | Control twice, use the companion, "Back to the headset" | The mouse goes to the Mac and comes back |
| 12 | Unplug the headset, plug it back | Halliday moves to the Mac's screen, then back to the headset |
| 13 | Quit | The Mac's windows are where they were; the cursor is on the Mac's screen |

Then read the log (`~/Library/Logs/Halliday.log`): no `[hitch]` on a regular beat, and the
`[presenter]` lines' `refreshGaps` near zero.

Anything that fails stops the release, or is written in its notes as known.
