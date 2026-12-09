# Comfort: frame loss and lag on the headset (2026-11-20)

What the 2026-11-20 investigation found and the plan that came out of it, worked on a branch of
its own. Most of it is on main now (FrameTrace, panels without stalls, head fusion, the beam's
glide, the Videos wall by the tile, own captures for busy windows, PagePicture, lens-shaped eyes);
the asynchronous lens pass (C3) and the GPU floor (F3d) were not kept once PR #18's compositor
came, and commit ids below are from that branch. ROADMAP W19 and W11 E.2 stay the long record.
Status marks: ⬜ to do, 🟡 in
progress, ✅ done (with the date and what was measured).

## The three complaints

1. **Head tracking under load.** Decent with nothing open; with the browser, the video player or
   the Videos wall open the view stutters and at times freezes for up to a second.
2. **Controller tracking.** Loses the controller regularly, sometimes while it moves in view, and
   at times draws it at another place or orientation than the real one.
3. **Degradation after a while.** After some time in an app, edges ghost (a double image) while
   the head moves and the whole picture updates as if at a low frame rate.

## Findings

Sources: the code, `~/Library/Logs/Halliday.log` of 2026-11-20 (a 20-minute headset session at
120 Hz) and the log before it (2026-11-18, 9 minutes), `reference/monado`, and public sources.
"Checked" means read in the code a second time after the first report; log figures were counted
once, by script.

### F1. Frames: no asynchronous lens pass (checked)

The lens pass is encoded only in the scene command buffer's completion handler
(`Renderer.renderLatched`). No finished scene frame, no lens pass: the panel repeats the old
picture, not turned to where the head is now. Every late frame, whatever made it late, is
therefore seen as a stutter, and a stalled main thread as a freeze. ROADMAP 19.4 planned it; it
was never built. Nothing in the app or the core uses real-time scheduling or a workgroup; the
lens queue is a GCD queue at `.userInteractive`, the core's reader threads have no QoS at all.

### F2. Frames lost are mostly the GPU's, not the main thread's

In the 20-minute session about 11 200 refreshes were lost: about 11 000 "left out: two frames
still in flight" (the GPU hadn't finished), 134 "main thread late". The lens pass has its own
command queue but no priority on the GPU: it alternated 3.7 and 11 ms behind the next scene.

### F3. A step in GPU cost 13 minutes in (cause not established)

At 781 s the GPU began to take 2 to 3 times longer for identical work: Home alone (2 layers)
5.6 ms at the start, 16 to 17 ms at the end; the lens pass's fixed work 1.0 to 1.4 ms before,
1.7 to 3.7 ms after; Halliday's GPU share 66 % to 85 %. Nothing in Halliday's log at that
moment: no layer, capture or CPU change, no main-thread hitch after. It outlived the video that
was playing. Best guess: a thermal or power cap (the kernel log shows the Mac on about a third of
its thermal power budget for most of the session), not proven: nothing in the system log lines up
with 781 s. The app reads no thermal state and never changes its eye size or its shaders' cost.

### F3b. The second session (2026-11-20, 100 s): the GPU's clock steps down

`recordings/logs/2026-11-20-headset-session2.log`. The fall came 55 s in, over about 10 s, with
the same content throughout (Home and the dock, passthrough): `thermal=nominal` to the end, memory
420 to 480 MB, no capture, CPU flat. The lens pass's shortest time, fixed work, went 0.99 → 1.24 →
1.70 → 2.24 ms and sat on those values (27 lines at 0.99, then 1.24, 1.70, eight at 2.24/2.25):
ratios 1.25, 1.72 and 2.27, which are an M2 Pro GPU's frequency steps taken from its top one
(1398 MHz against 1110, 808 and 612, to be confirmed). The scene went with it, 4.7 → 6.2 → 8.3 →
9.9 → 14.8 ms. So the GPU is being run slower while Halliday needs it most, and macOS's thermal
state says nothing of it: a power or heat budget below that level (the first session's kernel log
had the thermal power budget at a third). Above 2.25 the figure is the lens pass sharing the GPU
with the next scene, not a clock step.

What follows: Halliday at rest already keeps the GPU 65 to 75 % busy at its top clock (scene
4.4 ms with Home alone). That load is what gets the clock cut, and once cut nothing fits. C4
(less GPU work, by itself and under load) moves ahead of everything but C3.

Also from this session: the cover check no longer says "composited"; the drain fired (2 times in
600 frames, depth back at 2); both controllers seen at 0.4 to 1.4 px. The camera dump was not
written: `open` starts the app in `/`, so `--camera-dump` needs an absolute path.

The test Mac ran with its lid closed, standing upright, not warm to the touch, its fans not
heard. So heat is unlikely; another reading (a guess until `powermetrics` shows the clock):
the GPU's governor lowers the clock while the GPU is not fully busy (73 % at the top step), and
when frames then miss, Halliday leaves frames out, which keeps the GPU under 100 % (88 to 93 % at
60 frames a second), so the governor sees no reason to go back up: a trap that holds itself.

**Game Mode trial** (the user's idea, 2026-11-20): macOS's Game Mode gives one program the CPU
and GPU first. It wants the games category and `LSSupportsGameMode` / `GCSupportsGameMode` in
Info.plist (added) and a macOS full-screen window in front, which Halliday's borderless headset
window is not. `--game-mode` makes the headset's window an ordinary one taken to macOS full
screen (`AppDelegate.makeHeadsetWindow`). Run unworn for 20 s: full screen entered, 120 frames a
second, depth 2. Not known yet: whether Game Mode engages (a controller in the menu bar) and
whether it keeps the clock up. In this mode the cover check counts the menu bar's windows, so
its "composited" line means nothing; the app's category is now Games for everyone, to be undone
if the trial gives nothing.

### F3c. The third session, with `powermetrics` (2026-11-20): a thermal power budget

`recordings/logs/2026-11-20-headset-session3-gamemode.log` and
`2026-11-20-session3-powermetrics.txt` (2 s samples; Halliday starts 92 s into it). Settled:

- The GPU's steps are 444, 612, 808, 968, 1110, 1236, 1338 and 1398 MHz: the lens pass's 0.99,
  1.24, 1.70 and 2.24 ms are 1398, 1110, 808 and 612.
- At rest (Home, 120 frames a second) macOS runs the GPU at 1050 to 1150 MHz, 75 to 83 % busy,
  5 to 6 W. With a video playing: 1375 MHz, about 80 % busy, 9 to 10 W, for some 45 s.
- Then the GPU went to 580 MHz **at 97 % busy** and 3.9 W, then to 444 MHz at 91 % and 3.4 W,
  for as long as the session lasted. A governor following the load never lowers a clock that is
  97 % busy: this is a cap on power. The kernel logged
  `ApplePPMPolicyCPMS::setDetailedThermalPowerBudget … Thermal Budget 10240` (10.24 W for the
  chip; 30 000 when free, as seen after the first session) 166 s into the session, about half a minute before the clock fell.
  `powermetrics` said "thermal pressure: Nominal" in every sample, and `thermalState` nominal.
- In Halliday: with only the video (no layers) the scene still fitted at 612 MHz (4.9 ms), so
  nothing was seen; when Home came back the scene cost 13 to 14 ms and the rate fell to 60. So
  "after a while in an app" is the budget arriving, and "when I leave the app" is the load
  coming back at the low clock.

So the earlier guess of a governor's trap is wrong, and Game Mode (which did not engage: no
controller in the menu bar, with the window in macOS full screen and the keys registered) would
not lift a thermal budget. What macOS allows Halliday for long is about 4 W of GPU, some 600 MHz
flat out: a frame must cost about 3.3 ms at the top clock, scene and lens pass together, to hold
120 there. It costs 5.4 to 6 today with Home alone.

Open: why the budget is that low with the Mac not warm to the hand and its fans unheard (lid
closed, standing upright: the vents at the hinge, or the closed lid itself). To try: the same
session with the lid open and the Mac lying flat.

The session also gave the first fisheye capture: `recordings/cameras/fisheye-worn-spots.txt`
(30 654 lines, 1000 × 1016), for C2.3 and C2.5.

### F3d. Not heat: the GPU's clock follows its idle time (2026-11-20) ✅ cause found

- Fourth session, lid open and flat (`…session4-lid-open.log`, `…session4-powermetrics.txt`):
  the same fall 80 s in, to 583 then 444 MHz at 92 to 97 % busy. No thermal budget message this
  time (it stayed at 30 000): the 10.24 W budget of F3c was not the cause either.
- Reproduced with nobody wearing the headset, in under a minute: `open -g … --no-activate
  --sample-home --mute --no-companion --video` with a made-up 8192 × 4096 video (scratchpad).
  With the video alone the clock goes down to 612 MHz while 120 still fits; when Home comes
  back the scene costs 9 to 13 ms and the rate stays at 60 to 87.
- The Mac's own sensors through it (a read-only SMC reader, kept outside the repository: fans
  and temperatures every 2 s): the GPU at 60 to 62 °C at most, **both fans at 0 rpm**. Not heat.
- `--gpu-floor` (`GPUFloor.swift`): one small piece of GPU work at a time (mipmaps of a
  1024 × 1024 texture), the next committed as the last ends, so the GPU is never idle. The same
  run: 120 frames a second for all 150 s, the lens pass's shortest 0.99 to 1.24 ms (1398 and
  1110 MHz), every frame at depth 2, no refresh repeated; GPU 70 to 72 °C, fans at their lowest
  speed (2300 rpm).

So: macOS sets the GPU's clock by how idle the GPU is, lowers it while Halliday's frames leave
it idle time, and does not raise it when Halliday then misses refreshes (Halliday leaves frames
out, so the GPU is "busy enough" and nothing is late by the system's count). Keeping it busy
keeps the clock up. This is F3 and F4, and most of complaint 3.

Worn (fifth session, `…session5-gpu-floor.log`, 5.5 minutes with a video, the browser and
passthrough): 153 of 163 `[stat]` lines at 115 frames a second or more, the lens pass's shortest
at 0.99 ms throughout. Worn: the degradation is gone; the Mac got noticeably warm (its fans
stay slow: macOS prefers quiet); the stutters and lags of before are still there (244 `[hitch]`
lines), a separate matter (C2.2, C3).

✅ 2026-11-20: on by default on the headset, and only as much as needed: the pauses between
pieces follow how much of a refresh a frame's GPU work takes (`GPUFloor.frame`: over 72 % of
the period the filler goes to full within a quarter second, under 55 % it eases off, to none).
Unworn run, the same 150 s: 120 frames a second throughout, every frame at depth 2, `floor=`
between 0 and 98 %, GPU 73 °C at most, fans at their lowest speed. `--no-gpu-floor` for
without, `--gpu-floor` for always full. The Game Mode trial and its Info.plist keys are removed.

Still open: what the floor costs in power over a long session (the GPU at its top clock, about 14 W
against 5 to 6; on battery it matters); a floor only as large as needed, or only when the lens
pass's time shows the clock going down; whether `CAMetalDisplayLink` with a frame-rate range
tells macOS the rate wanted, which would be the proper way (F16).

### F4. No graceful fallback past 8.3 ms (checked)

Once a frame costs more than a refresh, two are in flight and the next is left out: an irregular
60 to 84 frames a second, commit-to-panel depth alternating 3 and 4, 240 to 280 of 600 refreshes
showing the frame before again. That is the ghosting and the low-frame-rate look. It recovers
when the load drops. Home already spends 5.6 of the 8.3 ms, so a 1.5× slowdown is enough.

### F5. The display's queue stays one deeper (checked)

`DisplayPhase.shown` calls a frame deep against the shallowest of the last 240 frames. After 2 s
at depth 3 the shallowest is 3, nothing is deep, and no drain fires: thousands of frames at
"3: 600", emptied 0 times. Pose to eyes went from 20 ms to 28 ms and stayed.

### F6. The cover check says "composited" from second 1

Both sessions logged "composited" within seconds and never "straight to the display again",
while the depth early on was the direct path's. The window found over the headset's is likely
the pointer's own or a system one: the line carries no signal as it is.

### F7. The Videos wall redraws whole on the main thread (checked)

Only Home and the launcher have `hoverIsLocal`. The wall (2336 × 1456) redraws whole at every
change of hover, every arriving picture and every 0.9 s preview tick, rescaling its pictures at
high interpolation each time: 291 slow redraws in the session, 15.6 ms on average, 19.4 at
worst, two refreshes each.

### F8. Opening things stalls the main thread

A browser window: about 0.7 s (144 ms, 464 ms and 73 ms, around the virtual display's creation
and the first web view). A video from the wall: about 70 ms outside the frame, then a 33 ms
first frame. Launch: 296 to 440 ms. One 3.5 s stall 20 s into the earlier session, unexplained.

### F9. Browser and video costs

Browser open: 89 to 174 captures a second (424 to 940 MP), GPU 9 to 15 ms a frame, the window
server at 15 to 42 % of the GPU, 87 to 112 frames a second. Video: each frame converted from YUV
to RGBA at full size (up to 8192 × 4096) before the scene samples it.

### F10. Controller: the gates were set on other pictures (checked)

`SCAN_RMS` 1.2 px and `MAX_RMS` 2.0 px were chosen on the rectified captures (1.0 px there). In
the fisheyes the live fit has a median of 1.5 px and a 90th percentile of 1.8. `SCAN_RMS` gates
the search over every heading, the single-camera path and the heading-jump override, so finding a
lost controller again is mostly refused. Found in 88 % of exposures while seen; 94 of 849 seconds
under 50 %. The cameras themselves hold 60 exposures a second: the worker is not behind.

### F11. Controller: the IMU's orientation is the prior, and vision never corrects it

The orientation filter (`sense.rs`) holds "up" from the accelerometer whenever its length is
within 15 % of g, which a swinging hand passes through. The heading and lean the cameras see stay
in the tracker and the app; nothing goes back into the filter. The app hands the solver the
newest orientation, not the one at the exposure. ROADMAP measured 4 in 10 fast exposures lost
with LEDs in sight.

### F12. Controller: matching is not led by the predicted place

Following starts from the last place plus a constant step in the camera's frame; the head's turn
is not taken out, and `PlaceFilter`'s prediction never reaches the solver. Both hands' trackers
get every spot; no spot is marked as the other controller's.

### F13. Controller: wrong places (checked)

A lost hand is drawn where it was for up to 3 s (`PlaceTuning::CONTROLLER.lost`). Every fix has
the same 2 mm noise, five sightings from one camera or fifteen in stereo; the only test is a
0.35 m jump. Gravity is taken off with the yaw alone (`feed_place`): the lean the cameras see is
not used, and 20° of tilt error is about 10 cm over the quarter-second coast. The hand-fitted
camera numbers add 2 to 3 cm of systematic offset at 0.5 m.

### F14. Controller: spots

A fixed threshold of 200 on raw pictures at the passthrough exposure (about 252 in the rectified
pictures' terms, so dim or edge-on LEDs drop out); no shape test, merged spots dropped; 70 % of
`[cameras]` lines show spots that are not LED-sized. No exposure or gain control is known.

### F15. Hardware not used

| Capability | State | Worth |
|---|---|---|
| Camera mode 4: four fisheyes, 512 × 508, short exposure | unused | made for controller tracking: no room light, less blur, hands above about 40° |
| Modes 12/15: tracking pictures interleaved with cropped ones | unused | tracking and passthrough together |
| USB interface 8 "LED Detector" (9 "Relocalizer", 10 "VD") | never claimed | may carry the headset's own LED detections; undecoded anywhere public |
| `dp_frame_count` / `dp_line_count` in each IMU record | parsed, ignored | the panel's own refresh clock (ROADMAP 19.6) |
| The SLAM packet's state field (`unknown1`, normally 3) | ignored | could gate bad head fixes |
| Eye tracking (interface 5) | unused | foveated rendering: GPU headroom (ROADMAP 19.14) |
| Controller haptics, adaptive triggers | unused | not tracking |

Already used as fully as Monado does: every IMU sample at 2000 Hz, the SLAM pose, the lens
calibration, the scanout correction per row, the IPD dial, proximity.

### F16. Techniques from outside

- Asynchronous timewarp on a real-time thread (`thread_policy_set` time constraint, an
  `os_workgroup`); one report of over 10 ms of jitter on Apple Silicon even so: measure.
- `CAMetalDisplayLink` (macOS 14): the drawable and its presentation time in the callback,
  `preferredFrameLatency`. One report that it failed off the main thread.
- Pacing against the panel's clock (Monado's `u_pacing`, Meta's Phase Sync).
- Constellation tracking as Monado's does it: blob ids carried between frames, pose scored
  against a prior with LED size and occlusion, P3P with RANSAC, one filter for place and
  orientation; its LED sync refinement (`t_led_sync_refinement.c`).
- An error-state Kalman filter over pose, velocity and both biases.
- A 1-euro filter for the pointer at rest.

### F17. With a window in VR everything lags: the window server, not the indicator alone (2026-11-20, open)

The user: with the browser or a Mac window in VR, the page, the dock and everything else lag
and stutter as the head moves; the video player does not do this. "Displays have separate
Spaces" off (checked: `spans-displays` 1) changed nothing: that lead is closed.

Worn (`…session7-browser.log`, `…session8-spaces-off.log`): from the first capture
`StatusIndicator` (level 2147483630) is over the headset's window, frames take 3 and 4 refreshes
from commit to panel, mixed, 130 to 250 of 600 a refresh off their predicted moment, the
orientation 32 to 36 ms old when seen (20 with nothing open), the window server at 20 to 39 % of
the GPU. Two faults of this branch found there and fixed: the queue stayed at depth four after
the window left (the drain had given up for good: it now tries again every half minute and
starts over when the picture is direct again, `DisplayPhase.expect`), and the cover check's
"from the pointer's level up" had hidden the indicator (only the window server's "Cursor"
window is left out now).

Unworn, 32 s each, `open -g … --app halliday:browser`:

| Run | Depth | Window server's GPU share | Orientation's age |
|---|---|---|---|
| nothing open | 2 | 2 to 7 % | 19 to 20 ms |
| an empty virtual display (`--virtual-display-trial`) | 2 | 2 % | 20.0 |
| the indicator alone (`--display-stream-trial`: a CGDisplayStream of the main display) | 2 (3 for 2 to 9 %) | 13 to 14 % | 20.1 |
| both of those | 2 (3 for 4 to 9 %) | 13 % | 20.4 |
| a browser window, start page | 3 | 7 % | 27.4 |
| a browser window, a static page | 3 and 4 | 39 % | 34.3 |
| … `--shared-capture` | 3 | 27 % | 26.5 |
| … `--virtual-display-hz 60` | 3 and 4 | 39 % | 34.0 |
| … `--virtual-display-1x` | 3 and 4 | 37 % | 32.6 |
| … `--capture-fps 10` (20 captures a second, from 105) | 4 | 29 % | 34.4 |
| … the display taken from the window server (`CGDisplayCapture`, shield level) | 4, 73 frames a second | 53 % | (removed) |

So: the indicator over the headset's window costs the window server 13 % of the GPU but leaves
the frames at depth two; an empty virtual display costs nothing; neither the virtual display's
size, its rate nor how often the streams deliver is the lever. The delay comes with a real
window on the virtual display under capture, and with it a window server at 27 to 39 % of the GPU
for a page that doesn't change. What keeps it that busy is not found yet. Next: a window there
with no capture; a capture of an empty virtual display; a plain AppKit window in place of the
web view; `MTL_HUD_ENABLED=1` to read "Direct" or "Composited" in each case.

Later the same day, two more runs (`--no-capture-trial`: windows on the virtual display,
no stream started):

| Run | Depth | Window server's GPU share | Orientation's age |
|---|---|---|---|
| a browser window, a static page, nothing captured | 2 | 3 % | 19.4 ms |
| the same with the indicator there (a CGDisplayStream of the main display) | 3, steady | 14 % | 27.3 |

So it takes two things together: the indicator over the headset's display (the picture then
goes through the window server) **and** a window on another display for the window server to
keep. Then every frame is a refresh later, steadily; and with ScreenCaptureKit's streams
loading the window server (27 to 39 % of the GPU) it becomes three and four, mixed, which is
the stutter. Without the indicator on the headset's display a window in VR costs nothing.

Where the indicator is: the window server's own windows at level 2147483630, 28 × 28 points in
the top right corner of **every** display, the headset's included (two each), for as long as
anything captures the screen and a few seconds after. CGDisplayStream brings it as
ScreenCaptureKit does. `CGDisplayCapture` doesn't remove it (its level is above the shield's).

Leads, in order:
1. Apple's own switch for it: "Hide privacy indicators on external displays"
   (support.apple.com/118449, macOS 14.4 and later): from macOS Recovery,
   `system-override suppress-sw-camera-indication-on-external-displays=on`, then the setting
   under Privacy & Security. Written for the camera's and microphone's dots; whether it also
   takes the screen recording's off the headset's display is to be tried (on one's own Mac,
   by choice). It can't be asked of everyone who uses Halliday, but it would prove the cause.
2. A steady extra refresh in place of the mix: fewer streams (`--shared-capture` gave depth 3
   steady, 26.5 ms), the prediction and the drain told of it (`DisplayPhase.expect(3)` is).
3. Pictures of windows without a screen capture: for Halliday's own browser, the web view's
   content some other way; for the Mac's windows, a capture that doesn't count as recording, if
   there is one.

**Lead 3 works for Halliday's own browser** (2026-11-20, a trial since removed). On this macOS a web view's page is a
tree of layers in Halliday's own process (`WKCompositingLayer`s, the tiles holding their
pictures): no capture is needed to have it.
- `CALayer.render(in:)` (CoreGraphics, the CPU) draws it right, upside down, in 55 to 59 ms for
  2800 × 1720: too slow, but proof the picture is ours to read.
- `CARenderer` into a Metal texture: empty when drawn in the same turn the layer is given;
  drawn 0.3 s later, with the web view's layer taken out of its window's tree, the page is
  there (9 ms the first frame, 0.1 to 0.3 ms of the main thread after), at one pixel a point in
  a corner and upside down, both a matter of a parent layer's transform.
To build (C8): a `CARenderer` per browser window into the texture its `QuadLayer` shows, drawn
when `updateBounds` says something changed, mipmaps after; the window stays on the virtual
display for input. To find out first: whether it works with the layer left in its window
(the run below), whether WebKit keeps the layers current once detached (scrolling, animations),
what a video's layer gives (it may be hosted from another process: then "Watch in VR" is its
way), pop-up menus (windows of their own), and immersive pages' stamped canvas.

**C8, built 2026-11-20 (not yet run on the headset, which was unplugged):**
`PagePicture.swift`. One of Halliday's own windows (`WindowManager.addOwn`: the browser) is
drawn by a `CARenderer` from its content view's layer, left in its window, into a mipmapped
texture its `QuadLayer` shows; the layer's `sublayerTransform` scales its sublayers to pixels
and turns them upright (about the layer's anchor point, its corner); drawn only when
`updateBounds` says something changed; on the frames' own command queue. No capture is started
for such a window: the display's capture is started only when something needs it (a menu or
dialog, an immersive page) and ended two seconds after nothing does (idle, it still brought the
indicator). Seen in snapshots on the Mac's screen: a static page right; a page with a CSS
animation, text changing twice a second and scrolling by script follows (`pages=100` in two
seconds); **a video in the page is blank** (another process draws it), so a window whose page
has a video playing is captured meanwhile by a stream of its own (`setCaptured`, from
`BrowserWindow.bestVideo.playing`), its last picture from its layers staying until the stream
delivers; an immersive page likewise (`capturesEveryFrame`). `--capture-pages` for all captured
as before; `pages=` in `[stat]`.
Worn, 2026-11-20 (`…session9-direct-browser.log`, a minute): substantially
better. With the browser open: no indicator, no capture, depth 2 for 589 to 598 of 600 frames,
the orientation 19.5 to 19.9 ms old when seen (32 to 36 before). Still there in that minute:
stretches where 171 to 578 of 600 lens passes waited for a drawable and the scenes fell to 68
to 97 a second with the GPU at 7 ms a frame (18 late main threads): not understood yet, next
to look at.
To do: pop-up menus and dialogs (captured while open: is the switch seen?); typing
and the caret; resizing the window; several windows and tabs; "Watch in VR" from a page; an
immersive page end to end; the Quest apps' web half (`QuestAppWeb`, a tab of the browser). A
test run once stayed running without opening its browser window and ignored a polite quit:
not reproduced, to watch for.

Trial flags left in for this: `--display-stream-trial`, `--virtual-display-trial`,
`--virtual-display-1x`, `--capture-fps N`, `--no-capture-trial`.

### Ruled out (for the session looked at)

Capture leaks, main-thread accumulation (timers, panels, the companion), clock or tracking drift,
video decode latency, a lock held against the pose query (0.2 to 0.7 ms from scene to latch, "0
without a pose"). Memory: not measurable from the logs.

## Plan

### C1. Measure first 🟡

- C1.1 ✅ 2026-11-20. `[stat]` now ends with `scene=` and `lens=` (the lens pass's median and
  shortest GPU time: fixed work, so a rise means a slower GPU), `thermal=`, `low-power`, `mem=`;
  a `[thermal]` line at launch and at each change (`SystemState.swift`, `FrameStats.passes`).
- C1.2 ✅ 2026-11-20. The cover check leaves out windows at the pointer's level: both sessions'
  "composited" was the window server's "Cursor" window. Not yet seen on the headset.
- C1.3 ⬜ One 20-minute session with `sudo powermetrics --samplers gpu_power,thermal -i 5000`
  beside it, to settle F3. The new `[stat]` fields may settle it alone.

The 20-minute session's log is kept in `recordings/logs/2026-11-20-headset-20min.log` (every
launch, test runs included, replaces `~/Library/Logs/Halliday.log` and its predecessor).

### C2. Quick fixes 🟡

- C2.1 ✅ 2026-11-20 (not yet run on the headset). The drain compares with a floor that lasts:
  the shallowest depth of the last two seconds or, when lower, of the session so far
  (`DisplayPhase.floorDepth`), given up when three drains against it don't hold or it hasn't
  been reached for five minutes. To check in the next session's log: "refreshes from commit to
  panel" back at 2 after a load ends, and "emptied N times" not climbing while composited.
- C2.2 🟡 2026-11-20. The wall: `hoverIsLocal`, one tile redrawn for its hover, its picture
  arriving or its preview's turn (`redrawTile`, `redraw(at:region:)`), tiles outside the
  redrawn part skipped, pictures scaled to their tile off the main thread as they arrive
  (`prepare`, in the panel's pixel format), names' line breaks kept. Measured on the Mac's
  screen with four made-up videos: redraws 6 to 11 ms, from 15.6 on average and 19 at worst in
  the session. Still over a refresh: one tile alone takes about 2 ms for its picture through
  the rounded clip, 1.6 for its shade and badges, 3 for its highlight and name. Left: a tile
  composed whole off the main thread and copied in, or C3, which hides it.
- C2.3 ⬜ Controller gates for the fisheyes (F10). **Waits for a capture**: every file in
  `recordings/cameras/` is of the rectified 640 × 640 modes; none is of mode 0x10. Needed: a
  worn `--camera-dump` in the default mode, a minute of ordinary use and a minute of fast
  swings, both controllers. Not changed blind: at 1.97 px a wrong heading passed before.
- C2.4 ✅ 2026-11-20 (not yet run on the headset). `PlaceTuning.unseen`, 0.6 s: after that
  `place` gives nothing and the app draws its guess (since 2026-12-08 `LostHandGuess`: carried about the elbow, not a spot beside the body); the beam's start glides
  between the two (`beamStartOffset`, 70 ms). `lost` stays 3 s for what is one track.
- C2.5 ⬜ Fixes weighted by sightings, spread and one camera or two; a gate on unlikely ones
  (F13). With C2.3's capture, to have numbers.
- C2.6 → C5.3 (the lean is the app's today; taking gravity off with it belongs with the
  orientation's correction).
- C2.7 ✅ 2026-11-20. The IMU and SLAM reader threads are user-interactive
  (`time::make_thread_interactive`). The cameras' thread is left as it was: it decodes
  pictures, and shouldn't compete with the frames.

### C3. The asynchronous lens pass (ROADMAP 19.4) 🟡

- C3.1 ✅ 2026-11-20 (unworn; not yet seen by eye). `AsyncLens.swift`: one picture presented in
  each refresh's window (the windows end 0.75 of a period after each refresh, from the times
  macOS reports frames shown at). A scene drawn within its window is shown at once, as before;
  at a window's end with nothing shown, the newest scene is shown again, its lens pass turned
  to the head's orientation for that refresh; a scene that arrives after its window waits for
  the next. Three eye textures (the newest scene's kept whole). The windows' ends are kept by
  a real-time thread (`thread_policy_set`, time constraint): as an ordinary thread at the
  highest class it woke 1.3 ms late on average and 353 of 600 refreshes were missed; real-time,
  0.00 ms on average, 0.22 at worst. A scene shown again may be turned up to 80° (5° for a
  frame's own late latch); past the picture's edge the lens pass fades to black.
  Measured on the headset with nobody wearing it: as before with all scenes drawn (120 a
  second, every frame two refreshes from commit to panel, the orientation taken 19.2 ms before
  a frame is seen); with `--slow-frames 4` (one scene in four drawn) 450 of 600 refreshes
  showed a scene again and none showed a frame twice, all at depth two, none mis-aimed. Found
  on the way: the drain needs depth two expected from the start (frames began at three and
  stayed), and a lens pass waiting for a drawable (7.4 ms each, the layer's three all queued)
  is its own sign of a queue too deep: one window is then left empty.
  `--no-async-lens`, `--lens-deadline F`, `--slow-frames N`.
- C3.2 🟡 Worn, 2026-11-20 (`…session6-async.log`, `--slow-frames 4`, 74 s). The user: smooth;
  what moves by itself looks 30 a second, as it should. With nothing open: 447 to 450 of 600
  refreshes a scene shown again, none repeated, depth two. With a browser window in VR
  (composited, depth 3 to 4): lens passes waited for a drawable and the drain left a window
  empty every second for nothing (16 repeats in 600); its tries now back off as the depth
  drain's do. Still to do worn: ordinary use without `--slow-frames` (the wall, opening the
  browser, a video).
- C3.3 ⬜ Position as well as rotation (near panels swim as the head moves through a stall).
- C3.4 ⬜ When the GPU is the one behind, the lens pass queues behind the scene on the GPU and
  may miss its refresh: to measure worn (the `async lens` line beside `judder`).
- C3.5 ⬜ `[hitch]` lines still call a scene left out a refresh lost: reword, and count the
  refreshes really lost (the judder line's "showed the frame before again").

### C4. Shedding load ⬜ (after C3)

When the GPU's median passes about 85 % of the period for 2 s: the eye size down a step
(2304, 2000, 1728), cheaper glass and layer filtering, then a steady half rate under C3 in place
of an irregular 80. Back up when there is room again.

### C5. Controller: prediction and orientation ⬜

- C5.1 The search starts from `PlaceFilter`'s place at the exposure, through the head's pose,
  gated by its covariance; the orientation at the exposure from a buffer in `sense.rs`.
- C5.2 Spots claimed by the other controller are marked.
- C5.3 The heading and lean seen go back into the orientation filter (and the gyro's bias).
- C5.4 Orientation from the LEDs alone when six or more are seen (P3P, RANSAC, refined), blob
  ids carried between frames.
- C5.5 One error-state filter in place of the per-axis ones.

### C6. Controller: the tracking camera mode ⬜

First the cheap experiment: claim interface 8 in `halliday-probe` with a controller moving and
look at what comes. Then mode 4 (or 12/15 beside passthrough): four lens models, the top ones
fitted from LED fixes.

### C7. Later ⬜

- Video sampled as YUV in the scene shader (F9).
- The virtual display and a warm web view made ahead of time (F8).
- Pacing against the panel's clock (`dp_line_count`), `CAMetalDisplayLink`.
- LED sync refinement; a 1-euro filter on the pointer; calibration refined online.
- The `IOSurface … fClientTask not found` kernel lines, two a frame: trace them.

### F3e. The clock falls again with the browser open (2026-12-07) ⬜ a fix kept in reserve

With PR #18's compositor the clock held in sessions on Home and in games, and the floor was not
kept. It does fall with Halliday's browser open, measured with nobody wearing the headset
(`open -g … --no-activate --sample-home --mute --no-companion --setup-done --app
halliday:browser`, five minutes each):

| Run | Lens pass, shortest | Scene | Refreshes lost |
|---|---|---|---|
| Home only, 120 Hz | 1.40 ms | 3.9 ms | 0.04 % |
| Browser, 90 Hz (the refresh rate lost: see below) | 3.19 ms | 12 ms | about 0.7 % |
| Browser, 120 Hz | 2.7 to 3.2 ms | 10 to 11 ms | about 0.6 % |
| Browser, 120 Hz, with the GPU floor | 1.40 ms | 5.1 ms | 0.13 % |

- Within a minute of the browser opening the lens pass's shortest time goes from 1.40 ms (the
  full 1398 MHz) to about 3.2 (612 MHz). A scene then takes longer than a refresh; the
  compositor shows each scene twice, and a lens pass that arrives while a scene is on the GPU
  waits behind it: the `[gap]` lines of these runs show the late present's GPU work at 14 to
  21 ms where it is 2 to 4 otherwise.
- Both worn browser sessions of 2026-12-07 were in that state for 83 % of their `[stat]`
  lines and lost 0.9 and 1.0 % of refreshes. A worn game session the same day kept the clock
  (1.58 ms) and lost 0.19 %.
- Why the browser and not Home is not known: the scene costs the same at the full clock (4.0
  against 3.9 ms).
- Found on the way, and fixed: the browser's virtual display arriving put the headset back at
  90 Hz whatever rate was chosen (`HeadsetRefreshKeeper`).
- The floor as tried is the 2026-11-20 one rebuilt on the compositor: a rule of its own,
  tested (`GPUFloorDuty`: it starts full, rises by a third when a 30-frame window's median
  cost passes 0.72 of a refresh, falls slowly under 0.55, and steps aside while a game or an
  immersive page presents), `GPUFloor` doing the work between frames, fed from
  `Renderer.renderLatched`, `floor=` in `[stat]`, `--no-gpu-floor` and `--gpu-floor`. It costs
  GPU share (Halliday 70 % to 95 % in the run above) and so power and heat, which is why it
  waits for a worn comparison: the one worn try lasted 45 seconds. It is not on main; the
  person keeping this repository has it on a local branch. To judge it: the browser for
  several minutes each way, the `[presenter]` lines' `refreshGaps` and the lens pass's
  shortest time in `[stat]`.
- What the floor does not explain: the 0.1 to 0.2 % left with the clock held, where
  Halliday's work is on time and the picture is shown a refresh late (ROADMAP 1.7).

## Log

- 2026-12-07: the clock falls with the browser open (F3e); the floor rebuilt and measured
  unworn, kept in reserve.
- 2026-11-20: investigation, this file. C1.1, C1.2, C2.1, C2.4, C2.7 built; C2.2 in part.
  `make lint test smoke` pass.
- 2026-11-20: the GPU floor adaptive and on by default, committed (4418627); the
  asynchronous lens pass built and measured unworn (C3.1).
- 2026-11-20: lid-open session, then the cause found unworn (F3d): `--gpu-floor`
  holds 120.
- 2026-11-20: third session with powermetrics (F3c): a 10 W thermal budget caps the GPU.
- 2026-11-20: second headset session, 100 s (F3b). C1.2 and C2.1 seen working.
