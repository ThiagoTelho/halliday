# Roadmap: work that does not need the headset

*Started 2026-11-09 and kept current as the work goes. Complements [PLAN.md](PLAN.md) (architecture
and milestones M0–M11). Each workstream lists its steps, what "done" means and how it is verified,
with what was measured and decided along the way. Mentions of "the design canvas" and its boards
are the maintainer's private design board; [ui.md](ui.md) holds the rules it settled.*

## Order and dependencies

```
W1 Tracker ──┐
             ├──▶ W3 Rust→Swift bridge ──┐
W2 Lenses ───┘                           ├──▶ W4 Simulator + compositor ──▶ W5 Mac windows in VR
                                         │                              └─▶ W6 VR video player
W6 VR video player ──▶ W9 Browser + WebXR (9.2 hands video to W6; 9.5 needs W8)
                       └─▶ W10 Volumetric video & Gaussian splats (through W9's WebXR)
W11 Environment polish: real browser (A), Night Glass VR interface (B), arranging panels (C), comfort (D), controllers (E)
W12 Production quality: Mac windows that always work (A), reliable interaction (B), visual craft (C), places to be in (D)
W13 Home: built-in apps made for VR, launching the Mac's apps
W7 Phase 2 research   (independent, any time)
W8 OpenXR spike       (independent, any time)
W14 VR games under Wine: Halliday's own OpenVR runtime (after W7)
W15 A real OpenXR runtime on the Mac (after W8; W11.E's controllers feed it) ──▶ Quest games through Klepton,
    then OpenXR for Windows apps under Wine (with W14's bridge)
W19 Comfort: tracking and latency (after W1 1.6–1.12; recordings first, then the frame loop)
```

Recommended sequence: **W1 → W2 → W3 → W4 → W5 → W6 → W9**, with W7/W8 slotted in when useful.

---

## Work in bulks (from 2026-11-09)

Everything that doesn't need the headset is done in large groups. Inside a bulk nothing waits for
the user: each task is built, checked with snapshots, logs and the benchmark flags, and reviewed;
the user tests the whole bulk at its end. A bulk ends with a commit per coherent piece, updated
docs, and a test list for the user.

| Bulk | Theme | Tasks | State |
|---|---|---|---|
| 1 | **Trust**: clicks that never miss, Mac windows that always work | W12.B (B.1–B.3, pointer capture), W12.A (A.1–A.5), notices in VR, overlay panels always in front | ✅ built and passed by the user (2026-11-09) |
| 2 | **Home**: launch apps, recenter anywhere, windows that look right | W13.1 app launcher, W12 C.9 (quick settings fit, settings icon), C.3a rounded window corners, C.3b hover glow, W11 D.3 hold-to-recenter, C.4 remember layout; W12 A.7–A.9 (window bar buttons, apps from any Space, no wallpaper) | ✅ built and passed by the user (2026-11-09) |
| 3 | **Arrange and type** | W11 B.10 virtual keyboard, C.3 resize (corner handles), B.5 full Settings and the browser's own, browser extras (A.7, A.11 several windows), saber and recenter ring inside WebXR pages | ✅ built and passed by the user (2026-11-10) |
| 4 | **Design pass and a place to be** | W12 C.1 (round 2 of the design on the canvas), D.1–D.3 (environment system, 360° images, procedural places) | ✅ built and approved by the user (2026-11-10) |
| 5 | **Craft** | W12 C.2–C.8 (glass blur, shadows, edges, motion everywhere C.4a–e, type audit, one look, sound), B.4 feedback | ✅ built and passed by the user (2026-11-10); still open: C.7 curved panels, parts of C.4b/d/e and C.5 |
| 5b | **Placement** | W12 E.1–E.6 (one placement model, the dock's band, new windows in a free and visible spot, no overlaps, depth order) | ✅ built and passed by the user (2026-11-10); E.2 and E.6 partly |
| 6 | **Built-in apps and media depth** | W13.2–W13.5 (Files, Photos, Notes, Clock, Music), subtitles, audio tracks, HDR, MKV (W6); render size, 120 Hz virtual display, positional reprojection, WebGPU, WebXR Layers (W9, W10); cursor shapes, drag and drop (W5) | ✅ built and passed by the user (2026-11-10) |
| 6b | **Round 3: Home and layouts** | W13.6 home state (board 10), W12 E.7 layouts and drop places (board 11), W11 A.12 history page, W11 D.4 the dock stays with the user | ✅ built and passed by the user (2026-11-10) |
| 7 | **3D places and Phase 2 groundwork** | W12 D.4–D.5 (mesh path, the lounge), W7 research notes, W8 OpenXR spike | ✅ built; W8 done (real loader) |
| 8 | **A Windows VR game in Halliday** | W14.1–14.6: Halliday's OpenVR runtime for games under Wine, first with the OpenGL game through GameHub | ✅ built and passed by the user (2026-11-10): The OpenGL game runs in Halliday, from its start screen to playing |
| 9 | **Direct3D 11 games and a compositor's other work** | W14.7 (D3D11 frames, `vrtest`, the Unity game: generated OpenVR tables, SteamVR Input), W14.11 (overlays, skybox, fades, quit and focus, frame timing) | ✅ built (2026-11-10): The Unity game runs; 14.7 and 14.11 partly |
| 10 | **Frames without the copy** | W14.9: research, then frames through a window captured by ScreenCaptureKit, the copy as fallback | ✅ built (2026-11-11) |
| 11 | **Games from Halliday's interface** | W14.8 the Games app (board 15), W14.10 Halliday over a running game (board 14) | ✅ built and passed by the user (2026-11-11) |
| 12 | **Hands, overlay input, the headset's rates** | W14.4 hands placed by the mouse, W14.11 overlays that take the pointer (bridge v6), W14.9 measured at 90 and 120 Hz (`--test-headset`) | ◐ built (2026-11-11); partly passed by the user (2026-11-11): tested in the desktop view only (the Unity game: hands, trigger, Halliday over the game); to re-check on the headset |
| 13 | **Latency and a third game** | W14.9 `WaitGetPoses` waits for the previous frame's GPU work (pacing), W14.7 the Unreal game (Unreal 4: `IVRInput_006`, `IVRExtendedDisplay`) | ✅ built (2026-11-11); with the user |

Not in any bulk (needs the headset): the hardware session, re-checking bulk 12 on the headset (hands, overlay input, frame rates and latency), audio to the headset, Sense controllers
(W11.E), comfort tuning of sizes and distances.

## W1. Head tracker (Rust, `core/halliday-core/src/tracking/`) ✅ (on the headset 2026-11-12; position predicted too since then)

Turns the headset's SLAM poses (~60 Hz, ~23 ms old) and IMU (2000 Hz) into a pose predicted for the
moment a frame reaches the panel. Algorithm follows GAV's proven approach; frames follow Monado.

| Step | What | Done when |
|---|---|---|
| 1.1 | **Math:** quaternion multiply, normalize, rotate vector, exponential from angular velocity, yaw extraction; `Pose` | Unit tests for identities and known rotations |
| 1.2 | **VTS clock:** unwrap the 32-bit µs timestamps to 64-bit, apply the +500 µs fix for the second sample of each IMU pair, estimate the VTS→host clock offset (minimum-latency filter that follows drift) | Tests: wraparound, pairs, offset converges with jittery arrival times |
| 1.3 | **Head tracker:** ingest status and SLAM packets; IMU ring buffer; prediction = SLAM pose × integrated gyro since the pose (sub-sample start, as GAV) × extrapolation to the target time; quaternion continuity; Monado's 90° SLAM correction and SLAM→head offset; stale pose (> 0.5 s) is invalid | Synthetic tests: still headset, constant yaw rate, stale stream, jittery delivery |
| 1.4 | **Recenter:** yaw-only (keeps the horizon) and full | Tests: after recenter, forward is −z and pitch/roll are untouched |
| 1.5 | **Replay:** `halliday-probe track FILE` runs a recording through the tracker and prints prediction statistics | Works on synthetic recordings now; real recordings after the hardware session |
| 1.6 ◐ | **Steadiness** (the user, 2026-11-12: things fixed in space tremble with the headset; built 2026-11-13, not yet seen on the headset). Measured first, on the two worn recordings: `halliday-probe track` now prints the view's shake (how much one frame's step differs from the one before, while the head hardly turns and over all: `replay::HorizonEvaluation`). Most of it was the eyes' position, 0.37 and 0.49 mm a frame at 120 Hz while nearly still (4 to 9 arc minutes on a panel half a meter to a meter away; the eye notices under one): every SLAM pose moved the view at once, sixty steps a second, and a velocity taken from two shaking poses was carried up to 60 ms ahead. Now each pose's correction is taken over 60 ms, the velocity is carried less the slower the head moves (not at all at a standstill), and while the head turns under 10°/s the gyro that carries the orientation ahead is the mean of 24 ms (the approach Oculus described: smoothing and prediction set by how fast the head turns). On the recordings: position shake 0.06 mm (a sixth to an eighth), orientation shake 1.70′ to 1.16′ and 1.25′ to 0.60′, and the prediction's own error a little lower, not higher (0.145 to 0.131° and 0.072 to 0.064°; 1.05 to 0.77 mm and 0.82 to 0.53 mm). To see on the headset: whether what is left shows (the orientation's, mostly), and that a quick start of a turn doesn't lag. If it still shows: a recording of the user sitting still and reading, to measure against. | Things fixed in space stand still while the user does |
| 1.8 ✗ | **Under the display path's floor (tried 2026-11-13 to 15, dropped; no code kept).** What was ruled out: the headset is on the M2 Pro's own display output (the Thunderbolt dock only tunnels DisplayPort); `dprx_status` is 1, not the cinematic 2; the panel starts each frame 1.2 ms after macOS says one is shown, every time (no buffering in the dock or the headset; read from the frame and line counters every IMU sample carries). Presenting without vsync halved the head pose's age when seen (24.6 → 12.3 ms) but the user saw a great deal of ghosting and flicker at every edge: the swap landed low in the picture, wandering ±1 to 2 ms. Swaps timed into the panel's 0.6 ms blank from its line counter, with the frames paced from the swaps so the GPU did one thing at a time: macOS's own step from the GPU's end to the swap varies 0.2 to 2.9 ms, and only 108 to 171 of 600 landed in the blank, at 83 to 97 fps. With the public APIs the swap can't be placed that finely: vsync stays, and with it about 14 ms from the lens pass to the panel. The panel's brightness (31 of 31, never set by Halliday) was not tried: the user doesn't expect it to help. | — |
| 1.7 ◐ | **Late latching** (the user, 2026-11-13: what is fixed in space still shakes; built and measured on the headset's display the same night; worn 2026-12-07: panels stay in place, with a catch now and then: refreshes the display goes without, in bursts, of two kinds: with the browser open the GPU's clock falls and a lens pass waits behind a scene longer than a refresh (docs/COMFORT.md F3e, a fix in reserve), and, the clock held, 0.1 to 0.2 % with Halliday's own work on time, the cause not found yet; the log's `[gap]` lines). What the shake is: `halliday-probe imu FILE` and the worn recording's spectrum show no vibration of the headset itself (nothing above 20 Hz, no fan), only the head's own small movements, 3 to 16′ at 0.5 to 5 Hz and about 1′ at 5 to 12 Hz while sitting still. The tracking follows them, but the pose was predicted about 26 ms ahead of when a frame is seen (35 to 45 ms in the user's sessions, when frames queued), and no prediction follows a tremor that far (`halliday-probe track`: the orientation's error is 0.03° 12 ms ahead, 0.10° at 29 ms, 0.17° at 40 ms). Built (`LateLatch.swift`, `Renderer.renderLatched`): on the headset a frame is two parts; the main thread draws the scene into one of two eye textures and never waits for a drawable (it waited 4 to 9 ms a frame, up to more than a refresh, and frames were lost); a thread of its own, once the GPU has drawn the scene, takes a drawable, asks the tracker again for the same moment and encodes the lens pass, on a GPU queue of its own, turned by the difference (`distort_vs`, rotation only, per vertex of the lens mesh). Measured on the headset's display (lying still): frames finished 7 ms after they start (was 11 to 16), none waiting for a drawable, 119.9 frames a second, the orientation taken 24.2 ms before a frame is seen (26.3 before): a little less error, not the cure. What is left is the display path: the Metal HUD (`MTL_HUD_ENABLED=1`) says frames already go straight to the display ("Direct", with the layer opaque), and a frame is shown two refreshes after the refresh before its lens pass's commit, 12 to 14 ms after it, whether committed 3 or 5 ms into a refresh (holding it later gained 2 ms at most and lost frames; two drawables halved the frame rate; leaving frames out to empty a queue changed nothing: there is none). The other 10 ms are the panel's own: half a scanout and the 6 ms found by eye on 2026-11-12, on a busy Mac. To try on the headset: whether the shake is less with the latch than with `--no-late-latch`; then the 6 ms again with `[` and `]`, on a quiet Mac (a prediction past the panel's real time makes a tremor worse, not better). | Things fixed in space stand still while the user does |
| 1.9 ◐ | **What apps draw for** (the user, 2026-11-15: what is left of the shake hardly shows in videos and menus, and much more in 6DoF splats and in Quest apps). Those draw their own frames from a pose Halliday gave them, and Halliday moves the picture for how the head went on since: exactly for its turning, by one assumed depth (2 m) for its place, so what is nearer or farther slides, the more the older the frame. Measured first: the OpenXR runtime itself holds 120 frames a second at 2000 × 2040 an eye (`make openxr-metal-check FRAMES=1200` into `halliday-probe game-host --hz 120`: 1200 frames in 10 s), so the copy is not what limits an app. Built, not yet worn: the pose a Quest app and an immersive page get is the head predicted for when their frame is seen (`AppDelegate.headAhead`; the lead measured from the pose stamps, `GameBridge.lead`, `xrLead`), where it was the head of the frame it was sent in, 2 to 5 frames old when seen; `--no-app-prediction` to compare, `--reprojection-depth M` to try other depths; the log's `pose to eyes` line now says the app's own frame rate and the lead, the `webxr:` part of `[stat]` the page's. Next, by what those lines say on the headset: if an app draws fewer frames than the display shows, each is shown several times and only a truer depth helps (the scene's depth from the two eyes' pictures, or from the app). | Things an app draws stand still as the head moves |
| 1.10 ◐ | **Each row at its own moment** (the user, 2026-11-15: predicting for apps changed nothing to see, and the shake is in videos too: "if I shake my head by tilting up and down, the content shakes with it"). The panel lights its rows from top to bottom over about 7.7 ms of a 120 Hz refresh, and the whole picture was drawn for the middle row's moment: nodding at 100°/s, the top row showed the world 0.4° from where it belonged and the bottom row 0.4° the other way, so the picture stretched and squeezed with the head. GAV corrects it per row from the gyro; Halliday did not. Built, and worn 2026-12-07 (nothing stretches or leans in a quick turn): the lens pass turns each vertex of the lens mesh by the head's turning rate times its row's time from the middle (`LensWarp.scan`; `--no-scanout` to compare, `--scanout-scale -1` if the panel turns out to light the other way). If the content still follows the head after this, it is the mean delay: the `]` key (prediction 2 ms further a press) while nodding. | A nod doesn't move what is fixed in space |
| 1.11 ◐ | **A frame shown for the head it was drawn for** (the user, 2026-11-15, the clear picture at last: a vibration through the body, from a handheld vibration source, is absorbed in the menus and the video player and goes straight into what a Quest app draws, splats most of all). The OpenXR runtime sent every frame to Halliday with the head of the application's last `xrWaitFrame`, not with the pose in the frame's own layer; Klepton's client submits the pose its app really drew with, a frame or more older, and an engine drawing on a thread of its own has waited again before it ends a frame. Halliday then turned the picture from the wrong head: what the head did in between stayed in the picture, a slow turn as a small drag, a vibration whole. Fixed in `session.rs` (`drawn_for`: the head given at one of the last 32 waits that the layer's views are of, with its stamp; the layer's own pose when it is none of them), unit tested, `make openxr-metal-check` still 600 frames; the bundle's runtime comes from `make klepton`. With it, 1.9's prediction for apps is off unless `--app-prediction` (so far ahead it carries a vibration into the pose). Not yet worn. | The vibration test: a Quest app's world as steady as the menus |
| 1.12 ◐ | **Quick movements, everywhere** (the user, 2026-11-15, after 1.11 took the vibration out of Quest apps: quick movements of a few hertz still unlock what is fixed in space, in all of Halliday). Tried: carrying the turning's own change ahead too (`TrackerConfig.acceleration_window_ns`, the difference of two gyro means; `halliday-probe track` prints a table). On the two worn recordings it is no gain: 34 ms ahead 0.131° to 0.142° on one and 0.064° to 0.051° on the other at 4 ms, with the frame-to-frame shake doubled on both; left in, off. What the same table says again: the error is the horizon's (0.027° 12 ms ahead, 0.076° at 24, 0.131° at 34). **The suspect now: the 6 ms added by eye on 2026-11-12.** It was found before the late latch, on a busy Mac; 1.8 since measured the panel starting a frame 1.2 ms after macOS says it is shown. If the panel's delay is 1.2 ms and not 6, every pose is predicted about 5 ms past its moment, and what is fixed in space runs ahead of a quick head by its speed times that (0.5° at 100°/s). **Settled by the user the same day: at 0 it "improved tremendously"; 0 is the default now** (`--lookahead MS`, `[` and `]` still change it live). Left: whether a little below 0 is better still. | What is fixed in space stays put in a quick nod |
| 1.13 ◐ | **The view falling to 60–80 frames a second** (the user's "after some time, or after using macOS outside Halliday, ghosting and flicker on every edge", caught live on 2026-11-15). Measured in the session: Halliday's own GPU time a frame went from 6 ms to 16–18 (about 10 ms of real work at 80 frames a second, Halliday 71–86 % of the GPU's time, nothing else above 15 %; no thermal limit), in steps with no event logged, back to 7 ms twice; not passthrough (3 ms at most), not an open panel (the user saw it with none), not a video closing (tried: 5.3 ms after as before). **Not reproduced whole.** One part found: a Mac window whose content keeps changing is copied and mipmapped for the GPU every refresh (4.4 ms a frame with a still page, 7 to 9.6 with a changing one); windows are now copied 60 times a second at most, in turn (6.4 to 6.9). So that the next time says what it is: the `[stat]` line lists what a frame was made of, and the run before is kept (`Halliday.previous.log`; this session's log was lost to a test run). Still open: what else costs (several windows at once, the whole display's capture, mipmaps of large windows), and a frame that sheds work when it runs over instead of halving its rate. **Seen again 2026-11-16, and gone by itself:** `gpu=` went from 4.7 to 14–19 ms a frame (60–90 frames a second) for about nine minutes, from a moment while a web page was in VR, with no event logged and few captures (1–6 a second at first; 60–75 later made no difference); it ended the moment a game's frames started presenting and didn't come back. That `gpu=` is not all Halliday's own work: it is the span from a frame's start to its end on the GPU's clock, and 17 ms at 78 frames a second would be 133 % of the GPU, so the frames were waiting for other work. Suspect: the page itself, drawn by WebKit's own process (not proven). So that the next time names it: each `[stat]` line now ends with `gpu-share=`, every program's share of the GPU since the line before, from IOKit's per-process GPU time (`GPUShare.swift`; checked against Activity Monitor's figures). | 120 frames a second held through a long session with Mac windows in use |

## W2. Lens correction (Rust, `core/halliday-core/src/psvr2/distortion.rs`) ✅

| Step | What | Done when |
|---|---|---|
| 2.1 | Port Monado's `psvr2_compute_distortion_asymmetric` and its constants from `psvr2_distortion.c` | Values match Monado's C code at a grid of sample points (reference values generated by compiling Monado's function in a test harness) |
| 2.2 | Per-eye field of view (Monado's 53° up/down, 61.5°/43.5° in/out) and projection parameters | Tests |
| 2.3 | Distortion mesh: per eye, a grid of output positions with per-channel (R, G, B) source UVs, ready for a GPU vertex buffer | Mesh size and corner/center values tested; fallback calibration works |

Result: matches Monado's C function within 1 ulp at 1,156 reference points. Found along the way:
Monado's (and GAV's) fallback for calibration blocks older than version 4 leaves the rotation at
cos = sin = 0, which collapses the image to one point; Halliday uses an identity rotation instead
(tracked in [upstream-issues.md](upstream-issues.md)).

## W3. Rust → Swift bridge (`ffi.rs`, `halliday_core.h`, Swift wrapper) ✅

| Step | What | Done when |
|---|---|---|
| 3.1 | Opaque `HallidayHeadset` handle: open/close, reader threads inside Rust, link status (connected, full-speed link, lost) | Header test, Swift compiles against it |
| 3.2 | Calls for predicted pose at a host time, angular velocity, status (worn, Fn, IPD), brightness, calibration, distortion mesh | Swift wrapper `Headset` class; works without hardware (reports "not connected") |
| 3.3 | Replay mode: the same handle driven by a recording instead of USB | The simulator can play a recording as if a headset were connected |

Also added: `halliday-probe synth FILE` writes a synthetic recording (a head looking left and right)
so the app and simulator have pose data before real recordings exist. `make run ARGS="--replay FILE"`
shows the poses Swift receives.

## W4. Simulator and compositor skeleton (Swift + Metal, M3) 🟡 (4.2–4.5 done; 4.1 and 4.6 partly)

| Step | What | Done when |
|---|---|---|
| 4.1 | AppKit app shell: menu-bar app, settings window, headset-display detection (4000×2040), preview window fallback | Runs on the Mac's monitor |
| 4.2 | Render a test scene (floor grid, reference cubes, horizon) per eye into an offscreen side-by-side frame | Visible in the preview window |
| 4.3 | Final pass with the W2 distortion mesh; chromatic correction | Image matches GAV's pre-distorted look |
| 4.4 | Pose sources: mouse/keyboard (simulator), replayed recording, real headset | Switchable at runtime |
| 4.5 | Frame pacing with `NSScreen.displayLink` on the target display; frame statistics like GAV's `[stat]` line | Steady 60 Hz on the monitor, stats logged |
| 4.6 | Layer system: quad, cylinder and equirect layers fed by Metal textures/IOSurfaces | A test image on a quad layer floats in the scene |

Status:
- Done: scene ray-cast per eye with the asymmetric FOV (sky, floor grid, reference boxes); lens +
  chromatic correction through the W2 mesh; pose sources mouse / replay / USB on keys 1/2/3; pacing
  from `NSView.displayLink` on the output's own screen; `[stat]` lines; quad layers with analytic
  mip selection; `--snapshot` renders a frame offscreen.
- Measured on an M2 Pro preview window (2 × 1280² eyes): 60 fps, GPU ~1.7 ms, CPU ~0.2 ms per frame.
- Left: menu-bar shell and settings window (4.1); cylinder and equirect layers (4.6, with W6);
  IOSurface-fed layers (with W5); headset-display path untested until the hardware session.
- Since then (2026-11-10): settings are Halliday's own VR panels (W11 B.5) instead of a settings
  window, and Halliday is an ordinary app with a menu bar (W11 A.5), not a menu-bar app; 360°/180°
  surroundings are drawn by the scene shader (the video sphere, W6, and environments, W12.D) rather
  than as a general equirect layer; window captures and video frames arrive as IOSurface-backed
  buffers (captures are copied into mipmapped textures, W5). Still left: cylinder layers (W12 C.7)
  and the headset-display path.

## W5. Mac windows in VR (Swift, M4) 🟡 (5.1, 5.3–5.13, 5.15, 5.16 done; 5.2 and 5.14 open; 5.17 needs the headset)

| Step | What | Done when |
|---|---|---|
| 5.1 | Screen Recording permission flow; list windows; capture one window with ScreenCaptureKit into an IOSurface-backed texture | A live Mac window shows on a quad layer |
| 5.2 | ◐ | **Cost with many windows.** Measured 2026-11-10 in the desktop view (4000 × 2040) on the development Mac, Dusk, static test windows, GPU time per frame: no windows 3.6 ms, 3 windows 6.4 ms, 8 windows 8.6 ms (before that day's fixes: 5.1, 9.5 and 12.3 ms). What it was: the scene shader worked out every layer's shadow and glow for every pixel; it now skips a layer at once where the pixel is clear of it. Also: a window has a capture stream of its own only while another window overlaps it on the virtual display (`updateOwnCaptures`; streams cost CPU and window-server work, and macOS badges windows captured one by one), and window streams run at 60 fps. Measuring also showed that unchanged frames can't be told apart: ScreenCaptureKit reports the whole window as changed on every frame. | 8 windows within 8.3 ms (120 Hz) per eye on the headset: still above in the desktop view; to be measured per eye in the hardware session |
| 5.3 | Pointer: mouse-driven ray, hit-test against window quads, cursor drawn in the scene | Cursor tracks over windows |
| 5.4 | Input back to the app: synthesized `CGEvent` clicks, scrolls, drags at mapped coordinates (Accessibility permission); keyboard to the focused window | Can use Safari and Finder from the simulator |
| 5.5 | Experiment: windows on the main monitor vs a virtual display (`CGVirtualDisplay`, private API) | Decision recorded in PLAN.md |
| 5.6 | Placement: move, resize and recenter windows in space | Layout persists between runs |

Status and what we learned (tested on a MacBook Pro, single screen and two monitors):
- **Capture (5.1):** ScreenCaptureKit per window at Retina resolution, copied into mipmapped textures
  each frame. Minimized windows and windows in other Spaces or in full screen can't be captured;
  the log says why a window was skipped. `M` brings up to 4 windows in (never automatic). (Later:
  M opens the Windows panel and up to 8 windows come in, 5.9; capture went to one stream for the
  whole virtual display, 5.7, and back to a stream per window on 2026-11-10, W11 A.10.)
- **Virtual display (5.5, decided):** windows in VR are moved (Accessibility) onto an invisible
  `CGVirtualDisplay` (private API, isolated in `VirtualDisplay.swift`) and put back on quit. Without
  it, input failed whenever a real window was covered, overlapped or off screen (windows stranded
  where a disconnected monitor used to be).
- **Input (5.3/5.4):** delivering events straight to an app's process (`postToPid`) doesn't work —
  inactive apps ignore them. What works: an event tap redirects the real mouse to the matching point
  on the real window, so apps get genuine input and the keyboard follows activation.
- **Safety, learned the hard way (a session needed a forced restart):** the tap runs on its own
  thread doing math on a per-frame snapshot (`InputState`), never waiting for rendering or other
  apps; Accessibility calls run in the background with a 0.3 s timeout; a watchdog turns the tap
  off if frames stop for 1 s; the keyboard always passes (⌘Q, ⌥⌘Esc work); the cursor is parked
  on the main display when an interaction ends; no relaunch at login.
- **One cursor:** the mouse is locked to Halliday like a game (the Mac's cursor frozen and hidden);
  Control twice frees it or ends a window interaction; a click locks it again. (Since 2026-11-09
  the mouse is free at launch, and a click in the scene captures it.)

### W5 — remaining work

(5.6 and 5.11 continue as W11.C; 5.12 and 5.13, and the reliability of the window picker, continue as
W12.A.)

Ordered by priority. P1 blocks everyday use; P2 makes it comfortable; P3 is polish or needs hardware.

| # | Pri | What | Done when |
|---|---|---|---|
| 5.7 | ✅ | **Menus, popovers and dialogs.** Context menus, dropdowns, tooltips and sheets are separate windows (layer > 0) that open on the virtual display and are not captured today, so they are invisible in VR. Capture an app's child/popup windows while they exist and draw them over the parent window at the right spot. | A dropdown in Safari and a right-click menu in Finder can be seen and used in VR. Done: the whole virtual display is captured by one stream (each window is a region of it); other windows of a VR window's app on that display are found at ~15 Hz and drawn in front of their parent at the matching spot, hit-testable, never raised (raising would close them). Since 2026-11-10 each VR window has a stream of its own (W11 A.10); the display's stream stays for these popups |
| 5.8 | ✅ | **Right-click.** The right button is taken by "look around". Give it back to windows (e.g. right-click over a window = context menu; right-drag on empty space = look). | Context menus open from VR. Done: right-click over a window is a real right-click; right-drag on empty space looks around |
| 5.9 | ✅ | **Window picker.** A panel in VR listing the Mac's windows (thumbnails, app, title) to bring windows in and send them back one at a time, instead of "the 4 frontmost". | Any visible window can be added or removed individually. Done: M opens a panel (thumbnails, app, title; regular apps only) in front of the head; click toggles a window in/out of VR (max 8); unavailable windows are dimmed with the reason; M or Esc closes. `--picker-snapshot FILE` saves a frame of it for checks |
| 5.10 | ✅ | **Restore after a crash.** Save each window's original frame to disk when it moves to the virtual display; on the next launch (or by a menu command) put any leftovers back. Today a crash leaves windows wherever macOS drops them. | Kill Halliday mid-session, relaunch: windows return to where they were. Done: `WindowLedger.swift` writes `~/Library/Application Support/Halliday/moved-windows.json` before each move; leftovers are restored at launch (tested: a window moved away came back to its exact frame); SIGTERM/SIGINT/SIGHUP quit normally, which restores windows too |
| 5.11 | ✅ | **Window size changes.** When a window resizes (by the app or by the user), reconfigure its capture stream and layer; today the capture size is fixed when it starts. | Resizing a window keeps it sharp and correctly shaped in VR. Partly done: with display capture, a resized window updates its region and shape automatically; resizing *from VR* is still missing. Done (2026-11-10): resizing from VR is W11 C.3 (corner handles), and a window's own capture follows its size |
| 5.6 | ✅ | **Placement.** Grab a window in VR and move it (distance, angle, height); scale it; recenter the arc around the current head pose; remember the layout per app between runs. | Layout survives a restart. Done in W11.C (C.2 move and distance, C.3 resize, C.4 remember), W11 D.3 (recenter) and W12.E (placement, layouts) |
| 5.12 | ✅ | **Windows that can't come in today.** Minimized (un-minimize through Accessibility), in another Space (move to the virtual display), full screen (offer to leave full screen). Tell the user in VR why a window is unavailable. | Each case either works or shows a clear message. Done in W12 A.2, A.3 and W11 A.3 (a window in another Space is reached by activating its app) |
| 5.13 | ✅ | **New and closed windows.** Follow apps that open a new window (e.g. a new browser window, a save dialog) or close one, so the VR scene stays in sync. | Opening/closing windows updates VR without pressing M. Done in W12 A.4 and W11 A.4 |
| 5.2 | ◐ | **Cost with many windows.** See W5 5.2 above for the numbers (2026-11-10): 3.6 / 6.4 / 8.6 ms of GPU per frame with 0 / 3 / 8 windows in the desktop view, after skipping far layers in the shader and capturing windows one by one only when they overlap. | 8 windows stay at full frame rate on an M2 Pro (to be checked per eye on the headset) |
| 5.14 | P3 | **Text sharpness.** Supersampling or better filtering for small text; curved (cylinder) layers for wide windows; per-window resolution vs distance. | 11 pt text readable at 1 m in the headset |
| 5.15 | ✅ | **Cursor shape and focus cues.** While a window is in use, the cursor its app asks for (text beam, hand, resize arrows) is drawn at the pointer in place of the ring, read from the system cursor about 15 times a second (`AppDelegate.updateAppCursor`). | Built (2026-11-10), passed by the user with bulk 6. Left: showing which window has the keyboard |
| 5.16 | ✅ | **Drag and drop between windows.** A drag started in one window follows the pointer onto the others (the real cursor goes to that window on the virtual display; held there for half a second, the window comes to the front), and the release lands where the pointer is. Off every window the drag waits at its last point instead of jumping to the window's middle. | Built (2026-11-10), passed by the user with bulk 6. Left: double/triple-click reliability |
| 5.17 | P3 | **Headset mode.** With the PS VR2 as output: lock the mouse while the headset is worn (proximity sensor), no preview window, keyboard shortcuts that work without seeing the Mac's screen. | Tested at the hardware session |

## W6. VR video player (Swift, M5) 🟡 (6.1, 6.2, 6.5–6.7 done; 6.4 needs the headset)

| Step | What | Done when |
|---|---|---|
| 6.1 | AVPlayer → `CVMetalTextureCache` in native YUV; equirect 180/360 and flat-screen layers | 180° SBS file plays in the simulator |
| 6.2 | Port GAV's format detection (file name tags, track metadata, frame shape) | Unit tests on file names |
| 6.3 → W11 | Playback controls panel and resume positions moved to W11 B.11; the file picker to W11 B.12 | — |
| 6.4 | Audio routed to the headset's USB audio device when present | Tested at the hardware session |
| 6.5 ✅ | **Subtitles and audio tracks**: the file's own subtitle tracks (text comes from AVFoundation, Halliday draws it) and an `.srt` with the same name beside the file; a button in the player's bar (and the C key) goes through off and each choice; subtitles show as up to three lines in front of the viewer, below the middle of the picture (`SubtitlePanel`). A second button goes through the audio tracks when there is more than one. | Done (2026-11-10): an `.srt` beside a test video seen in a snapshot; passed by the user with bulk 6. Left: styling and position from the file, image subtitles (PGS), a size setting |
| 6.6 ✅ | **HDR video**: tracks with a PQ or HLG curve are tone-mapped to the SDR pipeline in the YUV conversion (linear light, highlights rolled off up to 1000 nits, BT.2020 → BT.709), instead of looking washed out. | Built (2026-11-10) from the standard formulas; passed by the user with bulk 6 (no HDR file was seen here). Left: real HDR output to the headset's OLED (needs the headset) |
| 6.7 ✅ | **MKV**: macOS can't read Matroska; when ffmpeg is installed on the Mac (Homebrew, MacPorts) the file's streams are repacked once into an MP4 in the caches folder (picture copied, sound to AAC, the first text subtitle track to `.srt`) and that is played; without ffmpeg a notice says what is needed. | Built (2026-11-10); passed by the user with bulk 6 (not run here: no ffmpeg on this Mac). Left: a bundled demuxer so nothing needs installing (licensing to be checked first) |
| 6.8 ◐ | **The view of a video, and one hand** (the user, 2026-11-15; built the same day, worn 2026-12-07: as described): the bar and the dock hide with a Sense controller too (they never did: its pointer moves with the head), only a trigger or grip brings them back, and the bar's hide button, cross or square puts them away at once; a 3D video is shown flat and dimmed while they are up (its depth fought the panels); the stick turns where "straight ahead" looks in a video around the viewer, until a recenter; zoom on the bar (50 to 250 %; a cinema screen's width); Halliday's master volume (half at first, remembered) on the bar and in quick settings, for videos, Quest apps and the interface sounds. | Seen in snapshots with a grid video. Left: on the headset; zoom and tilt remembered per file. **Videos made for passthrough** (built 2026-11-15 without a real file: none free was found): a video around the viewer with a flat backdrop (green, blue or black, chosen with the bar's eye button; a file named "passthrough" starts on green) shows the room there, through the passthrough cameras, which the choice switches on; seen with a made-up green-backdrop video on the headset's display, the room behind its subject. Since 2026-11-16 also a grey backdrop (no hue to key on: what is as grey and as bright as it goes, so grey things of the video's own at that brightness go too) and a mask carried in the frame (the picture in the upper or the left half, its mask in the other; a file named "alpha" starts on the mask below), both seen with made-up videos. **Automatic (2026-11-16; the user: not much success with the fixed colours, can the backdrop be found and followed?):** the player looks at the video itself twice a second for the one colour that covers a good part of an eye's picture, takes that as the backdrop whatever it is, sets how far from it a pixel may be by how much the backdrop itself varies, and follows it as the light changes; brightness counts little for a coloured backdrop (its folds and shadows) and in full for a black, grey or white one. It is the first choice of the eye button now and what a file named "passthrough" starts on. Seen with made-up videos: green, grey, and a teal backdrop lit unevenly, each removed whole with the subject kept, a green and a blue of the subject's own included. Left: a real file (the key's thresholds, edges, the grey's brightness); a mask packed another way (a fisheye frame's corners), whose layout has to be read from a real file. |
| 6.9 ◐ | **A video player worth looking at** (asked by the user, 2026-11-15: thumbnails that can be seen properly, and a more interesting interface for a video player in general; open to suggestions). Today the browser is a list of rows with small thumbnails, and the bar a row of controls. To propose on the design canvas before building: **a wall of posters** in place of the list (large thumbnails in a grid, 16:9 for flat films and a square crop of one eye for VR ones, the title and length under each, a badge for 180°/360°/3D and a line showing how far it was watched); **a "Continue watching" row** on top from the resume positions already kept; **a preview on hover** (a few frames of the video under the pointer, or its thumbnail growing with its details: resolution, length, format); **thumbnails over the seek bar** while scrubbing; **the bar in two levels** (what is used every minute: play, seek, volume, hide; and a second row or a drawer for the view: zoom, tilt reset, projection, stereo, passthrough, subtitles, audio), so it is narrower than today's 1088; **the title of what plays** and a "next in this folder" at the end; **folders as stacks** showing their first thumbnails. Thumbnails of VR videos are taken from one eye, not the whole side-by-side frame. **Built 2026-11-16** (the user asked to go straight to building, as with the companion; seen in snapshots with made-up videos, not yet in the headset): the wall of posters with badges, lengths, watched lines and folders as tiles; "Continue watching" as a place; the bar in two levels, 760 wide where it was 1088, with the video's name and what is left of it, and a view drawer above it. **The rest, built the same day** (seen in snapshots with made-up videos; the pictures changing in turn could not be seen in a still): a tile under the pointer shows three pictures from along its video and the frame's size; the picture and time at the pointer's place on the seek bar, in a small panel above the bar; a next button on the bar and "Next: …" with Play at a video's end; folders as their first four videos' pictures, with how many they hold. | Judged by the user in the headset |

Status: 6.1 and 6.2 done and tested by the user with real files. `VideoPlayer.swift`: AVPlayer →
AVPlayerItemVideoOutput in native YUV 4:2:0 (8/10-bit, video/full range) → GPU conversion
(BT.709/2020/601) into a texture used by the video sphere (360°/180°/fisheye in the scene shader)
or the cinema screen (quad layer, per-eye stereo, environment dimmed). Format detection is GAV's
rules ported to `core/halliday-core/src/video.rs` (unit tested), refined by track metadata and
frame shape. Keys: O open, Space, ←/→, F projection, G stereo, R recenter, X close.
Still to do: in-VR controls and file browser (now W11 B.11, B.12), MKV
(AVFoundation can't read it; GAV remuxes through ffmpeg), HDR (PQ/HLG) tone mapping, 6.4.
Since then (2026-11-10): the controls and file browser are done (W11 B.11, B.12), and so are
subtitles, audio tracks, HDR tone mapping and MKV (6.5–6.7). Keys now: O the file browser (⇧O the
Mac's file dialog), Space, ←/→, F projection, G stereo, C subtitles, hold R to recenter, X close. Left:
6.4 and HDR output, both with the headset.

## W9. Built-in browser with WebXR (Swift + JavaScript) 🟡 (9.1–9.4, 9.6 done; 9.7 partly; 9.5 is Phase 2)

A browser inside Halliday whose pages can enter VR through WebXR (`navigator.xr`), so VR content
sites work as intended. Background: no Mac browser offers WebXR for a headset (Safari only on
visionOS; Chrome's WebXR uses OpenXR only on Windows and Android). Halliday therefore provides the
WebXR API to the page itself, inside its own WKWebView, and composites what the page renders.

| Step | What | Done when |
|---|---|---|
| 9.1 ✅ | **Browser panel.** A WKWebView owned by Halliday, in a window on the virtual display, shown and used like any VR window (W5 input path); address bar, back/forward, tabs later. | Browse normally inside Halliday |
| 9.2 ✅ | **Watch in VR.** Detect `<video>` elements and offer to open the video in the native player (W6). | A video from a site plays in the W6 player. Done: `app/Resources/video-finder.js` (every frame, MutationObserver) reports page videos; the browser's "Watch in VR" button / V key pauses the page and opens the best one (playing, then largest) in the player with the page's cookies, Referer and user agent, resuming at the page's time; format from page title + file name, then the track. MSE (`blob:`) streams can't be handed off (logged). Theater mode hides VR windows while a video is open. Verified with a local page (format from the title) and w3schools' MP4 |
| 9.3 ✅ | **WebXR bridge, poses.** Inject a WebXR implementation into pages: `isSessionSupported('immersive-vr')`, `requestSession`, reference spaces, views with Halliday's per-eye FOV and IPD, and head poses fed from Halliday each frame. | A WebXR sample page reports the headset's pose and per-eye views. Done: Halliday's own implementation (`app/Resources/webxr-bridge.js`, written from the spec instead of vendoring webxr-polyfill): immersive-vr + inline, viewer/local/local-floor spaces, XRWebGLLayer drawing both eyes side by side (2 × 1440²) into the page canvas. Poses pushed via `evaluateJavaScript` (every frame in a session, 10 Hz otherwise); optics on page load. Verified: the Immersive Web samples detect WebXR and run a session (2 views, PS VR2 FOV, IPD 64 mm); three.js's roller coaster enters VR (~60 fps) |
| 9.4 ✅ | **WebXR bridge, frames.** The page renders both eyes into its WebGL canvas; Halliday captures it, tags each frame with the pose it was rendered for, and shows it as a projection layer with reprojection. | A WebXR scene and a WebXR video player run in the headset at the display rate, without visible judder. Done: the bridge puts the canvas full-page (2880×1440) and stamps each frame with its pose id (18 squares along the top edge, sized 1/360 of the canvas width); Halliday reads the stamp from the virtual display capture, looks up that pose and reprojects the frame (rotation) over the whole view. Measured in the simulator: ~53–57 page fps, every frame stamped, pose lag ~3 frames hidden by reprojection. Verified: three.js roller coaster and three.js stereo 360° video (`webxr_vr_video`). Headset feel still to confirm. Since then: the stamp starts 12 squares in from the left (the window's rounded corner, 2026-11-09); since 2026-11-10 the canvas size follows the browser's VR page size setting (1440 per eye by default, W10 10.2) and reprojection covers head movement too (W10 10.3) |
| 9.6 ✅ | **Pointer in WebXR scenes.** Until controllers exist, expose the VR mouse ray as an `XRInputSource` (target-ray mode `gaze` or `tracked-pointer`), with select events on click, so in-VR buttons (play, pause, seek) work. | A WebXR video player's in-VR controls work with the mouse. Done: the bridge exposes one `XRInputSource` (tracked-pointer, right hand, `generic-trigger`) whose target ray is the head rotated by Halliday's pointer; mouse down/up fire selectstart/selectend/select with an active frame; `inputsourceschange` announces it. The input source also has an xr-standard gamepad whose trigger follows the click (for engines that poll buttons, e.g. A-Frame controls and video players). In the simulator, mouse motion turns the head inside immersive pages (pointer centered). Halliday draws its pointer ring over the page. Verified: the Immersive Web input-selection sample draws its ray at the VR pointer and receives select with the ray pose |
| 9.7 ◐ | **Video-related gaps.** WebXR Layers are in the bridge (2026-11-10): `XRMediaBinding` quad, cylinder and equirect video layers, drawn by the bridge each frame into the canvas Halliday shows, with mono, side-by-side and top-bottom stereo; `XRWebGLBinding` projection layers (with a depth texture when asked). Still open: a user-agent option for sites that only enable VR on Chrome/Quest Browser. DRM video can't reach WebGL on any platform; 9.2's native player is the route for unprotected streams. | Test pages for every layer kind show in VR with stamped frames (2026-11-10); passed by the user with bulk 6. Left: the user-agent option |
| 9.5 | **Real WebXR (Phase 2).** A Chromium build with its OpenXR backend enabled on macOS, talking to Halliday's OpenXR runtime (W8). Full spec, best performance; large effort, only if 9.3/9.4 fall short. | WebXR conformance samples pass |

Risks: the polyfill route adds latency (pose to page, page render, capture) that reprojection must
hide; some sites check for specific browsers or features; DRM-protected video may not be capturable
(9.2's native handoff avoids that for unprotected streams).

## W10. Volumetric video and Gaussian splats through WebXR 🟡 (10.1 first viewer; 10.2–10.4 built; measurements and more viewers open)

Volumetric video (captured people and scenes as moving 3D) and Gaussian splats — static 3DGS and
4D Gaussian splats (4DGS, splats that change over time) — viewed in Halliday's browser through the
WebXR bridge (W9). These viewers are WebGL2/WebGPU pages (e.g. Spark and GaussianSplats3D for
three.js, PlayCanvas SuperSplat, 4DGS web players) that already work on Quest-class browsers, so the
route is the same as any WebXR page; what differs is that they are heavy and that they are 6DoF
content (moving the head matters, not only turning it).

| Step | What | Done when |
|---|---|---|
| 10.1 | **Feasibility on real viewers.** Run known WebXR splat and volumetric viewers in Halliday's browser (Spark's WebXR example, GaussianSplats3D, SuperSplat, a 4DGS player); fix bridge gaps they hit (required features, `framebufferScaleFactor`, depth). Record fps and splat counts per viewer. | A list of tested viewers with status and fps; static 3DGS runs in the headset. First result (2026-11-09, simulator, M2 Pro): a public **4DGS WebXR player** (three.js + Spark) enters VR and plays through the bridge; the page renders ~38–46 fps at 2 × 1440², every frame stamped, pose lag ~2.9 frames hidden by rotation reprojection; Halliday's compositor holds 60 fps (GPU ~3 ms). Confirmed working by the user. Next: Spark's static example, other 4D viewers, then the headset |
| 10.2 ◐ | **Performance budget.** Done (2026-11-10): the size offered to pages is a setting in the browser's settings (Fast 1080, Balanced 1440, Sharp 1800, Sharpest 2160 pixels per eye), `getNativeFramebufferScaleFactor` reaches the headset's 2048, any `framebufferScaleFactor` works (eyes rounded to even pixels, at most 2816 to fit the virtual display); the virtual display and window captures run at 120 Hz; `updateTargetFrameRate` (60 or 120) is honoured. Passed by the user with bulk 6. Left: WebKit itself keeps page frames near 60 fps (a private WebKit preference would lift it), and the measurements below | A mid-size scene (~1–3 M splats) holds the page's target rate on an M2 Pro |
| 10.3 ◐ | **Positional reprojection.** Built (2026-11-10): each frame's head position is kept with its pose id; when the head has moved since, the frame is reprojected as if the scene were 2 m away (rotation and translation), so leaning no longer drags the whole scene with the head. Passed by the user with bulk 6 (in the simulator). Without the page's depth, things much nearer or farther than 2 m still swim a little. Next, if it shows: depth from the page (`XRWebGLLayer`/projection layer depth) carried to Halliday next to the color. | Leaning sideways in a splat scene shows no visible lag (to be judged on the headset; in the simulator, room-scale W/A/S/D) |
| 10.4 ◐ | **WebGPU pages.** `XRGPUBinding` is in the bridge (2026-11-10): projection layers in a WebGPU canvas configured for the page's device (`colorFormat` bgra8unorm, rgba8unorm or rgba16float; a depth texture when asked), both eyes side by side; the "webgpu" session feature is offered when `navigator.gpu` exists. | A WebGPU test page enters VR with stamped frames (2026-11-10); passed by the user with bulk 6. Left: a real WebGPU splat viewer |
| 10.5 | **4DGS streaming.** 4DGS and volumetric players stream large time-varying data: check memory, decode and network behaviour in WKWebView over minutes of playback. | A 4DGS clip plays through without stalls |

Optional later: a native splat player for local files (`.ply`, `.splat`, `.spz`) rendered in Metal
by Halliday itself, if the browser route can't reach the performance needed.

## W11. Environment polish 🟡 (A–D done except A.13 and the headset feel of D.1; E needs the headset)

From daily use in the simulator (2026-11-09): the environment works but feels like a prototype.
Areas, in order of work. Builds on W5 (windows) and W9 (browser); W5's P2 items 5.6/5.11
are folded into W11.C.

### W11.A — A real browser

Status: A.1–A.6 and A.8–A.10 done and in daily use in the simulator (2026-11-09). Private tabs and
file upload/download have not been checked by hand yet.
State on 2026-11-10: every row below is done except A.13 (the capture badge), which is open. (Two
rows each carry the numbers A.9 and A.10.)

| # | What | Done when |
|---|---|---|
| A.1 ✅ | **Tabs**: several pages per browser window (tab strip, new/close/switch), the active tab hosts WebXR and "Watch in VR". | Open, close and switch tabs in VR |
| A.2 ✅ | **Pop-ups as tabs** (`window.open`, `target=_blank`), keeping the opener link so OAuth sign-in flows ("Sign in with Google/Apple/Microsoft") complete; pop-ups that close themselves close their tab. | Signing in to a site with Google works |
| A.3 ✅ | **Bring in the hard cases**: a click on a minimized window takes it out of the Dock, on a full-screen one out of full screen, then brings it in (`WindowManager.bring(_: Candidate)`). A window in another Space can't be moved from there (no public API; Accessibility doesn't even list it), so its app is activated first: macOS switches to the Space the window is in, it is moved into VR, and Halliday takes the focus back. | Done: a minimized test window and windows in another Space were brought in |
| A.4 ✅ | **Follow the apps**: a window an app opens after coming into VR follows it, wherever macOS opens it (the virtual display or one of the Mac's own): an ordinary window joins the others as a VR window of its own (`follow`, `adoptIfStandard`), a dialog is moved over its app's VR window, where it shows as a popup. Windows the app already had, and windows sent back on purpose, are left alone. A VR window that is closed or minimized leaves VR with a notice (`dropMissing`; hidden apps and Space changes are left alone). | Done: seen with a test app that closed one window and opened another on the Mac's main display while in VR. Reported by the user with a Mac app (a new window stayed on the Mac's monitor), fixed 2026-11-09 |
| A.5 ✅ | **App menus and shortcuts**: an Edit menu (⌘C/⌘V/⌘X/⌘A/⌘Z work in pages and fields — today they don't, the app has no menu bar); ⌘T, ⇧⌘N, ⌘W, ⌘L, ⌘R, ⌘[ / ⌘], ⌃Tab. | Copy/paste and shortcuts work in the browser |
| A.6 ✅ | **Page dialogs, uploads, downloads**: alert/confirm/prompt as sheets, file upload via an open panel, downloads saved to ~/Downloads. | A file can be uploaded and downloaded |
| A.8 ✅ | **Apps open into VR whatever the Mac's screen shows** (reported 2026-11-09: with Halliday or any other app in full screen, a launched app opened in a Space Halliday couldn't reach, and nothing came in; on a single monitor that made full screen unusable). Two changes: the preview no longer uses macOS full screen (the green button and ⌃⌘F cover the screen in the current Space, `toggleFillScreen`); and the launcher activates the app with the virtual display as the active display (`focusVirtualDisplay`), so a new app opens its window there, while an app that restores its windows elsewhere is reached by the activation's own Space switch. Halliday then takes the focus and the mouse back (`takeFocusBack`). | Done: with the Mac's screen in another Space, a test app launched from Halliday came into VR; passed by the user with bulk 2 (2026-11-09) |
| A.9 ✅ | **No wallpaper behind the windows** (reported 2026-11-09: closing an app showed the macOS wallpaper for a second). The virtual display's desktop is covered by a dark window of Halliday's own (`BackdropWindow`), and a window that goes off screen stops being drawn at the next refresh (1/15 s) instead of after the one-second confirmation. | Done: after a real close the scene is clean; the moment itself is for the user to judge |
| A.10 ✅ | **Windows that overlap on the virtual display show whole** (reported 2026-11-10 with a Mac app and a second window of it, worse after resizing): the virtual display (2880×1620 points) is smaller than what several large windows need, so they overlap there, and each window, being a region of one capture of that display, showed the part of the other that covered it. Every VR window now has a capture stream of its own (`SCContentFilter(desktopIndependentWindow:)`), so its picture is its own wherever it sits; the display's capture stays for menus and dialogs, and for a window until its own stream delivers. A click or a scroll on a covered window raises it on the virtual display first, Halliday's browser windows included. WebXR frames are read from the browser window's own capture. | Done (2026-11-10): with the test windows, one resized to cover another, the covered one shows whole (and shows the other with `--shared-capture`, as before). Known limit: an app may stop drawing a window that is entirely covered; moving the pointer over a covered window without clicking reaches the one in front |
| A.13 ✅ | **The capture badge** (reported 2026-11-10): while a window is captured, macOS 26 paints a small "being recorded" badge over its title-bar buttons (and adds a 66 × 20-point window of the app at that corner). In VR it showed on every window, and in scaled layouts drifted off it. Now the corner window is recognised (`WindowManager.isCaptureBadge`) and never drawn as a popup, the badge in the window's own picture is covered with the title bar's color from just beside it (`LayerData.patch`), and clicks on that corner are stopped (they would land on the badge; the bar under the window has the working buttons). Capturing the window from the display instead was tried: the badge is part of the window's pixels, so no capture leaves it out. Since windows are captured one by one only while they overlap another (W5 5.2), most windows aren't badged at all. | Done (2026-11-10): gone in snapshots of the test windows, in the arc and in Focus |
| A.9 ✅ | **Immersive pages shown above the page's own overlays**: sites put a "put on your headset" screen over everything during a session; the VR canvas now goes into the browser's top layer (popover), and the log says if something still covers it. | Done: a test page with a covering overlay presents every frame |
| A.10 ✅ | **Grip space on the VR pointer**: pages that drive their own VR menus take the controller's pose from the grip and skip input sources without one; the pointer's grip is its ray. The log's `xr usage:` line shows what a page uses. | Done: a 4DGS player's floating controls react (confirmed by hand) |
| A.7 ✅ | **Browser extras**: suggestions under the address bar while typing (bookmarks, visited pages by use, a web search; arrows and Return, or a click), bookmarks (the star, ⌘D), a start page with bookmarks and recently visited pages as the default home, find in page (the magnifier or ⌘F: the field searches the page, Return for the next match, ⇧Return for the previous), page zoom (⌘= ⌘- ⌘0). History and bookmarks are a JSON file in Application Support (`BrowserHistory`); private tabs neither write nor read it. | Done (2026-11-10): suggestions, the start page and find were seen working in snapshots; passed by the user with bulk 3. Later: an "all tabs" view, permission prompts (camera/mic); the history page is A.12 |
| A.11 ✅ | **Several browser windows** (asked 2026-11-10): the dock's Browser button, B, ⌘N or the button in a browser's bar open another window (up to four), each with its own tabs and bar. The current one (last used, or the one whose page is in VR) gets the keyboard shortcuts and "Watch in VR". | Done (2026-11-10): two windows seen side by side with their own bars; passed by the user with bulk 3 |
| A.12 ✅ | **History page** (asked 2026-11-10: history was kept but there was no page to see it): every visited page by day, newest first, with a search box that filters as you type; opened in a tab of its own (the History tab if one is open), never over the page in use, from the start page's History link, the browser's settings (Show history, beside Clear history) and ⌘Y; Halliday's pages link to each other with `halliday://history` and `halliday://start`. Private tabs are never recorded. | Done (2026-11-10), passed by the user. Later: removing single entries, history in VR panels rather than a page |

### W11.B — Night Glass: Halliday's own VR interface

Decided 2026-11-09: the environment follows the layout and sizing conventions of standalone
headsets (panels in an arc, a bar under each panel, a dock below, a pointer beam), with Halliday's
own look, **Night Glass**. The design reference and its rules are in [ui.md](ui.md).

| # | What | Done when |
|---|---|---|
| B.1 ✅ | **Building blocks**: `NightGlass` (colors, type, dmm sizes, glass/chip/symbol drawing), `VRPanel` (a Halliday-drawn panel with hover/press/click through Halliday's pointer), see-through layers blended far to near. | Done: the dock is built on them |
| B.2 ✅ | **Fix the causes**: a click fires if the release is on the control, near it, or within 24 dmm of where it was pressed; a held control keeps the pointer (neighbours don't light up); a mouse-up that never arrives is noticed within a frame and released by Halliday; in the desktop view the click that captures the mouse also aims the pointer at the clicked spot and counts as the click; only the frontmost panel under the pointer hovers, and a window behind a panel no longer takes its clicks (`InputState` blockers). While a window is in use, a press on one of Halliday's panels (a window's bar, the dock) goes to the panel through the event tap, drag included, without leaving the window (`panelPress` / `panelRelease`); only typing in Halliday (address bar, launcher) leaves it. | Done; scripted clicks open the browser and the picker from a free mouse in one click each. Dragging a window by its bar while its app is in use was reported as needing an extra click and reworked 2026-11-09; passed by the user with bulk 2 |
| B.3 ✅ | **The saber**: the pointer as a beam from below the chin (later: from a controller) to where it lands, with a ring cursor; brighter over a target, closing to a dot while pressed. | Done in the simulator (mouse) |
| B.4 ✅ | **Dock**: clock and pose source, Windows / Browser / Videos with an "open" dot and tooltips, Recenter. Placed 1 m away, 27° below eye level; recenter brings it back in front. | Done: everything reachable without the keyboard. Since then the dock also has Apps (W13.1) and Keyboard (B.10) buttons, a gear by the clock (W12 C.9), and the clock shows a running timer (W13.5) |
| B.9 ✅ | **Desktop view** on a monitor: one undistorted view at the window's resolution instead of both lens-warped eyes in a window (P switches). | Done: text is readable in the simulator |
| B.5 ✅ | **Settings**: quick settings from the dock's clock (mode, panel distance, environment dimming, recenter, "All settings"); the full panel (`SettingsPanel`, also ⌘, and the launcher) with the space, pointer speed and the keyboard; and the browser's own settings in a small panel beside the browser, opened from the gear in its bar (`BrowserSettings`: what sites see, home page, zoom, history), which keeps the main panel free for what comes later. Kept in UserDefaults (`Settings`). | Done (2026-11-10). The environment is chosen in Settings (W12 D.1); the VR page size is in the browser's settings (W10 10.2). Later: render quality |
| B.6 ✅ | **Browser panel**: the page window shows only the web view; tabs (active, loading, private), back/forward/reload, the address bar and "Watch in VR" are drawn by Halliday in Night Glass above it (`BrowserBar`). The address bar is typed with the Mac keyboard (Return loads, Esc cancels, ⌘V pastes, ⌘L focuses it). A click on the bar while using the page leaves the page and counts as the click. | Done; seen in snapshots; typing in the address bar was part of bulk 3 (A.7), passed by the user. Suggestions came with A.7. Later: rounded page corners, an "all tabs" view |
| B.7 → W12.A | Window picker rebuilt in Night Glass: moved to W12 A.2, with the fixes it needs. | — |
| B.10 ✅ | **Virtual keyboard** (`KeyboardPanel`): a Night Glass keyboard where the dock sits (the dock steps aside), opened from the dock, K, or by itself when a Halliday text field is used (a setting, off by default). Letters, shift (twice locks), a numbers-and-symbols layer, delete (repeats while held), arrows, tab, return, hide. Keys act on press. It types into the address bar and the launcher's search, and, while a window is in use, into that window's app as real key events (the click on a key no longer leaves the window). | Done (2026-11-10); seen in a snapshot, typing into the address bar's code path was exercised by script; typing into a Mac app was passed by the user with bulk 3. Later: both controllers, key sounds and haptics, other layouts, dictation |
| B.11 ✅ | **Video player controls** (was 6.3): a floating Night Glass bar in front of the viewer, below the picture (`VideoControls`): seek bar with times, ±10 s, play/pause, volume, projection and stereo layout, recenter, close. With the dock it steps aside after 4 s without the pointer moving while a video plays, and returns when it moves. Panels and the saber are now drawn over 360°/180° video too. Resume positions of local files are kept between runs. | Done (2026-11-09); seen in snapshots over a flat and a 360° video, clicking the controls awaits a test by hand. Since then the bar fades in and out (W12 C.4a) and has subtitle and audio track buttons (6.5). Later: thumbnails while seeking |
| B.12 ✅ | **File browser** (`FileBrowser`): a Night Glass panel listing the Mac's folders and their videos, with thumbnails: places on the left (Movies, Downloads, Desktop, Documents, Home, mounted volumes), the folder on the right, up / page buttons and wheel scrolling. A video opens in the player; the last folder is remembered. Opened from the dock's Videos button or O (⇧O keeps the Mac's file dialog). It only reads; macOS asks for consent the first time some folders are opened. | Done (2026-11-09); seen in a snapshot on a test folder; clicking through real folders was part of Files (W13.3), passed by the user with bulk 6. Later: the detected VR format and duration on each row, sorting, search, opening other files in the browser |
| B.8 → W12.C | Motion and saber polish moved to W12 C.4. The saber and the recenter ring are now drawn over immersive web pages too (2026-11-10). | — |

### W11.C — Arranging panels

Order of work for what is left in W11 (2026-11-09): C.1–C.2 (panel bar, dragging, close) → B.5 with
D.1 (settings and seated mode) → B.11 (video controls) → B.12 (file browser) → B.10 (virtual
keyboard) → C.3–C.4 (resize, remember) → B.7, B.8 (picker, polish). E needs the headset.

| # | What | Done when |
|---|---|---|
| C.1 ✅ | **Panel bar** under every panel (Mac windows, the browser): a grab handle and a close button (the browser closes; a Mac window goes back to the desktop). | Done (`PanelBar`). Later: an enlarge / theater button, the bar on the video screen |
| C.2 ✅ | **Move (drag windows around)**: hold the bar's handle and the panel follows the saber on a sphere around the head, always facing it; scrolling while holding pushes it away or pulls it closer (it keeps its real size, so it looks smaller farther away). With the mouse, the view turns when the pointer nears its limit, so a panel can go all the way around. Dragged panels leave the arc; the others close the gap. | Done; seen in snapshots through `--drag-test`; dragging by hand was passed by the user with bulk 5b. Free places left, middle and right of the arc came with W12 E.7, and two clicks on the handle or "Back to the arc" return a window to the arc. Later: controller stick for distance |
| C.3 ✅ | **Resize**: an arc appears at a window's corner when the pointer comes near it (`ResizeHandle`; all four corners of a Mac window, the bottom two of a browser, whose bar is along the top); hold it and drag to resize the real window (Accessibility for Mac windows, directly for Halliday's own), about ten steps a second; the picture follows (5.11). On release the windows are laid out again on the virtual display so none overlaps. | Done (2026-11-10): the handle appears at a pointed-at corner and a scripted resize was followed by the picture and its bars; passed by the user with bulk 3 |
| C.4 ✅ | **Remember** where each app's window was placed, between runs (kept relative to the arc, so it follows recentering). Two clicks on a panel's handle send it back to the arc and forget its place. | Done (2026-11-09): a dragged browser came back in its place after a restart |

### W11.D — Comfort

| # | What | Done when |
|---|---|---|
| D.1 ◐ | **Seated mode** (default) vs **room-scale**: seated arranges the arc of panels around where the user is, and recenter re-anchors it (and hand-placed panels, and the dock) in front; no walking in the simulator. Room-scale leaves panels in the room and allows walking (W/A/S/D). A separate "standing" mode was dropped: it would behave exactly like seated. | Done in the simulator, confirmed by hand (2026-11-09); the headset feel is still to check |
| D.2 → W12.D | Environments moved to W12.D (places to be in). | — |

| D.3 ✅ | **Hold to recenter**: holding R for 0.8 s (a controller button later, E.1) recenters the whole interface on where the user is looking, with a timer ring filling in the middle of the view, so it works even when no panel is in sight. Recentering moves the interface to the user (arc, hand-placed panels, dock, video, open overlays), in room-scale too; it does not turn the user. The dock and quick settings buttons do the same at once. | Done (2026-11-09); the ring was seen in a snapshot; passed by the user with bulk 2. The ring is drawn inside immersive web pages too since bulk 3 (2026-11-10) |
| D.4 ✅ | **The dock stays with the user** (asked 2026-11-10: after walking away in room-scale and switching to seated, the dock stayed far away): the dock and the keyboard keep a fixed offset from the head; once the user is more than 12 cm from it they glide back (lazy follow, so small head movements leave them still), and a change of mode recenters the whole interface on the user. | Done (2026-11-10), passed by the user |

### W11.E — Sense controllers (needs the headset)

| # | What | Done when |
|---|---|---|
| E.1 ◐ | Pair over Bluetooth, read HID reports (buttons, sticks, triggers, IMU), haptics; port from Monado `pssense` (BSL-1.0). The saber starts at the controller: orientation from its IMU, position from an arm model. **Built 2026-11-12, with the user's controllers:** both pair with macOS and send report 0x31 about 60 times a second (asking for more changes nothing); `core/halliday-core/src/sense.rs` parses them, reads each one's IMU calibration and keeps an orientation (gyro, with the accelerometer holding "up" and a bias learned at rest); `SenseControllers.swift` reads HID, seized, so the PS button doesn't open the Mac's Games app. The controller in use aims the pointer (predicted to when the frame is seen), its trigger clicks, its grip right-clicks, its stick scrolls; pointing at the middle of the view and pressing PS, Create or Options sets its tilt and heading (the user's right hand: 45°, four times running). The saber is lit along its length and leaves a placeholder hilt at a guessed place beside the body. **Open:** rumble and adaptive triggers; two hands in games (the trigger and grip reach a game as its right controller only); a designed look for the controller (canvas first); the hand's place from an arm model. | Pointing and clicking with a controller: done, with the user |
| E.1b | **First-time steps for the headset** (with onboarding, not built): point and press to calibrate each controller (until then the tilt is 42°, what suits a controller held as usual: the user, 2026-11-12; people hold them differently), and measure the floor (until then the eyes are taken to be 1.25 m up seated, 1.65 m in room-scale, when tracking starts, when the headset is put on and at each recenter). | A new user is walked through both |
| E.3 | **Thumbstick moves the held panel**: while a panel is held by its bar, the controller's stick pushes it away or pulls it closer (what scrolling does with the mouse). | A panel is moved back and forth with the stick |
| E.2 ◐ | **Optical 6DoF tracking with the headset's cameras.** Stages: (1) the cameras read, the LEDs lit ✅; (2) the LEDs found in the pictures ✅; (3) a controller's place from one camera pair ✅ offline (2026-11-12), not in the app yet; (4) fused with the IMU, real hands in Halliday and in games. The detail, the numbers and what is next are in "E.2 in detail" below. | The saber follows the real hand |
| E.4 ◐ | **Passthrough** (asked 2026-11-12; built the same day, not yet seen on the headset): the room through the headset's bottom cameras, behind Halliday's panels, in its own place and in place of a game's or a video's picture; the Fn button under the visor switches it (`function_button` in the status report), and T. The session keeps the bottom pair's newest picture while it is on (`Session::set_camera_keep`, `camera_image`; in memory only), the app hands it to the renderer with where the cameras looked at the exposure (`AppDelegate.updatePassthrough`, `Headset.predict(atHostNs:)`), and the scene shader takes each eye's rays into its own camera (`see_through`: the rectified pair of `stereo.rs`, turned with the head from the exposure to the frame shown, not moved; grey, as sent; soft at the picture's edge, about 82° across). The pictures of camera modes 1 and 3 are normally exposed (a saved one: median 57 to 75 of 255), so hand tracking and passthrough share them. To see on the headset: brightness and contrast, the scale of things (the cameras are 8 cm apart and 9.5 cm ahead of the eyes), the lag in a head turn. Behind a game's own picture too (2026-11-13): an application that puts a passthrough layer under its scene has its picture's alpha kept all the way (the Klepton patch: `kl_openxr_passthrough_wanted`, the eye copy's alpha, the blend flag on the layer handed on; the runtime's `see_through` on the bridge's frame, the field that was padding; `ProjectionLayer.seeThrough`), and with passthrough on the room shows where the picture is clear instead of replacing it. A game that doesn't say so is replaced by the room as before. Later: a button in quick settings (on the design canvas first), colour is not there to be had. | The room seen in the headset at a press of Fn, in Home and in a game |

#### E.2 in detail (optical tracking of the controllers)

Everything here was built and measured on 2026-11-12, with the user's headset (firmware 07000102)
and controllers. The code: `psvr2/camera.rs`, `tracking/blobs.rs`, `tracking/leds.rs`,
`tracking/stereo.rs`, `tracking/hands.rs`, the camera thread in `session.rs`, `sense.rs`
`led_report`. The captures are in `recordings/cameras/` (git-ignored).

**The plan changed.** Monado's constellation tracker (about 14 000 lines with outside math
libraries) was to be ported. But Monado's PS VR2 driver only shows the cameras' frames for
debugging: it doesn't feed them to that tracker (only the Rift does) and holds no calibration for
these cameras. Monado gives the LED layout and the LED timing; the cameras had to be measured.
What made a smaller solver enough: camera mode 1 sends the two bottom cameras as an already
rectified stereo pair, and each controller's IMU already gives its orientation, so only a place
(three numbers), a heading and a small lean are left to find, with no need to tell the LEDs apart
first.

| Stage | State | What was built and found |
|---|---|---|
| 1. Cameras read, LEDs lit | ✅ | `halliday-probe camera PREFIX [--mode N] [-n FRAMES]` switches the cameras on (control report 0x0B on the camera interface, 6) and reads frames from endpoint 0x87, after a few hundred empty transfers while they start. Mode 4: 520 448 bytes a frame (a 256-byte header starting `VI`, then 512 × 1016 pixels: two fisheye pictures, one above the other, short exposure), two transfers per exposure (kinds 4 and 5). Mode 1: the two bottom cameras side by side, 640 × 640 each, normal exposure. 60 exposures a second. Halliday sends to the controllers (`led_report`: the PS5-layout output report over Bluetooth, CRC seed 0xA2): phase 6, "all on", lights nothing; phase 1 with a pulse (period 42: 2.1 ms) every cycle does. `halliday --sense-probe N --leds 1 [--led-cycle-ms MS]` sends them. |
| 2. LEDs found in the pictures | ✅ | The frame header is read (the exposure's time in µs on the headset's clock, a counter, the kind, the pictures' size). Bright spots are found (`blobs.rs`, `halliday-probe blobs FILE.pgm`): a lit mode 1 frame gives about 20 spots per camera, an unlit one 2. Inside Halliday the session's camera thread keeps each view's spots and the exposure's time on the host's clock (`--cameras MODE [--camera-threshold N] [--leds [CYCLE_MS]]`, a log line a second): with mode 1 on, 60 frames a second from both cameras, the display still at 119.9, head tracking connected. `--camera-dump FILE` writes every exposure's spots with the head's pose at that exposure and each controller's orientation and its report's time. |
| 3. A place from one camera pair | ✅ offline | The pair fitted, the solver, the cameras' place on the headset: below. `halliday-probe hands DUMP.txt [--lag MS] [--fit] [--focal PX] [--mount] [--list]` runs all of it over a capture. Not in the app yet. |
| 4. Real hands in Halliday and in games | ◐ | **Live, first version (2026-11-12): `--hands`.** Camera mode 1 on, the LEDs pulsing (asked for again when a controller arrives), a tracker per controller run at every exposure (`halliday_hand_*`, `AppDelegate.trackHands`), its place taken to the room through the head's pose at the exposure, and the saber leaving from the hand that points while it was seen within the last second; a `[hands]` log line a second. On the headset, 111 s: the left controller found in 881 exposures and the right in 1 842 of 6 600, the display still at 119.9 frames a second with none dropped. **The user, wearing it:** the saber leaves from the real hand and follows it, path and direction right; but tracking is lost often (the hand then jumps), the hand in VR lags a little behind the real one, and now and then it is shown farther away than it is. The rest: below. |

**The stereo pair** (`PSVR2_BOTTOM`; `hands.rs` `calibrate`, `--fit`). Fitted against the whole
LED layout from 218 s worn, both controllers turned every way at arm's length (0.2 to 1.3 m, over
the whole picture): 68 000 LED sightings over 5 100 exposures, 1.07 px left over.

| | Value | How sure |
|---|---|---|
| Focal length | 365.4 px over 640 (82° across) | about 3 %: quarters of the capture give 353 to 377 px, an earlier capture at 25 cm 354.8 |
| Distance between the cameras | 79.7 mm | 1 to 2 % (79.1 to 81.4 mm) |
| Centres | 313.6 / 313.0 across (left / right picture), 320.5 down | a few pixels; they trade with the pitch |
| Pitch | 15.4° below the head's forward | the two controllers say 15.1° and 15.8°; the capture with the headset lying on a desk said 13.9° |
| Lens | a plain pinhole | what is left over is the same from the centre to the corners, with nothing pointing outward or inward |
| The left camera's place in the head's frame | 4 cm left, 1.7 cm below, 9.5 cm ahead of the point the head's pose is of (`PSVR2_BOTTOM_PLACE`) | about 1 cm |

The cameras' place (`camera_place`, `--mount`) is from 76 s of both controllers lying on the desk
while the head moved and turned over half a meter: one point of the room has to explain every fix
of a controller that doesn't move. The two controllers say −51 / −17 / −90 mm and −33 / −13 /
−93 mm, their fixes agreeing to 15 mm (root mean square; neither another focal length nor a time
offset of the head's pose brings that down, so it is the head's and the hands' own errors over
that much movement). Sideways their mean is half the baseline, as the headset's symmetry asks.

**The solver** (`HandTracker::update`). Spots at the same height in both pictures become points
in space, wrong pairs included; every (point, LED) couple proposes a place and the most agreed
one wins; then the LEDs facing the cameras each take the nearest spot, and the place, the heading
and the lean are refined until they settle. A controller found a moment ago starts from its last
place; one lost for half a second tries every heading. The lean (two small turns, held near
their running value) was added after the second capture: "up" differs by 1.5° between the capture
with the headset on a desk and the one worn, and with heading alone that was enough to lose a
controller at 25 cm.

**On the captures, with the same numbers:**

| Capture | Left controller found in | Right | LED sightings, left over (medians) | Steadiness, frame to frame |
|---|---|---|---|---|
| Headset on a desk, controllers held 21 to 36 cm in front, 27 s | 209 of 1 619 exposures | 256 | 8 and 12; 0.9 and 1.0 px | 0.3 mm |
| Worn, at arm's length, 218 s | 2 906 of 12 837 | 2 597 | 14; 1.0 px | 0.2 and 0.5 mm |
| Worn, controllers lying on the desk, the head moving, 76 s | 556 of 4 565 | 592 | 14; 0.5 and 0.6 px | 0.3 mm |

An exposure costs about 50 µs per controller on average.

**What the captures also showed.**

- The LEDs show in under half the exposures, in runs: the pulses (a 16.667 ms cycle) drift
  through the exposure. This is what keeps a controller from being found most of the time.
- Each IMU's heading is off by a constant and drifts (the right one 40° in 200 s); the solver
  follows it.
- The orientation written with an exposure is about 20 ms newer than it. Taking it at the
  exposure's time (`at_exposure`, `--lag`) changed little: the number of fixes and what is left
  over stay within 5 % for lags from 0 to 20 ms.
- Now and then both trackers lock for a few frames onto the same thing a meter away
  (reflections, it seems: about 20 fixes each of 2 700).
- A first lock, with nothing known of the heading, needs four LEDs in both pictures.
- A bug found and fixed: once the headset's 32-bit clock had wrapped (every 71 minutes) an
  exposure's time came out 4 295 s in the past (`session.rs` takes the wrap nearest to now).
- Controllers left lying go to sleep: a capture came out empty that way. The log's
  `[sense] … connected` lines say they are there.

**All four cameras (2026-11-12, after the user saw that tracking was nearly always lost with the
hands up, up-left and up-right).** Everything above used the bottom pair only. Camera mode 3
sends two pictures at every exposure, with the same time and counter: the bottom pair (kind 0,
as in mode 1) and the two top cameras side by side (kind 3, 640 × 640 each), 60 exposures a
second (the session's views 2 and 3). The top two are not a stereo pair: each looks out to its
own side and they hardly overlap, so each is used alone, which the IMU's orientation allows (a
place is three numbers; a few LEDs in one picture settle it).

| | Top left camera | Top right camera |
|---|---|---|
| Looks, from the bottom pair's forward | 58.3° to the left, 10.4° up, rolled 10.9° | 58.2° to the right, 10.9° up, rolled 11.3° |
| Sits, from the left bottom camera | 25 mm left, 67 mm up, 25 mm back | 109 mm right, 67 mm up, 16 mm back |
| Fitted on | 442 LED sightings, 1.9 px left over | 1 817 sightings, 1.8 px |

(`PSVR2_TOP` in `stereo.rs`.) Fitted from 97 s of the controllers moved slowly between the
pair's sight and theirs: where the bottom pair placed a controller's LEDs
(`halliday-probe hands --leds FILE`) against the spots a top camera saw of them. The two were
fitted apart and came out mirror images within 4 mm and 0.5°. The lens is taken to be the bottom
cameras' (left free, the focal length comes out at 361 and 351 px): only the strip of each
picture that overlaps the pair's sight was covered, which can't settle a lens by itself, so the
numbers are least sure far from that strip.

The solver takes any number of cameras now (`HandTracker::update_with`, `Camera`): each LED
facing a camera takes the nearest spot in that camera's picture, and the place is refined over
all of them. A controller found by the pair is followed into a top camera's sight and out of the
pair's; lost there, it is looked for around its last place for a second. Since the same evening a controller is also found by
one camera alone (`vote_alone`: with the orientation known, two spots taken for two LEDs settle
a place, every such couple is tried and the place that puts the most other LEDs on spots wins;
six sightings and a close fit are asked for, one picture not telling far from near as two do):
3 438 → 3 953 and 2 806 → 3 071 fixes on the four-camera capture, with fewer jumps than before. On the recordings, replayed: 2 233 →
2 784 and 2 950 → 3 469 fixes with the top cameras on the capture they were fitted from; on the
next (live, the user raising the hands), 3 007 → 3 296 for the left controller (the right one
was connected for a fifth of it). Two things came with it: which LEDs face a camera is judged
per camera and up to edge-on (it was 6° short of it: the first capture goes from about 250 fixes
a controller to 298 and 436), and the session's camera thread is now two (one reads, one finds
the spots: with one, four top pictures in ten were lost). **The user, wearing it:** "infinitely
better"; what is left are losses here and there, during which the hand stays frozen where it
was until it is found again and the track goes on.

**A first try at the top cameras' whole picture (the same evening; 20 s, cut short by the left
controller's battery).** A controller lying on the desk in front of the user only ever shows
along the bottom edge of the top cameras' pictures, whatever the head does: they look up and
out. The capture has to be taken again with the controller at eye height, 50 to 70 cm away,
and the head turned far to each side and up and down
(a one-off script did the fit: the LEDs' places in the room from the bottom pair's fixes
and the head's pose, then every exposure's spots in views 2 and 3 against them). What it did
give: the bottom cameras' place again, from fixes that agree to 4 mm where the first capture's
agreed to 15: −38 mm right, −1 mm up, −90 mm back of the head's point. Sideways and ahead as
built in; the height 16 mm above `PSVR2_BOTTOM_PLACE`'s, which is left as it is until a third
capture says which.

**Four cameras unless passthrough is on (2026-12-08).** The headset has no camera mode with
everything: mode 0x10 sends the bottom pair's whole pictures (passthrough's, and the most
precise), mode 4 all four cameras at half size with only the LEDs showing. No other mode gives
four cameras at full size: Monado's list ends at 0x10, and 0x11 to 0x21, 0x30, 0x40, 0x80 and
0x100 send nothing. Measured worn, a minute of arms overhead, out wide and behind the
shoulders in each mode: hands found in 75 and 78 % of exposures with four cameras against 62
and 54 % with two, and 4 losses longer than a second against 23. In a fast song played in
front of the body the two are level on found rate (96.2 and 98.5 % against 97.1 and 97.9) and
four cameras a little coarser (a pose 1.0 / 2.7–3.1 / 5.7–6.0 cm from where the cameras then
saw the hand, against 0.6–0.7 / 2.0–2.3 / 4.2–5.0); refitting the bottom lenses in mode 4
changed nothing (0.48 px left over before and after), so that is the pictures' size. Halliday
now asks for mode 4 while passthrough is off and mode 0x10 while it is on
(`CameraModePolicy`); worn the same day, the switch is instant as the wearer sees it. Live,
mode 4 had been solving nine exposures in ten without their top pictures, which arrive a few
milliseconds after the bottom ones (67 and 69 % found live where the replay of the same
capture found 75 and 78): the solve now waits for them, up to 12 ms. Worn the same day in wide motion: 91 and 96 % found live, 92 and 96 in the replay, poses about 8 ms older. Finer centres for the LEDs'
spots in mode 4 (they came out near whole pixels; `HALLIDAY_CAMERA_PICTURES=FOLDER` saves pictures to work from). Done 2026-12-08 from saved pictures (`halliday-probe spot-middles FOLDER`): in mode 4 an LED is a few saturated pixels, so its middle sat on whole and half pixels; its dim fringe, one pixel around, is now taken into the middle (`BlobOptions::halo`, mode 4 only). The two bottom cameras then disagree on a spot's row by 0.43 px (half of pairs; in mode 0x10's pixels) where they did by 0.96 for spots of 1 to 3 pixels, 0.43 against 0.82 for 4 to 8, 0.45 against 0.59 for larger; a fringe of two pixels, or a higher floor, was no better. Worn the same day: the live spots equal the same exposures' saved pictures run through the probe; with the controllers held near (spots of 14 pixels, their middles moved 0.13 px) the solver's fit is the same either way, 0.65 px on the same exposures: what is gained is on the small spots of a hand at arm's length, measured in play the same day (a capture with its pictures, the same exposures' spots found both ways): the solver's fit 0.38 px where it was 0.46 (median; better on 65 % of exposures), 0.32 against 0.40 for a hand beyond 70 cm, the same within 50 cm; the hand's place moves by a millimeter or so.

A hand the cameras don't see (2026-12-08, `LostHand.swift`, `tools/test-lost-hand.sh`): past the fused place's 0.6 s it is no longer put at a fixed spot in front of the body (a hand behind the back was drawn in front of the chest) but carried from where the cameras last saw it, about a point 30 cm behind the controller (the elbow) by how far the controller has turned since, and along with the head; blended in from 0.25 s after the newest fix, kept within 0.95 m of the eyes, forgotten at a recenter, and a hand found again glides to its place. For a game's hands and the beam's start (`AppDelegate.handPlaceOrGuess`); the fixed spot only until the cameras have seen the hand once. On captures of play, fixes hidden for 0.6 to 4 s from hands in view: 18 to 20 cm off (median; 40 at the 90th percentile) against 30 to 38 held still and 46 for the fixed spot; at the first fix after real losses 8 to 22 against 23 to 32. Worn 2026-12-08: the hidden hand looked believable; coming back into view it lagged a moment and made a small jump at the edge of the cameras' view, then moved smoothly. Two sessions' captures (23 returns, in fast play): the guess was 15 to 27 cm (median) from the first fix after the loss, as the benchmark says, and the frames after it moved 8 to 13 cm each; the glide back is now 80 ms, not 50. Tried on those captures and not kept: carrying the hand on along the speed it left with (22 to 38 cm where the guess gives 16; a hand that leaves fast soon turns back), other levers (25 to 36 cm: the same).

**An adapter of their own (2026-12-08, docs/sense-adapter.md).** The largest single gain so
far: an optional USB Bluetooth adapter driven by Halliday's own Bluetooth host gives about 400
reports a second from each controller where the Mac's Bluetooth gives 67, and the pose given to
a game was 0.6–0.7 / 2.0–2.3 / 4.2–5.0 cm from where the cameras then saw the hand (median, 9
in 10, 99 in 100) where it was 1.9–2.2 / 6.4–7.8 / 12–14 on the same song. Worn twice. The
companion's Controllers section shows the controllers and the adapter (recognized or not, what to buy, optional), and pairs and forgets controllers (both controllers paired through it on the hardware 2026-12-08; the adapter pulled out and plugged in again with Halliday open: let go and taken again, the controllers back by themselves).
Each hand's LED offset found automatically was looked at and left (2026-12-08): the one sweep made put the left hand's window around 0.3 ms and the right's around 1.2, so the fixed 0.8 could have left one hand at its window's edge, its lights dim. In two captures of play on the adapter each hand's lights, their size in the pictures times the distance squared, are as steady over the session as through the Mac's Bluetooth (2 s windows: none under 70 % of the hand's median in 196, against 5 in 317), and the left's are 14 % smaller than the right's where they are 8 % smaller through the Mac: nothing to gain that the captures show, and finding a window's edges means dimming the lights on purpose. To look at again if a session shows one hand's lights fading. The 24 ms holes (2026-12-08, docs/sense-adapter.md "Open"): in the captures a hand's holes come 345 ms apart and the other hand sends at twice its rate inside each, so the adapter is leaving one link unpolled for its default poll interval, 25 ms; Halliday now asks for each link to be polled at least every 2.5 ms (HCI QoS Setup). Not tried on the hardware yet: `halliday-probe adapter` prints the holes, `HALLIDAY_ADAPTER_QOS=0` for without. Without the adapter everything is as before.

**In play (2026-12-07 and 08).** Since 2026-12-07 the controllers' tracking is the first
priority: it is what stands between a person and a fast game. The benchmark is a capture of real
play (`--camera-dump`, which holds every exposure's spots, every controller report and every fix
and pose given), replayed by `halliday-probe hands-pair FILE` through the tracker the app uses:
how often each hand is found, how long each loss lasts, how far a fix jumps. `--lost` lists every
exposure a hand got no fix in, with the spots each camera holds that the other hand's fix did
not use and why the tracker gave none (`Why`); `--gravity` checks both orientations against the
accelerometer where a controller pauses; `--feed PART` sets the lean feedback; `--sightings FILE`
writes every fix's LEDs for fitting the lenses. The found rate moves by a few points on tiny
changes: a gain counts when several captures show it. What was built, all measured on four
captures of a fast rhythm game (two to ten minutes each):

- *The lenses fitted again* from play (`PSVR2_BOTTOM_FISHEYE`; the passthrough's copy in
  `HeadsetAdapter.swift` is checked against it by `tools/test-passthrough-lens.sh`), and the two
  top cameras' own lenses (`PSVR2_TOP_FISHEYE`).
- *Camera mode 4* (`--four-cameras`): the headset's own mode for tracking controllers, all four
  cameras' whole fisheye pictures at half size (`MODE4_SCALE`), exposed so briefly that only the
  LEDs show. Not the default yet: it carries no picture for passthrough.
- *While a hand was lost its lights were still in the pictures* in about three of four lost
  exposures: the solver put fits aside or proposed none. A fit of 12 or more LEDs may now leave
  4 px over (2 for fewer: wider there took wrong fits), a search without a known place 2.4 px
  with as many, and two spots are one point when their rows are within 3 px (1.5 before; 5 pairs
  lamps and reflections). A fast hand smears its lights.
- *The lean feedback* (`LEAN_FEEDBACK` in `tracking/hand_pair.rs`): a controller's own
  orientation leans away from the truth while it is swung, 5 to 10 degrees at the median and
  over 30 at worst; the solver holds the lean it is given and may not go past `MAX_TILT`. Three
  tenths of the lean each fix finds now go into the orientation the next exposures are fitted
  from, so the lean left to find stays about a degree. A fix still reports the whole correction.
- *Two unconfirmed fits wanting the same LEDs*: the one standing on many LEDs in both pictures
  goes on to be confirmed. Put aside with the weak one, a hand that came back turned stayed lost
  while the other tracker took a few of its LEDs for an unlit controller.
- *Between reports* (`sense.rs`, with "Controller motion compensation" in Settings, on by
  default, for a link that sends reports often enough not to need it): the turn between two
  reports follows the curve through three, and the cameras' correction is taken at once when it
  is large (`CameraOrientationCorrection`). macOS keeps two controllers at 15 ms a report
  (7.5 ms only for one controller alone with Game Mode on); thinned to 15 ms, a recording of 800
  reports a second drifted 0.62 degrees per half second on straight lines and 0.17 on the curve.

Found, left and right hand, replayed: 81.8 and 89.3 % before, 87.8 and 93.5 % after, on the
longest capture; in the app, worn, 79.6 and 83.2 % in the session before and 89.8 and 88.6 % in
the one after (the first in which a fast song was playable, by the person playing). Steps over
8 m/s between neighbouring fixes: none to 7 in some 33 000, before and after.

- *Where a hand is told to be* (2026-12-08; `halliday-probe hands-place FILE [--no-lean]
  [--tune KEY=VALUE,...]` runs a capture's place filter again and measures each pose given to
  the game against where the cameras then saw the hand). In play the newest fix is 45 ms old
  when a pose is made (29 ms of it from the exposure to its spots) and the pose is for 49 ms
  later: a place is carried some 95 ms past its fix by the accelerometer. That was 2.3 to
  4.0 cm out at the median and 10 to 12 for one pose in ten, over four sessions, with a fix
  under a quarter of a second old (94 % of poses). Two causes, both fixed: the accelerometer
  was turned into the room by the controller's own orientation and the cameras' heading, not
  their lean, which is 10 degrees and more mid-swing (`sense.rs` `room_acceleration`,
  `set_room_lean`, `halliday_sense_room_lean`; the app gives it the eased lean at each fix);
  and the filter trusted a swinging hand's accelerometer as much as a still one's
  (`PlaceTuning::accel_noise_moving`, 0.2 a m/s²). Replayed: 1.4 to 2.2 cm at the median, 5.3
  to 6.6 for one in ten, on all four; through a loss of 250 to 400 ms, 11 to 28 cm where it
  was 20 to 48; a hand held still trembles no more (a pose 0.8 to 1.5 mm off the line of its
  neighbours, as before). Worn the same day, a fifth session: the poses the app gave were 1.6
  and 2.0 cm out at the median, 5.5 and 6.6 for one in ten, as its replay says to the
  millimeter. A lost hand was already carried by the accelerometer
  for a quarter of a second and then brought to rest (`PlaceFilter`), not parked.

- *Every exposure solved* (2026-12-08). The app found a hand 3 to 5 points less often than
  the replay of the same session (90.8 and 91.7 % against 96.3 and 96.2 in the fifth). In
  one exposure in nine a controller's report bracketing it had not arrived yet; it waited
  (`HandExposureStaging`), and when the report came the exposure after it was ready in the
  same turn, was taken, and the one that had waited was dropped, as the solver's worker
  dropped all but the newest: 679 exposures of 14 000 without a fix for either hand, 450 of
  them single. Now the oldest ready exposure goes first and every one is solved, the worker
  holding the newest two in order (`HandTrackingWorker`). Worn the same day, a sixth
  session: the app found the hands in 93.4 and 92.2 % of exposures, its replay in 92.8 and
  93.6; one exposure dropped in 16 000.

- *Hands lost with their lights in view, looked into and not solved* (2026-12-08, six
  sessions). Of the exposures without a fix, a third hold four or more unused spots in both
  bottom cameras, and two thirds of those give five or more stereo points: the solver
  proposes nothing because the orientation it is given is out. The cameras' lean drifts
  smoothly, a degree an exposure, to 20 and 35 degrees over a second mid-swing and back,
  with close fits of 15 to 25 LEDs all the way: it is the controller's own orientation that
  is out, not the fits. Ruled out as its cause: a time offset between reports and exposures
  (about 5 ms fits best and explains 3 degrees), where the hand is in view (nothing), and a
  gyroscope scale or axis error (over 0.2 to 0.5 s the turn the cameras see and the turn
  the reports tell differ by 4 to 8 degrees, and no one matrix between them holds from one
  session or span to the next). What is left is what the reports miss between two of them,
  15 ms apart. Its mean is not zero: 4 to 9 degrees about the room's x in every session,
  a constant not yet placed (the cameras' pitch, or the LEDs' frame against the IMU's).
  Two remedies tried and not kept: fits with the lean pushed 12 degrees each way took wrong
  fits (one hand from 93.5 % found to 72); the pose from the stereo points alone, three
  points matched to three LEDs by their distances and voted on by the rest, proposed in 35
  of 1 460 exposures (each a fit of 18 to 33 LEDs under 1.5 px) and moved the found rate by
  less than its noise, with any tolerance: the points of a lost hand are too few or too
  smeared to pair. More reports a second is the remedy that addresses the cause.

Open: the losses left were taken for a hand one camera sees, or with three to five lights. Tallied on
three four-camera captures (2026-12-08, `hands-pair --lost`, the spots the other hand did not use): in
the losses inside play (150 ms to 1 s, about 25 exposures each) the lost hand shows one to three spots
a camera for most of the loss, fewer than a fit can stand on. Taking a fit from four lights while a
hand is followed (near where it was a moment ago, 1 px left over, within 3 cm of where it was
expected) found 0.1 to 0.3 points more on four captures; from three lights a wrong lock took one hand
from 92 to 83 % found in one of them. Neither kept: what is left is hands really hidden, which the
guess below is for. Also measured the same day: the place filter's numbers sit on a plateau with the
adapter's 400 reports a second (`hands-place --tune`, noise and bias figures halved and doubled: the
same to a millimeter), and a pose is 95 ms past its newest fix because the fix is 45 ms old when it
arrives and the game asks 50 ms ahead, neither of which the adapter changes. Past 0.6 s unseen a hand is carried about the elbow by the controller's own turning (below); the
lean in play is the gyroscope's drift, taken up by the cameras (2026-12-08; it was thought the left
hand's, and four-camera mode's): the same with and without the top cameras (`hands-pair
--bottom-only`), on either link and in either camera mode; near nothing while a session is slow
(2 to 3 degrees) and in a song a steady build over tens of seconds, up to 20 to 30 degrees at half
a degree a second at worst, mostly about one axis, in either hand, gone again within seconds of
the hands resting (the accelerometer holds "up" only at rest: `GRAVITY_WINDOW`, `CALM_RATE`). Within
ten seconds it moves by under 2 degrees, so each fix's lean is a good guide to the next: what the
solver's feedback and the app's correction already use. Why the gyroscope drifts one way while
swinging is not known (it never reaches its limit, shifting the reports by -10 to +15 ms changes
nothing, 400 reports a second drift as 67 do: a scale that differs between the two directions of a
swing would do it); nothing was changed for it: the cameras take it up while they see the
hand, an unseen hand drifts 2 degrees in four seconds, and a hand is found as often while its lean is
over 20 degrees as under 10 (94.6 against 93.5 % of exposures, ten-second stretches of seven captures); the camera numbers are one headset's (another's recording still needs its measured
alignment: per-headset calibration from the LEDs is the fix).

**Next, in this order** (deferred on 2026-11-12 by the user, behind W15: the tracking works as it is).

1. ✅ **Live in the app** (2026-11-12; stage 4 in the table above). Still on the app's main
   thread, once a frame. On by default since the same night (the user: plain `make open` is to
   open Halliday the proper way on the headset); `--no-hands` turns it off.
2. ✅ **The pulses in step with the exposure** (2026-11-12, `AppDelegate.syncLEDs`, on with
   `--hands`; `--led-free` leaves them drifting as before). Each controller's clock is followed
   against the host's (its reports' `device_ticks` and when they arrive, the fastest of the last
   240 taken for the offset), the cameras' period is measured from the exposures' own times, and
   ten times a second each controller is told where its pulses fall: at the newest exposure's
   time plus an offset, then every period (Monado's way: an exposure already past; with a moment
   50 ms ahead the LEDs never lit). The offset was found by a sweep (`--led-sweep`: a millisecond
   more every two seconds, both controllers held still): the LEDs show in every exposure from
   −2 to +6.5 ms after the exposure's time and in none from 8 to 14 ms (pulses of 2.1 ms, so the
   cameras expose for about 6.5 ms); the middle, 2.3 ms, is built in (`--led-offset MS`). At
   offsets inside the window both controllers were found in 120 of 120 exposures. **The user,
   wearing it (278 s):** tracking substantially better; still lost at times, depending on the
   motion. In the seconds a controller was seen at all it was found in 82 % of the exposures
   (5 325 and 5 424 fixes), against under half before. What it was: the frame's time
   is on the headset's clock and the pulse's on the controller's, both mapped to the host's; then
   a search on the spots' brightness (Monado's sync phases, `led_phase`, are the method).
3. **Fusion with the IMU** (stage 4, second half; first of what is left, since the losses that
   remain show as a hand frozen in place). **The place fused with the accelerometer
   (2026-11-16; the user: "it still loses a bit when moving and sometimes it lags behind").**
   What was looked up first: LED-tracked controllers are all done the same way (Monado's Rift S
   and PS VR trackers, the Windows Mixed Reality papers): a Kalman filter driven by the IMU
   between the cameras' fixes, corrected by each fix, which is of a moment already past, and
   asked for the moment a frame is seen; through a loss the IMU alone carries the place for a
   fraction of a second. Built as `tracking/place.rs` (`PlaceFilter`), fed by every controller
   report in `sense.rs`, asked by `AppDelegate.handPlace` for the frame's own moment; the lag
   came from two things it removes, a fix being 30 to 40 ms old when drawn and a 25 ms ease on
   top. In a simulation (a hand swinging 25 cm at 1.2 Hz, the accelerometer at 250 Hz with noise
   and a bias, fixes at 60 Hz arriving 35 ms late): 3.2 mm mean where the old way gave 44, and
   through a 200 ms loss 16 mm at worst where it gave 314. **Worn 2026-12-07**: in view the hands are
   reliable, with a miss now and then, and feel slower than they should; a hand taken behind
   the body leaps as it comes back, which the simulation did not show (the real controllers'
   report timing over Bluetooth and the orientation's error are what it doesn't know). Next: a
   capture of a hand going out of view and back. `--no-hand-fusion` to compare. Left of this item: the solver given
   the filter's place to look around (a controller lost in fast movement is searched from
   where it was last seen, not from where it must be now), the orientation corrected by the
   cameras inside the same filter, a hand's velocity to games. **A first step (2026-11-12, `handPlace`,
   `trackHands`):** through a loss the hand is carried on along its last velocity, which dies
   away in 120 ms, and it is kept for three seconds; what is drawn eases to where the hand is
   (25 ms), so one found again glides back; and the heading the cameras see for a controller
   (eased) is the pointer's, with what the user sets by pointing and pressing PS kept as an
   offset from it, so the aim no longer drifts with the gyro. The user: improved; still lost a
   bit at the edges of the view (up, down, left and right) and in fast movement. The rest: the place carried between exposures and
   predicted to when a frame is seen (the lag the user saw: a place is 30 to 40 ms old when
   drawn), the heading and the lean fed back into the controller's orientation (so the pointer
   stops drifting), and a fix that jumps refused (the hand shown too far away now and then:
   reflections, or a lock on too few LEDs). Then on by default, and off the main thread.
   **Begun (2026-11-12, not yet seen by the user):** a controller that moves is looked for where
   it was going (`HandTracker` keeps its step per exposure); a fix more than 0.95 m from the
   cameras is refused (farther than an arm: the reflections were at 1.1 m); the place drawn is
   carried from the exposure to now along its velocity, 60 ms at most (`handPlace`). **"Lost depending on the motion", looked into (the same day, a capture of 100 s of fast
   movement, pulses in step; `recordings/cameras/fast-motion-spots.txt`).** Of 3 708 exposures
   with a controller moving, the left was found in 47 % and the right in 55 %. It is not the
   turning (a controller turning over 3 rad/s was found more often than one nearly still) and
   not the orientation's timing (lags from 0 to 24 ms: the same within 5 %). In six lost
   exposures of ten the LEDs were in sight (six spots or more that the other controller doesn't
   explain) and the solver didn't fit them: the IMU's "up" is off by far more than the 4° of
   lean the solver allowed while a hand moves fast, and a lost controller waited half a second
   before every heading was tried. Changed: the lean up to 20° and held less, every heading
   tried from the fourth lost exposure on, every other exposure; and a first fix needs four
   LEDs in both pictures (with the heading never settled, five sightings fitted a controller 36°
   off). On that capture: 1 960 → 2 251 fixes left, 2 345 → 2 974 right, jumps of over 5 cm
   between two exposures 11 and 19 → about 6 each; at arm's length 2 913 → 3 347 and
   2 649 → 2 919. The tracker now costs 0.2 ms an exposure per controller on average (a search
   over every heading is a millisecond or two). **Still lost with the LEDs in sight** in about
   four exposures of ten of fast movement: what remains is the orientation itself (take it
   whole from the LEDs when six or more are seen, and feed the correction back to the
   controller's own, so it doesn't run off again), then one hand hiding the other. (Hands above and beside
   the bottom cameras' sight: the top cameras, in use since the same day, above.) For the top
   cameras: their lens and place fitted over their whole picture (a capture with the head
   moving past a controller lying still): the user still loses the hands a bit at the edges of
   the view.
   **Wrong locks and the pointer's pitch (2026-11-13, the user: tracking is faulty at times, and
   the pointing seems to come from the gyroscope alone).** All 17 LEDs (14 on the ring, 3 on the
   far side of the handle) were in use for the place; but two things were wrong. (a) After a short
   loss, the search over every heading accepted a fit of 4 LEDs a picture at a heading 90 to 160°
   off (the ring fits itself turned, at 0.5 px), and the tracker then followed that heading for
   seconds; the app eased the pointer towards it. Counted over the captures (fixes more than 30°
   from the heading of the 3 s around them): 5 to 16 % of all fixes worn (fast motion, left
   hand: 362 of 2 261), none with the controllers lying still. A heading correction is the IMU's
   drift, 12° a minute at most: now, once settled, a fix that moves it more than 25° needs 12
   sightings, and the search tries only ±30° around the heading in use until the controller has
   been lost for 3 s (`HEADING_JUMP`, `JUMP_SIGHTINGS`, `SCAN_NEAR_STEPS`, `RESCAN_AFTER`). On
   the same captures: 210 → 64, 104 → 5, 362 → 45, 67 → 19, 152 → 13, 97 → 19, 210 → 41,
   196 → 42 (a stretch of several seconds of a wrong heading is no longer counted by the 3 s
   measure, and these are gone too: what was refused is a loss now, the hand carried through it).
   (b) The solver finds the controller's lean as well as its heading (three turns, held near
   their running values), but only the heading reached the app: the pointer's pitch and roll were
   the IMU's, whose "up" a hand in motion puts off by up to 20°. The lean now goes through
   `HallidayHandFix.tilt` and turns the pointer while the controller is seen, fading out over
   0.3 s once it is not (`AppDelegate.seenLean`; the composition is `Fix::correction`). To try
   with the user: whether the pointer holds its aim through fast motion, and the losses.
   **The cameras' whole field (2026-11-13, the user: passthrough is much narrower than the
   PS5's own, and controllers are lost a little way into each side of the view).** Both use camera
   modes 1 and 3, which the headset sends as rectified crops of about 82° (Monado names mode 1
   `BOTTOM_SBS_CROPPED`). Frames of the other modes, looked at the same night (`psvr2/camera.rs`
   has the layouts): mode 0x10 sends the bottom cameras' raw fisheye pictures (BC4, about
   1000 × 1000 each, looking apart, one to each side), which is what the PS5's see-through most
   likely shows; mode 4 sends all four cameras' whole fisheye pictures at a very short exposure
   in which only LEDs and lamps show, which is what controller tracking is made for. Using
   them needs each fisheye's lens model and direction, which Halliday doesn't have. The plan:
   (1) the bottom cameras' fisheye model from pairs of pictures of the same still scene in
   modes 1 and 0x10 (the same sensor, so a turn and a lens: no parallax to fit), Kannala-Brandt
   as OpenCV's fisheye; (2) passthrough on mode 0x10 (BC4 is a texture format Apple's GPUs read
   directly), drawn through that model; (3) the four cameras in mode 4 for the controllers,
   fitted from LED fixes (`calibrate`'s way), with `Camera` given a fisheye model; then which
   mode runs when, since one mode runs at a time (12 and 15 interleave cropped and fisheye
   pictures of all four). A read of every GET report to find a stored calibration was tried
   and stopped at once: 0x80 was never answered and the headset dropped off USB until it was
   unplugged (`protocol.rs` says so).
   **Built the same night (`--wide-cameras`, not yet tried with controllers).** (1) The lenses:
   `halliday-probe fisheye-pairs` took three rounds of modes 1 and 0x10 of the room with the
   headset still on the desk (the rounds differ by 1 to 1.6 levels: it didn't move); SIFT
   matches of each rectified view against its raw picture (954 and 1 093, out to 64° off the
   axis) fitted each fisheye's turn from the rectified frame and a two-term Kannala-Brandt lens:
   0.95 and 0.89 px left over, and a fit on half the matches puts the other half at 0.95 and
   0.90 (`PSVR2_BOTTOM_FISHEYE`). The two came out mirror images without being asked: 16.4° and
   16.2° out to their sides, 15.5° below the rectified forward, rolled 4.2° and 4.5°; each sees
   about 70° around its axis. (2) Passthrough on mode 0x10: the BC4 picture straight to the GPU,
   each eye through its own side's fisheye and the other's beyond it, through the headset's own
   tone curve (fitted from the same pictures, 295 · (1 − e^(−raw/103.5)), a few levels off from
   dark to bright). On the headset's display the room now fills each lens edge to edge where
   mode 3 left black bands above and to the sides, things in the same places at the same size.
   (3) The controllers on mode 0x10: the tracker fits the fisheyes' spots in their own pixels
   (`Camera::project_ray`, the slopes taken numerically) and pairs them on the rectified rows;
   a controller 55° out to the side, past the rectified pictures' 41°, is found to 3 mm in a
   test; the cropped path gives the same fixes as before, to the last one, on a real capture.
   Mode 0x10 has no top cameras. **The user, trying both on the headset: "definitely the way to
   go"**: the default since, `--narrow-cameras` for mode 3's four cropped cameras. Next, if hands
   held high are missed (the fisheyes reach about 40° above eye level): mode 12 or 15, all four
   cameras' fisheye pictures interleaved, with the top two fitted the same way.
4. **Two real hands in games**: the tracked poses published to the bridge in place of the
   emulated wands' (W14).
5. **The numbers pinned better**: the focal length within 1 % (a fit that takes the orientation
   from the LEDs too, not from the IMU), the top cameras (mode 4) for hands above the bottom
   pair's sight, and a check on a second headset if one is ever at hand.


## W12. Production quality 🟡 (its parts of bulks 1, 2, 4, 5, 5b and 6b passed; open: A.6, B.5, C.7, parts of C.4b/d/e and C.5, E.2 and E.6 partly, D.2, D.4, D.5, E.8)

Asked for on 2026-11-09, after a day of use in the simulator: everything works, but "it is just OK,
nothing that resembles production UI from a VR company". W11 added the features; W12 raises them to
that bar. Four parts. A and B are about trust (things work the first time, every time), C and D about
beauty. A and B come first: polish on top of unreliable interaction doesn't read as quality.

### W12.A — Mac windows that always work

What was reported: in the window picker some windows can't really be selected, and things sometimes
look buggy. What the code and logs already show:

- **Full-screen windows can't be moved** to the virtual display (log: "can't bring Code: it can't be
  moved (full screen?)"). The picker offers them as if they could.
- **Minimized windows and windows in another Space** are listed but unavailable (5.12).
- **Only the first 12 windows are shown** (a 4 × 3 grid, no scrolling), so some windows never appear.
- **The picker can end up behind a window**: it opens 1.1 m away, and with panel distance below that
  (or a panel dragged closer) a window covers it while clicks still go to the hidden picker.
- **The picker does not follow changes**: windows opened, closed or retitled while it is open; apps
  that open a second window after one is in VR (5.13).
- **At most 8 windows**, and a refusal is only a log line: nothing is said in VR.
- It still has the pre-Night-Glass look and is redrawn through the old, slow path.

| # | What | Done when |
|---|---|---|
| A.1 ✅ | **Reproduce and list.** Done from the code, the logs and a helper app with test windows (2026-11-09); found: full-screen windows refused to move; minimized windows listed as unavailable; Accessibility only lists windows of the Space in view (plus minimized ones), so windows in other Spaces can be seen but not moved; a window restored from the Dock returns to the Space it was minimized in; only 12 windows shown; the picker could sit behind a window while still taking its clicks; closed or minimized windows stayed in VR as a frozen picture; failures only reached the log. Still to do with the user's own desktop: two monitors, apps that refuse to move, anything else that looks wrong. | The list above, and whatever the bulk test adds. Passed by the user with bulk 1 (2026-11-09); the robustness cases left are A.6 |
| A.2 ✅ | **Picker rebuilt on `VRPanel`** in Night Glass (`WindowPicker`): every window listed in a scrolling grid (wheel or page buttons), live list (refreshed every 2 s), thumbnails, always in front of the panels (`overlayDistance`), and each window's state: in VR, ready, "Minimized · click to bring in", "Full screen · click to bring in", "In another Space · switch to it on the Mac" (now "In another Space · click to bring in", see A.3). Since 2026-11-10 it also has the layout bar (E.7). | Done; seen in snapshots with real windows in three of those states |
| A.3 ✅ | **Bring in the hard cases**: a click on a minimized window takes it out of the Dock, on a full-screen one out of full screen, then brings it in (`WindowManager.bring(_: Candidate)`). Windows in another Space can't be moved (no public API; Accessibility doesn't even list them): the picker says so. Later the same day (W11 A.3) such a window is reached by activating its app: macOS switches to its Space, the window is moved into VR, and a notice says so if it couldn't be reached. | Done: a minimized test window was un-minimized and brought in; passed by the user |
| A.4 ✅ | **Follow the apps**: a new ordinary window of an app that is in VR joins the others as a VR window of its own (`adoptIfStandard`; sheets and dialogs stay popups of their parent); a VR window that is closed or minimized leaves VR with a notice (`dropMissing`; hidden apps and Space changes are left alone). | Done: seen with a test app that closed one window and opened another while in VR |
| A.5 ✅ | **Say what happened in VR**: `NoticePanel`, a Night Glass pill shown for 4.5 s (`AppDelegate.notify`), used for every refusal in the window flow (8-window limit, Accessibility, another Space, can't be moved, missing permission) and for windows that join or leave by themselves. | Done; seen in a snapshot |
| A.6 | **Robustness pass**: apps that quit while in VR are covered by A.4; still open: windows that resize themselves (5.11), the virtual display being reconfigured, sleep/wake, a soak test. | A soak test (an hour of ordinary use) ends with every window back in its place |
| A.7 ✅ | **Buttons that replace the Mac title bar's** (asked 2026-11-09): a Mac window's own traffic lights are small in VR, and the green one makes the window full screen, where Halliday can't follow. The bar under each window now has ✕ **close the window for real** (as the red button would; a save sheet shows in VR) and ↩ **send back to the Mac** (out of VR, still open), with tooltips; a click on the window's own green button is stopped with a notice (its place is read through Accessibility, `MacWindow.blocked`). The red and yellow buttons still work: a closed or minimized window leaves VR. | Built 2026-11-09; passed by the user with bulk 2 |
| A.8 ✅ | **Halliday fills the screen without a Space of its own** (reported 2026-11-09: with Halliday in macOS full screen, launched apps didn't come in). A full-screen app lives in its own Space, and windows of other apps can't be moved from another Space. The preview no longer uses macOS full screen: the green button and ⌃⌘F make it cover the screen in the current Space (`toggleFillScreen`). | Built 2026-11-09; passed by the user with bulk 2 |

### W12.B — Interaction that never misses

What was reported: sometimes a click on a button "doesn't compute" and has to be repeated. Causes
that are plausible from the code, to confirm by logging before fixing anything:

- **The first click after the mouse was free only captures it** (by design since W5): it looks like a
  missed click. Needs a visible "click to enter" state, or the click should count.
- **A button fires on release, and only if the pointer is still on it**: a small slip between press
  and release cancels the click with no feedback. Needs a tolerance (a few dmm of slop) and to fire
  when the release lands on the padding around the button.
- **A release that never arrives**: when a click changes which window is active (address bar, leaving
  a Mac window), macOS can deliver the mouse-up elsewhere; the button stays "pressed" and the next
  click is swallowed.
- **Hit areas smaller than they look** (tab close 28 dmm, page buttons 40 dmm against a 40 dmm
  minimum with 8 between): audit every control.
- **Panels that hide while being aimed at** (video controls and dock after 4 s).

| # | What | Done when |
|---|---|---|
| B.1 ✅ | **Instrument**: `--ui-log` logs what became of every press (fired, cancelled and why, no release, no control under it) with the distance moved; `--show-hit-areas` outlines every control. | Done |
| B.2 ✅ | **Fix the causes**: a click fires if the release is on the control, near it, or within 24 dmm of where it was pressed; a held control keeps the pointer (neighbours don't light up); a mouse-up that never arrives is noticed within a frame and released by Halliday; in the desktop view the click that captures the mouse also aims the pointer at the clicked spot and counts as the click; only the frontmost panel under the pointer hovers, and a window behind a panel no longer takes its clicks (`InputState` blockers). | Done; scripted clicks (`--click`) open the browser and the picker from a free mouse in one click each. The count of 200 real clicks is for the bulk test |
| B.3 ✅ | **Hit-area audit**: controls are "magnetic" (8 dmm around each one counts); the tab close button is 40 dmm to hit while 28 to look at; every other control was checked with `--show-hit-areas` and is at least 40 dmm. Growing under the saber is left to the motion work (C.4). | Done |
| B.4 ✅ | **Feedback for every press**: pressed state within one frame (a press never fades in), a soft click on press and on release, a tick when the pointer lands on a control, the same hover / pressed / disabled look on every control (`Controls.swift`). | Done (2026-11-10). Left: haptic tick on controllers (W11.E); a visible reason when a control is disabled |
| B.5 | **Pointer feel** (bulk 2, with the pointer speed setting): smoothing and acceleration of the mouse pointer, cursor that doesn't jump when the view turns; later the same for controller jitter. | Small targets can be hit without slowing down |

### W12.C — Visual craft

The gap between today's Night Glass and a shipping VR interface, named so it can be closed (as found on
2026-11-09; the rows below say what has been done since):

- **Material**: the glass is a flat tint. No blur of what is behind it, no depth, no soft shadow
  (dropped for speed), no light response.
- **Edges**: panel and window edges alias; captured Mac windows are hard rectangles with square
  corners next to rounded Night Glass panels; hover is a 1.5 px outline.
- **Motion**: nothing animates. Panels appear and vanish in one frame; hover and press are cuts.
- **Type and spacing**: sizes follow the scale, but alignment, optical margins, truncation and number
  widths were never reviewed as a whole; text sharpness at distance depends on mip selection alone.
- **Consistency**: three generations of look coexist (window picker, video cinema dimming, Night
  Glass panels); icon weights and corner radii differ between panels.
- **Space**: flat panels at any width, no curvature; the dock, bars and panels were placed one by
  one, not composed as one scene.

| # | What | Done when |
|---|---|---|
| C.1 ✅ | **Design pass on the canvas first**: round 2 (boards 6–9: real glass in a place, every control in every state, panels when loading / empty / failing with notices, and motion: three speeds, two curves, the rules) was approved by the user on 2026-11-10. It is the reference for C.2–C.8. | Approved |
| C.2 ✅ | **Real glass**: on a panel's glass the place behind shows blurred (the coarse levels of the place's 360° picture, so it costs one texture sample; a window behind a panel stays sharp under a denser tint), with a lighter tint (60%, 78% for panels full of text), a soft shadow around the glass drawn by the shader, and an edge light along the top. | Done (2026-11-10), seen in snapshots. About 3.5–4 ms of GPU per frame at 4000×2040 on the Mac's own screen, up about 1 ms: to be measured per eye in the hardware session |
| C.3 ✅ | **Edges and windows**: analytic anti-aliasing of layer edges in the shader, rounded corners and a soft shadow for captured Mac windows, hover as a glow instead of an outline. | Done (C.3a, C.3b, and the windows' shadow on 2026-11-10) |
| C.3a ✅ | **Rounded window corners**: Mac windows in VR get rounded corners cut by the scene shader (18 pt, a little more than macOS's own so no wallpaper shows in them), and every layer's edge is anti-aliased from its signed distance. | Done (2026-11-09) |
| C.3b ✅ | **Hover glow instead of the blue ring**: the window under the pointer gets a soft accent halo around it and a thin line of light along its edge. | Done (2026-11-09); to be judged by eye |
| C.9 ✅ | **Quick settings fit and a settings icon**: the Recenter button sits inside the panel; a gear next to the dock's clock (and a "Settings" tooltip) shows what the clock opens. | Done (2026-11-09) |
| C.4 ◐ | **Motion everywhere** (asked again 2026-11-10: animation on transitions and in every other place in Halliday). One small system: eased values driven per frame in the renderer (`Motion`: quick 120 ms, standard 220 ms, travel 420 ms), interruptible, with a "Reduce motion" setting. See docs/ui.md "Motion". | Built for a and c and parts of b, d and e (2026-11-10), passed by the user with bulk 5; what is left is listed in each row |
| C.4a ✅ | **Panels and windows**: the launcher, Windows panel, file browser, Settings, quick settings, browser settings, keyboard, notices, the dock and video controls fade in and out, growing from 96%; a Mac window arriving in VR fades in; windows in the arc slide to their new places when one joins, leaves or is dragged out, and when the panel distance changes; a change of layout (Focus, Side by side, Grid) moves and resizes them together along the same path (`Glide.fromWidth`), and their bars fade out during the move and back in after (asked 2026-11-10: Focus felt abrupt). | Done (2026-11-10). Left: a window growing from its app's tile, and shrinking away when it leaves |
| C.4b ✅ | **Controls**: hover brightens a control and grows it a little, press sinks it at once, release eases back (the panel's picture cross-fades in 120 ms); tooltips and "open" dots fade with it; toggles slide and their accent fades in and out; the selected segment of a segmented control slides to the new choice (`VRPanel.eased`). | Done (2026-11-10). Left: sliders easing to a clicked value, tabs moving when opened, closed or reordered |
| C.4c ✅ | **Pointer and focus**: the saber eases between idle, over-a-target and pressed; its ring closes smoothly into a dot; the hover glow of a window fades in and out; the resize arc fades in and out; on recentering the windows, the dock and open panels glide to the new front, turning around the viewer. | Done (2026-11-10) |
| C.4d ◐ | **Scene transitions**: a change of environment dips to black and comes back; dimming eases; entering or leaving a video around the viewer, a picture around the viewer or a VR page, and opening or closing the video player or Photos, fades the view up from black in 0.4 s (`Renderer.fadeScene`; a true cross-fade would need the old scene kept, which the renderer doesn't). | Done (2026-11-10). Left: Halliday fading in at launch and out at quit, Mac windows fading as they leave |
| C.4e ◐ | **Content inside panels**: loading placeholders breathe, spinners turn, icons arrive over a placeholder; the page buttons of Files, the launcher and the Windows panel cross-fade to the new page; the caret blinks in the address bar and in Notes (a panel redraws only when it blinks: `VRPanel.caretOn`, `redraw(at:)`). A glide while scrolling was tried (2026-11-10) and taken out after the user's test: it redrew the whole panel every frame (5–30 ms each), so it stuttered and smeared at 120 Hz. | Done (2026-11-10). Left: scrolling that glides, done on the GPU (the panel's content in a taller texture, moved by its UV rectangle, redrawn only at the edges), the suggestions unfolding |
| C.5 ◐ | **Type and layout audit**: tabular numbers for clocks, times, counts and values (2026-11-10); one set of control sizes through `Controls.swift`. Left: one grid and one set of paddings checked panel by panel, truncation rules, sharper text (supersampling or signed-distance text for small sizes). | Every panel passes the same checklist |
| C.6 ✅ | **One look everywhere**: every panel draws its controls with `Controls.swift` (icon button, button, main action, row, segmented, slider, toggle, focus ring, spinner) and has the same loading, empty and error moments; notices come as information, warning (with a button for the way forward) or progress. | Done (2026-11-10). Left: the browser's dialogs and upload sheets, which are still AppKit's |
| C.7 | **Curved and composed**: gently curved wide panels (cylinder layers, 4.6), the dock and bars following the arc; a composition review of the whole scene at seated and room scale. | A screenshot of the full space looks designed as one piece |
| C.8 ✅ | **Sound**: eight interface tones made in code (`Sounds.swift`: hover, press, release, open, close, notice, problem, key), with a "Sounds" level in Settings. | Done (2026-11-10); to be judged by ear. Left: placed in space at the panel, and played in the headset (W9) |

### W12.D — Places to be in

Today the user stands in a void: a dark sky and a grid. Asked for: an ambiance, "a field, a
futuristic lounge, a temple". Three ways to get there, cheapest first; they add up rather than
compete.

| Way | What it is | Looks like | Cost to build | Cost to run |
|---|---|---|---|---|
| **360° image** | An equirectangular photo or render around the user (like the video sphere, one still image) | A real place, photographic. No depth: nothing moves when the head moves, the ground is painted. Fine seated, weaker standing or walking. | Low: the video sphere code already does this; needs an image loader, tone mapping, a horizon/floor alignment and a picker. | Negligible: one texture sample per pixel. |
| **Procedural scene** | Sky, horizon, terrain, stars, fog and light computed by the scene shader (it already ray-casts the environment) | Stylized, in Night Glass's own style (a dusk field, a calm sea, dunes). Has depth and parallax; no fine detail. | Medium: each place is a shader function written by hand; a time-of-day and color system. | Low to medium, set by how rich the shader is; measured per place. |
| **3D scene** | A modeled room or landscape (glTF/USDZ) with baked lighting, drawn as real geometry | The "lounge" or "temple": architecture around the user, correct in stereo, something to walk in at room scale. | High: a second render path (rasterized meshes with depth, composited with the ray-cast panels), a model loader, a lighting bake, and above all the art itself (made, commissioned or CC0). | Moderate: a baked scene of a few hundred thousand triangles is well within an Apple Silicon GPU at 2 × 2304² and 120 Hz, but it must be budgeted against video and WebXR. |

Not planned as environments for now: Gaussian-splat captures of real places (heavy to draw natively
at headset resolution; they stay web content, W10).

Rules for all of them: assets are original or CC0 (e.g. Poly Haven) and listed in THIRD-PARTY.md;
large files are downloaded on first use, not committed; every environment has a dimmed variant for
video and a comfortable brightness for long use; the floor level matches the real floor.

| # | What | Done when |
|---|---|---|
| D.1 ✅ | **Environment system** (`Environments`, `Settings.environment`): a place is chosen from tiles in Settings and remembered; Dusk is the default, and the old grid stays as "Grid". | Done (2026-11-10) |
| D.2 ◐ | **360° image environments**: any equirectangular (2:1) image put in Halliday's Environments folder (Application Support; "Add 360° images…" in Settings opens it) is offered as a place: decoded off the main thread, scaled to at most 6144 px wide, mipmapped. Still to do: a starter set of CC0 panoramas (to be chosen with the user and downloaded on first use, not committed), choosing an image from the file browser in VR, aligning the horizon and a ground disc under the user, HDR tone mapping. | Loading and showing an image works (2026-11-10); passed by the user with bulk 4 |
| D.3 ✅ | **Procedural places**, written for Halliday in the scene shader: **Dusk** (a field under a sun that has just set: warm horizon, drifting clouds, first stars, far hills), **Terrace** (a polished platform at night that holds the sky, a city of lights far below, a moon and an aurora) and **Focus** (almost nothing). Dusk and Terrace are painted into a 360° picture (4096 × 2048, 10-bit) a strip per frame and looked up by the scene, so their cost is one texture sample per pixel: measured in the desktop view, a frame takes 2.6–2.8 ms of GPU with either, the same as Focus (drawn live, Dusk took 8.3 ms). | Done (2026-11-10); the look was approved by the user with bulk 4. Later: day/night variants, ambient sound, the panels taking a light color from the place |
| D.4 ◐ | **3D scene path**: real geometry to stand in. Built (2026-11-10): a geometry pass before the scene pass draws a place's triangles with a depth buffer, per eye (or once in the desktop view, with the same views as the scene pass), into a color and a distance target; the scene shader shows the geometry where it is nearer than the environment (floor, sky, boxes); panels always draw over it. Scenes load through ModelIO (`Scene3D.swift`: .usdz, .usdc, .usda, .usd, .obj; normals made when missing; base color as a color or a texture, emission; scaled to meters if made in centimeters, set on the floor). A 3D file in the Environments folder is offered as a place (a cube on its tile); `--environment scene:/path` shows any file. Lighting is a soft key and fill light for now. The lounge: board 12's small room was not liked (2026-11-10: the lounge is meant to be expansive); its two open concepts were approved and the easier one, A, is built as the Pavilion (place 10): the far view (dusk sky, a sea of clouds, peaks) is baked, and the floor, the roof with its oculus and the eight columns are exact shapes traced in the scene shader (`pavilion`), no meshes needed. Measured in the desktop view behind the launcher: 4.1–4.5 ms of GPU per frame, the same as Dusk (4.4–4.5), with peaks of 6.8 ms while a strip of the far view is re-baked. Option B (a gallery over a canyon) is approved and left for later. Open: baked soft shadows and bounce light for imported scenes. | A test room exported by ModelIO is drawn correctly in the desktop view and in both eyes (2026-11-10): about 0.6 ms of GPU more per frame. Left: the lounge, and the frame cost on the headset |
| D.5 ◐ | **More places**. Built (2026-11-10, board 13, all five approved): Sea, Dunes, Forest, Snowfield and Deep space on the baked path, each with one slow movement; what moves faster than the bake is drawn live (`liveTouches`). Open: day and night variants, the temple and the field as 3D scenes (D.4), a starter set of CC0 panoramas, ambient sound per place, the panels taking a light color from the place. | Each place snapshotted behind Home and Settings in the desktop view (2026-11-10): 4.0–4.9 ms of GPU per frame against 3.6–4.0 for Dusk and Grid; the bake of the Dunes (a height field marched per texel) is the heaviest, about 110 ms once when the place is chosen, hidden in the change of place's dark moment, then a strip per frame every 12 s |

### W12.E — Placement: where everything goes

Asked by the user on 2026-11-10: new windows appear where they happen to land, sometimes behind
others, and a window's drag bar can be drawn behind the dock. Today placement is spread out: the arc
(`WindowManager.arrange`) only spaces windows side by side at one height, hand-placed windows and
remembered places ignore what is already there, and the dock, keyboard, notices and overlay panels
each pick their own spot (`place(head:distance:below:)`, `overlayDistance`) without knowing about
each other. The goal is one system that owns the position of every window and panel.

| # | Task | Done when |
|---|---|---|
| E.1 ✅ | **Find out**: from the code and with the test windows (a tall one, eight at once): the arc centered every window at one height, so a tall window's bar reached the dock; one row wrapped around the user past about six windows, the last ones ending behind the first; the arc ignored hand-placed windows, so a new window could land behind one; a remembered place was used even when taken; new windows went to the far end of the arc, out of view; panels and windows were ordered by distance alone, so a window pulled close could cut through a panel. | The cases above are the checks for the rows below |
| E.2 ◐ | **One placement model**: `Placement.swift` holds the geometry (a rectangle as seen from the viewer, the reserved zones) and `WindowManager.arrange` is the one place that positions windows with it (rows, room around hand-placed windows, the dock's band, where a new window goes). | Windows go through it (2026-11-10). Left: the dock, keyboard, notices and overlay panels still place themselves (`VRPanel.place`, `overlayDistance`); they should become requests to the same model |
| E.3 ✅ | **Reserved zones**: the dock owns a band at the bottom of the view (`ReservedZone`, set when the dock is placed). A window in the arc above it sits as high as it needs for its bar to clear the band; a dragged window stops at the band; a remembered place inside it is not used. | Done (2026-11-10): seen with a 1100-point-tall test window, whose bar clears the dock. Passed by the user with bulk 5b |
| E.4 ✅ | **New windows land in a free, visible spot**: a new window goes into the arc where the user is looking, or just right of the window of the same app that opened it, and the others slide apart; the arc leaves room around hand-placed windows at its distance instead of going behind them; a row wider than about 200° sends its outermost windows to a row above, leaning toward the user. | Done (2026-11-10): eight test windows come in as two rows, none behind another. Left: a notice when a window lands out of view |
| E.5 ✅ | **No overlaps left by hand-placed windows**: a window dropped on another hand-placed one at about the same distance settles beside it (the nearer side); the arc makes room around a window dropped among it; a remembered place that is taken is not used (the window joins the arc in that direction). A window held clearly in front of the others (more than 35 cm nearer) stays there. | Built (2026-11-10); passed by the user with bulk 5b |
| E.6 ✅ | **Depth order that makes sense**: layers have a tier (`QuadLayer.tier`): Halliday's panels and the dock are drawn over windows and their bars, notices over everything; within a tier, far to near. The window in use comes forward where it overlaps another at about the same depth (and its menus stay in front of it). | Done (2026-11-10) |
| E.7 ✅ | **Layouts the user can ask for** (board 11, approved): a layout bar in the Windows panel: **Arc**, **Side by side** (the window in use and its neighbour large, the others small above), **Focus** (the window in use large, the others small above), **Grid** (rows of two); windows are scaled in VR, the real windows keep their size; clicking a small one makes it the one in use. "Remember for these apps" keeps the layout per set of apps open together; "Back to the arc" brings hand-placed windows back too. While dragging, free places (left, middle and right of the arc, and above it) show as dashed outlines and light up within about 10°; let go over one and the window settles there. | Done (2026-11-10), passed by the user |
| E.8 | **With the controllers** (needs the headset, with W11 E.3): grab to move, thumbstick for distance, and the same rules on release. | — |

Order inside W12: **A.1 and B.1 (find out) → B.2–B.3, A.2–A.5 (trust) → C.1 (design pass) → D.1–D.3
(a place to be) → C.2–C.7 (craft) → E.1–E.6 (placement) → D.4 (3D scenes) → the rest.** The virtual keyboard (W11 B.10) and
resizing (W11 C.3) fit between the trust and design steps.

## W13. Home: apps made for VR, and launching the Mac's 🟡 (13.1–13.4 and 13.6 done; 13.5 has more apps to choose from)

Asked for on 2026-11-09. Any Mac app can come into VR, but Mac apps are not designed for it;
Halliday needs a few apps of its own, built in Night Glass like the browser, and a way to start
apps (its own and the Mac's) without leaving VR.

| # | What | Done when |
|---|---|---|
| 13.1 ✅ | **App launcher** (`AppLauncher`): an Apps panel from the dock (or A). Halliday's own apps first (Browser, Videos, Mac Windows, Settings; since 2026-11-10 also Files, Photos, Notes, Clock and Music), then the Mac's applications with their icons, filtered by typing on the Mac keyboard (Return opens the first match). Choosing a Mac app starts it without taking the user out of VR and brings its window in when it appears. | Done (2026-11-09): a test app was started from the launcher's path and its window came into VR. Icons are loaded off the drawing path (pages used to stall while they were read). Since then: the virtual keyboard types into the search (W11 B.10), and holding an app pins it to Home as a favourite (13.6). Later: recents, running apps marked |
| 13.2 ✅ | **Photos** (`PhotoViewer.swift`): a picture from Files opens on a large screen in front of the viewer, or around them when it is a 360° one (2:1, at least 3000 pixels wide; a button switches), in theater mode like a video; a bar below with previous / next through the folder's pictures (also ←/→), recenter and close. The launcher's Photos opens Files in the Pictures folder. | Built (2026-11-10): a flat and a 360° picture seen in snapshots; passed by the user with bulk 6. Left: 180° and stereo photos, a grid of thumbnails, the Photos library, zoom |
| 13.3 ✅ | **Files** (the file browser as "Files", key E or the launcher): any folder, every file; videos open in the player, pictures in Photos, plain text in Notes, anything else in its Mac app, whose window is brought into VR (`AppDelegate.openWithMac`). Picture thumbnails. | Built (2026-11-10): seen in a snapshot; passed by the user with bulk 6. Left: Quick Look previews, file actions (rename, move, trash), search |
| 13.4 ✅ | **Notes** (`NotesPanel.swift`, key N or the launcher): a plain text pad; notes are text files in Application Support/Halliday/Notes, listed newest first; typed with the Mac's keyboard or the virtual one, pasted with ⌘V, saved by itself; the trash button moves a note to the Mac's Trash. A text file from Files is edited where it is. | Built (2026-11-10): seen in a snapshot; passed by the user with bulk 6. Left: a caret that moves through the text, selection, scrolling back, undo |
| 13.5 ◐ | **More, to choose from**: built (2026-11-10): **Clock** (`ClockPanel.swift`: the time and date, a timer with presets that keeps running with the panel closed, shown in the dock, with a chime and a notice at the end; a stopwatch) and **Music** (`MusicPanel.swift`: what Music or Spotify is playing, with artwork from Spotify, position and previous / play-pause / next, through Apple events to a player that is already running; macOS asks once on the Mac's screen). Still to choose from: a calculator, a terminal, a remote view of another computer, a weather panel. | Clock and Music: built, passed by the user with bulk 6 (2026-11-10). The other apps are still to be chosen |
| 13.6 ✅ | **A home state** (`HomePanel.swift`, board 10, approved): while nothing is open, the time and date (and a running timer), favourites (Halliday's apps and Mac apps pinned by holding them in the launcher, up to seven, plus All apps) and up to four "continue" cards, newest first: the last video with its resume point, the last page, the newest note, and the Mac windows that were in VR when Halliday last quit (one click brings them back). 1.6 m away, a little above eye level; it fades when anything opens, follows the user like the dock and comes in front on recenter. | Done (2026-11-10), passed by the user |

## W7. Phase 2 research: Windows VR games under Wine (docs only)

1. How CrossOver/GameHub run D3D11/D3D12 (D3DMetal, DXVK + MoltenVK) and whether a game's textures
   can be shared as IOSurfaces.
2. How Proton's `wineopenxr` bridges Windows OpenXR to a native runtime on Linux, and what a macOS
   equivalent needs.
3. xrizer/OpenComposite as the OpenVR layer inside Wine.

**Done when:** `docs/research/wine-vr-bridge.md` gives a feasibility verdict and a list of unknowns.

**State (2026-11-10): done.** [docs/research/wine-vr-bridge.md](research/wine-vr-bridge.md): feasible
for D3D11 games, not yet for D3D12. Most promising path: a Windows-side OpenXR runtime DLL inside the
CrossOver bottle (`XR_KHR_D3D11_enable` on DXMT, CrossOver's open D3D11-to-Metal layer, whose shared
textures are Metal shared textures published as mach ports), talking to Halliday.app; OpenVR games
through OpenComposite's Windows build in the bottle (xrizer has no D3D11 path inside Wine).
D3DMetal is closed. First experiment (a day or two, no headset): open a DXMT shared texture from a
native process.

## W8. OpenXR on macOS spike

1. Build the Khronos OpenXR loader and `hello_xr` (or a minimal client) on macOS.
2. A stub runtime (`libhalliday_openxr.dylib`, Rust) with a manifest that answers `xrCreateInstance`
   and reports a system.
3. Note what the macOS loader expects (manifest locations, Metal/Vulkan bindings).

**Done when:** a client loads the stub runtime through the loader, and `docs/research/openxr-macos.md`
records the findings.

**State (2026-11-10): done.** The stub runtime is `core/halliday-openxr` (`make openxr`: library and
manifest in `build/openxr/`); it negotiates with the loader and answers instance, system, view and
blend mode calls, and every other core function resolves (the loader calls them all without
checking). `make openxr-check` runs a client against it through the real Khronos loader (OpenXR SDK
1.1.65, built by `tools/fetch-reference.sh` with cmake). Found: on macOS the loader only finds a
runtime through `XR_RUNTIME_JSON` (no default search path). Findings and next steps (sessions, then
`XR_KHR_metal_enable`, then IPC to Halliday.app):
[docs/research/openxr-macos.md](research/openxr-macos.md).

---

## W14. VR games under Wine: Halliday's own OpenVR runtime 🟡 (14.1–14.4, 14.6, 14.8 and 14.10 done; 14.5, 14.7, 14.9 and 14.11 partly)

The first game is an OpenGL game, installed through GameHub (2026-11-10). Its files settle the
path: the game's executable draws with **OpenGL** (it imports `OPENGL32.dll`, no Direct3D) and speaks
an **early OpenVR (1.0.x)** (legacy controller input, no `IVRInput`)
through its own `openvr_api.dll`. That loader finds a runtime through
`%LOCALAPPDATA%\openvr\openvrpaths.vrpath` and loads `<runtime>\bin\vrclient_x64.dll`. So instead
of OpenComposite → a Windows OpenXR runtime → Halliday (W7's plan for D3D11 games), Halliday
provides the OpenVR runtime itself: one DLL in the game's process, talking to Halliday.app through
shared memory.

```
the game's executable ─OpenVR─► openvr_api.dll ─► Halliday's vrclient_x64.dll (Wine, x86_64 under Rosetta)
                                         │  head + controllers ▲   │ eye images (glGetTexImage)
                                         ▼                     │   ▼
                     ~/Library/Application Support/Halliday/OpenVR/halliday-bridge.shm (mmap)
                                         ▲
                     Halliday.app: publishes poses per frame, blits frames to a texture on the GPU,
                     shows them as the projection layer (as an immersive WebXR page)
```

| Step | What | Done when |
|---|---|---|
| 14.1 ✅ | **The bridge** (`core/halliday-bridge`, no_std): one shared file, a header (render size, FOV, refresh rate), head and controller state under a sequence lock, a vsync counter, three frame slots handed over without locks (the game never writes the newest slot nor the one Halliday reads). | Unit tests: state round trip, slot hand-off for every latest/reading pair (2026-11-10) |
| 14.2 ✅ | **The runtime DLL** (`core/halliday-vrclient`): a `no_std` Windows DLL built on the Mac with Rust's own linker (no Windows SDK, no C runtime; kernel32 and opengl32 through `raw-dylib`). `VRClientCoreFactory` → `IVRClientCore_003`; full `IVRSystem_017` (45 methods: displays, FOV with OpenVR's swapped top/bottom, eye offsets, devices, properties, legacy controller state, button events) and `IVRCompositor_021` (43: `WaitGetPoses` paced by Halliday's frames, `Submit` copying OpenGL eye textures into the bridge with the game's GL state restored); Chaperone, Settings, RenderModels and Applications answer plainly; Overlay, ChaperoneSetup, Screenshots, ExtendedDisplay, TrackedCamera, Resources and DriverManager are stand-ins that log their first call. Logs to `OpenVR/vrclient.log`. | `make vrclient` builds an 89 KB x64 DLL exporting `VRClientCoreFactory` and importing only kernel32 and opengl32 (2026-11-10). Inside Wine: waiting for GameHub's first launch of the game |
| 14.3 ✅ | **Halliday's side** (`game_bridge.rs`, `GameBridge.swift`): installs the DLL in `OpenVR/bin/` and `bin/win64/`, creates the bridge, publishes the head and two emulated Vive wands every frame, wraps the shared memory as a Metal buffer and blits each new frame into a side-by-side texture (no CPU copy), flips OpenGL's bottom-up rows, and shows it as the projection layer with reprojection; a notice when a game starts and stops. The desktop view, wider than one eye, now falls back to the other eye's image (WebXR pages too). | `halliday-probe game-sim` (a simulated game on the bridge, rows bottom-up like OpenGL) is shown world-fixed, upright, at 60 Hz, ~3 ms of GPU (2026-11-10) |
| 14.4 ✅ | **Controls in the simulator**: while a game presents the mouse turns the head; left button = right controller's trigger, right button = grip; Space = touchpad click, Tab = menu, arrows = touchpad touch; with Shift, the left controller. **Hands placed by the mouse** (2026-11-11; the user: The Unity game couldn't be played with the wands fixed in front of the view, aimed where the head looks): with ⌥ the mouse moves the right hand instead of the head (⌥⇧ the left), from the shoulder and turned with the body, the scroll wheel brings it nearer or farther (12–80 cm), and it stays where it was put until H brings both back to the gaze. Seen in the Unity game (`--game-keys aim:…`): both hands where they were put, and a trigger press with the right hand started the game's loading. | Seen in the bridge by game-sim (state round trip); the game's response is part of 14.6 |
| 14.5 ◐ | **Pointing a Wine prefix at Halliday**: `halliday --install-openvr PREFIX` (or `gamehub` for every GameHub container) installs the DLL and writes `openvrpaths.vrpath` for every user of the prefix (a copy of an existing one is kept), then exits. Done for the OpenGL game's container (2026-11-10). GameHub, found at its first launch: wine-proton 11.0 with GPTK 3.0, no built-in `vrclient`/`openvr`/`openxr` in its Wine (so nothing competes with Halliday's DLL); each game setup is a "virtual container" (`~/Library/Application Support/com.gamemac.www/wine-engine/containers/virtual_containers/N`) whose `drive_c` is the writable layer mounted over a base container at launch (SandboxFS); the Windows user is `steamuser`; `z:` is `/`. Before it, the OpenGL game stopped with `VRInitError_Init_PathRegistryNotFound`, as expected. Open: a button in Halliday for it; CrossOver bottles; whether GameHub ever rewrites the file. | The OpenGL game's `openvr_api.dll` loads Halliday's DLL (its log says "connected to Halliday") |
| 14.6 ✅ | **The OpenGL game in Halliday**: VR_Init, frames on screen, playing with the emulated controller; then frame rate (the copy is `glGetTexImage` into shared memory: measure, then zero-copy through IOSurface if needed), and what the stand-ins' log says the OpenGL game still wants. Found (2026-11-10): after VR_Init the OpenGL game asks for an **OpenGL 3.2 compatibility** context, which macOS doesn't have (Wine: "OS X only supports forward-compatible 3.2+ contexts"), and quits silently. The runtime now redirects the game's import of `wglGetProcAddress` and turns such a request into a core one (`glfix.rs`); with that the OpenGL game creates its context, asks for its render size, runs its frame loop and submits both eyes in one texture (the bridge now sizes images by bytes and copies a texture shared by both eyes once: format v2). It then stayed on its logo: its shaders are old-style GLSL (`attribute`, `varying`, `gl_FragColor`), which the core context refuses. The runtime now translates them when the game hands them over (`glShaderSource`, translator `halliday-bridge/src/glsl.rs`, unit tested: version 1.50, in/out, a declared output, `texture`, no precision words, no stray `;` after functions or function-defining macros); all of the OpenGL game's shaders compile, and failures would be logged with the driver's message. Seen in Halliday's bridge (`halliday-probe game-peek`, 2026-11-10): the OpenGL game's frames; Halliday at 60 fps, 3.7–5.7 ms of GPU. | Passed by the user (2026-11-10): The OpenGL game starts, its controls answer (Space and the buttons) and it plays in the simulator. Still to do: frame-rate measurements of the copy, and the headset |
| 14.7 ◐ | **Direct3D 11 games** (most of the Steam VR library): the runtime reads a D3D11 eye texture through the D3D11 API itself (`d3d11.rs`: `CopySubresourceRegion` into a staging texture, `ResolveSubresource` first if multisampled, `Map`), so it works on GPTK/D3DMetal, which is closed, as on DXMT or DXVK; RGBA and BGRA 8-bit formats (the bridge, v3, says which), rows top-down. Built and tested (2026-11-10) with `vrtest.exe` (`make vrtest`: a stand-in D3D11 game that loads the runtime as `openvr_api.dll` does and submits a BGRA test pattern) under GameHub's Wine and GPTK: frames arrive upright, eyes and colors right, in Halliday's view. Open: a real D3D11 game; 10-bit and float formats. The second game, **a Unity game** (installed through GameHub, 2026-11-10; Direct3D 11), needs much more than the OpenGL game: Unity's built-in VR asks for `IVRSystem_019`, `IVRCompositor_022`, `IVROverlay_018` and the Chaperone (C++ interfaces), and its SteamVR plugin for `IVRSystem_020`, `IVRInput_007`, `IVROverlay_020`, `IVRRenderModels_006` and others as **C function tables** (`FnTable:…`, no `this`). Its input is **SteamVR Input**: an action manifest (`StreamingAssets/SteamVR/actions.json`: its actions in several sets) with default bindings per controller (`bindings_vive.json` for the wands Halliday emulates). Built (2026-11-10): the method tables of every interface version, C++ and `FnTable:`, are generated by `tools/gen-openvr-tables.py` from Valve's `openvr.h` at tags v1.0.10, v1.0.12 and v1.7.15 (`src/iface/tables.rs`; a method Halliday hasn't written is a stand-in that logs its first call and returns 0), and `IVRInput_007` reads the manifest and the Vive bindings at `SetActionManifestPath` and answers digital, analog and pose actions from the emulated controllers (skeletons unavailable). Unity loads and unloads the runtime several times at start, so its log appends. Its frames are one texture of 4030 × 2054 for both eyes (the Unity game renders 1.4× the size Halliday asks for), which the bridge takes as one image over both eyes' areas (`fits_shared`). **Result: The Unity game runs in Halliday** (its first scene, both eyes, the controllers in hand, at the display's 60 frames/s in the test window; it polls its actions every frame). Open: playing it through (the user's test); overlays (`IVROverlay_020` is called for a loading overlay: Halliday answers with stand-ins); render models (none: Unity shows its own); the OpenGL game and vrtest still pass. The third game, **an Unreal 4 game** (2026-11-11; Direct3D 11, the SteamVR Input plugin), asked for `IVRInput_006` (OpenVR v1.4.18: 007 without `GetActionBindingInfo`, now generated too) and crashed on `IVRExtendedDisplay::GetWindowBounds`, a stand-in that left its out pointers unwritten (Unreal asked Metal for a texture 32768 pixels high); the interface now answers with the PS VR2's panel. It then plays: its manifest's Vive bindings drive the emulated wands (the touchpad and the trigger), frames through the window at about 60 a second. Open: playing it by hand (the user's test). | A D3D11 SteamVR game shows its frames |
| 14.9 ◐ | **Frames without the copy stall.** Measured (2026-11-10), before: the copy into the bridge took 8.1–8.7 ms a frame for the OpenGL game (OpenGL, 17 MB a frame) and 6.8 ms for vrtest (D3D11, 2048 × 1024), all on the game's render thread; too slow for the headset's 90–120 Hz. Built: each frame starts a GPU copy and returns (OpenGL: into a pixel buffer object; D3D11: into a staging texture; two per eye alternate), the next frame maps it, and the runtime's own copy thread copies the rows into the bridge and publishes the frame (one frame later; reprojection hides it), the buffer unmapped a frame after. Result: **D3D11 2.6 ms** on the game's thread (mostly `Map` waiting for the data; the 3.3 ms row copy on the copy thread), the common case among SteamVR games; **OpenGL unchanged at ~8.2 ms**, because Apple's OpenGL makes `glGetTexImage` into a pixel buffer wait for the GPU to finish the frame (reading as BGRA was slower still: 10.3 ms). The Unity game (D3D11, 4030 × 2054, 33 MB): the row copy on one thread took 11.9 ms (2.8 GB/s out of mapped memory under Rosetta), longer than a frame, so the game waited for it at 56 frames/s; it is now split over four threads (**3.1 ms**), and the Unity game runs at the display's rate. What remains on its thread is `Map`, **6.1 ms**: D3DMetal copies the texture out itself when it is mapped, even when the GPU finished long before (tested with `D3D11_MAP_FLAG_DO_NOT_WAIT`: ready in 98–99.8 % of frames, as slow), about 5.4 GB/s; at 90 Hz that is over half the frame. Research (2026-11-11, [docs/research/zero-copy-frames.md](research/zero-copy-frames.md)): D3DMetal 3.0 shares no textures (`GetSharedHandle` is `E_NOTIMPL`), so the frames go through a window instead: the runtime presents the eyes to a borderless window with a swap chain on the game's own device (a GPU copy, plus the frame's number in an 8-row band), and Halliday captures that window with ScreenCaptureKit, each frame an IOSurface it uses without a copy. Prototype (`present.rs`, `HALLIDAY_PRESENT`): **The Unity game 0.035–0.044 ms a frame on its thread** instead of 6.3–6.5 ms, 5725 of 5727 frames captured, every one pixel-exact; the frame reaches the capturing process 4.4–5.1 ms (median) after `Present`, at 90 and 120 frames/s on a 240 Hz virtual display, 0.3–0.8 % of frames lost; OpenGL the same way costs 2.0–2.6 ms (mostly `SwapBuffers`, to move off the game's thread). Native code inside Wine (through Wine's unix-call dispatcher) and DXMT's shared textures (opened from Halliday with public API) were also proven possible, as later, faster paths. **Built (2026-11-11)**: frames go through the window whenever Halliday can capture it, with the copy as fallback (`present.rs`, `GameFrames.swift`, bridge v5). On the game's thread, at Halliday's preview rate (60 Hz): **vrtest 0.03–0.08 ms** a frame (copy: 2.6), **The Unity game 0.2–0.25 ms** (copy: 6.3–6.5 ms; its eye size changes often, Unity's adaptive quality, and the window follows), **The OpenGL game 0.016 ms** (copy: 7.8–8.2 ms; OpenGL's blit and swap run on a runtime thread, where Apple's OpenGL waits about 7 ms for the game's GPU work); the capture missed 0–6 frames in 600; pictures checked against the copy path (`--copy-frames`). **Measured at 90 and 120 Hz** (2026-11-11, `--test-headset HZ`: an invisible display driven as the headset, paced by a timer; [details](research/zero-copy-frames.md#measured-at-the-headsets-rates-2026-11-11)): The OpenGL game at 90.0 and 120.0 frames/s, the Unity game at 90 and 104 (its own rendering is the limit at 120), 0.01–0.2 ms a frame on the game's thread, the capture losing almost nothing; a frame's pose is 37.5 ms old when it reaches the eyes at 90 Hz (29.2 ms for the OpenGL game at 120; 54 ms for the Unity game at 120, whose frames wait in Unity's queue: holding `WaitGetPoses` for the previous frame's GPU work, as SteamVR does: **built** (2026-11-11, `d3d11.rs` pacing; [measured](research/zero-copy-frames.md#waiting-for-the-gpu-in-waitgetposes-2026-11-11)): The Unity game's pose at the eyes 37.5 ms instead of 54.1 at 120 Hz, for about 12 % fewer of its frames, the Unreal game's 45.8 instead of 54.1 with none lost; OpenGL games not yet); a game whose frames arrive right at Halliday's frame boundary (vrtest) loses a quarter of them to newer ones. Still to measure on the headset: motion to photon with tracking. Later: DXMT's shared textures (direct, no window) when a game runs on DXMT. | D3D11 copy under 3 ms on the game's thread (done: the window path, 0.2 ms for the Unity game); the OpenGL game and the Unity game at 90 frames/s (to measure on a 90 Hz display or the headset) |
| 14.10 ✅ | **Leaving a game for Halliday and coming back.** Design: canvas board 14 (2026-11-11), option A approved by the user: Esc or the PS button brings Halliday up over the game, whose world stays around, dimmed and blurred; a bar with Back to the game, Recenter and Quit game (asks first; force quit after 10 s); the dock below; Esc doesn't quit Halliday while a game runs. **Built (2026-11-11)**: `GameBar.swift` (the bar, the quit question, "Asking … to quit", Force quit after 10 s: the game's Mac process from its frames window, or by its executable's name), `AppDelegate.setGameAway`, the dim and blur in the scene shader (`gameAway`, 420 ms; the place and a loading skybox dim too), the game's controllers let go and its keys stay with Halliday (`GameBridge.setPaused`, which sends the dashboard and focus events), the hint at a game's first three starts, Halliday's notices over a game. Tested with vrtest (`--game-keys away@A-B,quitask@T`). Since 2026-11-15: the PS button tapped on a Sense controller brings Halliday up and goes back (a Quest app had no way to the bar from the hands), and the bar holds Halliday's volume, seated or room-scale, the floor's height in the game's world and passthrough, the headset's brightness, the time, the controllers' batteries and a "Calibrate pointer" button (built in the bar's style, not on the canvas first; the brightness command and the batteries not yet tried on the headset). Open: the game as a card (option B, not chosen); a Quest app isn't told it lost the input (its session stays focused). While a game presents, its frames fill the view and Halliday has no way out short of quitting the game (the user, 2026-11-10, in the Unity game). What SteamVR's dashboard does, in Night Glass: a key and a controller button (the system button) bring Halliday's place and dock up over the game, which keeps running behind (dimmed, its frames paused in view, the game told through `VREvent_DashboardActivated` / `InputFocusCaptured` so it pauses itself), with the game as a card to go back to and a way to quit it. Design on the canvas first. Built meanwhile (2026-11-10): W/A/S/D/Q/E walk whenever a game presents, in either mode (the Unity game is room-scale; seated mode puts the user back in place when the game stops). | Back to Halliday and into the game again without quitting it: passed by the user (2026-11-11) |
| 14.11 ◐ | **What a compositor does besides frames** (the bridge, format v4). Built and tested (2026-11-10) with `vrtest` and the Unity game: **overlays** (`IVROverlay` 016/018/020: up to 8, in the room or following the head or a hand, pictures from Direct3D 11 or OpenGL textures, raw pixels or a file, scaled to 2048 px, copied at most every 100 ms; Halliday draws them over the game's frames); the **skybox** for loads (`SetSkyboxOverride`: one picture, a stereo pair or a cube's six faces made equirectangular, 0.3 s for the Unity game's); **fades** (`FadeToColor` over the frames or, with `bBackground`, over the place; `FadeGrid`; `SuspendRendering`); a **heartbeat**, so a game that stops sending frames while it loads stays in Halliday (the place, its skybox and its overlays show instead); Halliday's **requests as events**: quitting Halliday asks the game to quit (`VREvent_Quit`, acknowledged), and Halliday's interface over the game (14.10) sends the dashboard and input-focus events and `ShouldApplicationPause`; **frame timing** (`GetFrameTiming`: display frames the game was late for, its time from `WaitGetPoses` to `Submit`; GPU time isn't measured) and **pose prediction** (two display frames ahead, from the head's velocities). The Unity game now shows its own loading screen (its overlays over its skybox) and its opening. **Overlay input** (2026-11-11, bridge v6): an overlay set to take the mouse (`VROverlayInputMethod_Mouse`) is pointed at with the hands: Halliday finds where a hand's ray meets it, draws the saber from that hand, and publishes the spot (`Pointer`); the runtime turns the changes into the game's focus enter and leave, mouse move, button down and up (the trigger) and scroll events (the wheel, with `SendVRScrollEvents`), in the overlay's mouse scale, its bottom left at 0, 0; `ComputeOverlayIntersection` and `IsHoverTargetOverlay` answer from the same geometry (`halliday-bridge` `math::overlay_hit`, tested on the Mac). Tested with `vrtest`, whose panel takes the mouse and marks each click: all six kinds of event arrive, and the mark lands under Halliday's saber ring. Open: a tint other than white; dashboard overlays and SteamVR's keyboard; OpenGL skyboxes; real GPU timing. | A game's loading screens, fades and quit work as under SteamVR (done for the Unity game and vrtest) |
| 14.8 ✅ | **Setting games up from Halliday, not the terminal.** Making Halliday a game's VR runtime (today `halliday --install-openvr gamehub`, after the game's first launch) becomes something the user sees and controls in VR. Design: canvas board 15, approved by the user (2026-11-11): a Games app (launcher, Home) listing GameHub's VR games with a status each and one action, a first-time screen that asks before writing anything (with "set up games I add later"), Play through GameHub if it can be asked to (else its window brought into VR). **Built (2026-11-11)**: `GameLibrary.swift` (GameHub's Steam libraries and their `appmanifest_*.acf`, a game is VR when its folder has `openvr_api.dll`, its container from `game_container_store.json`, its state from `openvrpaths.vrpath`, each launch recorded: minutes played, or why it stopped, including a start while Halliday wasn't running, which the runtime now logs with the game's name), `GamesPanel.swift` (the first-time screen, skipped when everything is set up already; the list, problems first; each game's action; "Set up games I add to GameHub", checked every 20 s while Halliday runs), Play through GameHub's own link (`gamehub://launch/steam/<id>`, what its desktop shortcuts open), Open GameHub brings its window into VR. In the launcher and Home's default favourites. Not built: writing into GameHub's base container (d); CrossOver and Whisky. The plan was: (a) **Finding the games**: GameHub's containers and the games bound to them (`game_container_store.json` names them), later CrossOver and Whisky bottles; (b) **A status per game**, checked live: *Ready* (the prefix points at Halliday and its runtime is current), *Not set up*, *Set up, waiting for its first launch* (no container yet), *Changed by another app* (`openvrpaths.vrpath` no longer points at Halliday), *Runtime out of date* (an older DLL than the app's); (c) **Actions**: Set up, Check again, Repair (rewrite the file and the DLL), Undo (put back the file kept from before, or remove it), each with a clear result and a notice; (d) **No first-launch failure**: try writing the file into GameHub's base container so new games inherit it (to verify that its layering passes it through), otherwise watch for new containers while Halliday runs and set them up at once, with the user's consent kept in a setting ("Make Halliday the VR runtime for GameHub games"); (e) **What happened at launch**, shown in VR: the game connected, or it tried and stopped (from the runtime's log: no Halliday running, an OpenGL or shader problem), with what to do next. PRIVACY.md says what is written where, only after the user's yes. | A game installed in GameHub plays in Halliday without the terminal, and the user can see and fix its state from VR: passed by the user (2026-11-11) |

---

## W15. A real OpenXR runtime on the Mac, and what plugs into it 🟡 (researched 2026-11-12; first in line since then)

**Priority (the user, 2026-11-12):** the controllers' tracking works, if not perfectly; its
refinement (W11 "E.2 in detail", "Next") waits, and this comes first.

**Why.** Two questions from the user on 2026-11-12 met at the same missing piece. A Windows VR app
wouldn't start in GameHub, and Quest games (Android APKs): can Halliday run them?
Both need Halliday to speak **OpenXR**, which today it only does as a stub (W8). W14's runtime is
OpenVR, for the Steam games of that kind; newer VR software is more and more OpenXR only.

**What was found (the web and the sources, 2026-11-12).**

- **Quest APKs already run on Apple Silicon, and the code is open.** Klepton (Max Thomas,
  `shinyquagsire23/Klepton`, MIT): no virtual machine and no JIT; a relinker turns the game's
  Android ARM64 libraries into Mac libraries, with its own stand-ins for Android's system pieces
  (bionic, the NDK, JNI), for Meta's VR plugin (`ovrp_*`) and platform SDK, and its own OpenXR
  towards the game; Vulkan through MoltenVK, OpenGL ES through ANGLE. On the Mac by itself it
  shows a window; on a Vision Pro, the headset. Its list of working games: Beat Saber, BONELAB,
  SUPERHOT VR, Resident Evil 4 VR, Into the Radius, Red Matter 2 and others. Only "Java-thin"
  games; compatibility is game by game.
- **A fork already sends it to a headset from a Mac, through plain OpenXR.**
  `armax9/Klepton-MoltenVR` (MIT; says macOS 26 or later; reports Batman: Arkham Shadow,
  Assassin's Creed Nexus VR and Walkabout Mini Golf at gameplay on an M3 Max) adds one file,
  `source/runtime/gfx/kl_moltenvr.mm` (671 lines): an ordinary OpenXR client. It loads a
  runtime's library from a fixed path, negotiates as the Khronos loader does, asks for
  `XR_KHR_metal_enable` (and `XR_KHR_convert_timespec_time` if there), and uses about 37 core
  functions: a session bound to a Metal command queue, the LOCAL, STAGE and VIEW spaces, the two
  stereo views' sizes, one Metal swapchain per eye (BGRA or RGBA 8-bit, sRGB first), the frame
  loop, `xrLocateViews` / `xrLocateSpace`, and actions bound to the Oculus Touch profile (grip and
  aim poses, trigger, squeeze, thumbstick with click and touch, A/B/X/Y, menu, haptics). The
  runtime it loads is MoltenVR's, which is closed (binaries, a paid licence) and streams to a
  Quest. Nothing in the conversation is MoltenVR's own: another runtime's path in that one line
  takes its place.
- **Nothing found drives a PS VR2 from a Mac** but GAV's player and Halliday. The other open Mac
  runtime, OXRSys (`Geodesic-Games/OpenXR-OSX`, MPL-2.0), streams to Quest, Pico and Vision Pro.
  On Windows and Linux: Venture (GPL-3.0), Refract (GPL-3.0) and Android XR Bridge do the same job
  as Klepton, towards the PC's OpenXR runtime. All of these are two or three months old.
- **Game files and accounts.** Klepton and the fork take the user's own APK and OBB files.
  Venture signs into the user's Meta account to download what they own; the press advised care,
  nobody knowing how Meta will take it. Halliday would take the user's own files, as Klepton does,
  and say so in PRIVACY.md when it comes to it.
- **A Windows OpenXR app tried**: it stops at
  "WebView2 runtime not found", which is the container's to provide (GameHub's side: nothing in
  its dependency recipes names WebView2); then it speaks OpenXR only (no OpenVR in it)
  and renders with Vulkan (`XR_KHR_vulkan_enable`), neither of which W14 has. So it needs, in
  order: WebView2 in its container, an OpenXR runtime a Windows app under Wine can load, and
  frames from Vulkan.

**So:** not an Android layer (Klepton is one), but the runtime both things need.

| # | What | Done when |
|---|---|---|
| 15.1 ◐ | **Sessions, Metal swapchains and the frame loop** in `core/halliday-openxr` (today: instance, system, views; W8): `XR_KHR_metal_enable`, the session's states and events, the three reference spaces, swapchains whose pictures reach Halliday.app without a copy (IOSurface), `xrWaitFrame` paced by Halliday's display, `xrLocateViews` from the head tracker with each frame shown for the pose it was drawn for (the projection layer and reprojection games already use), composition layers (projection first, then quads). The app's side reuses W14's: a game from its first frame, Halliday over it, pausing, quitting. **First light (2026-11-12):** `session.rs` (sessions and their states and events; the VIEW, LOCAL and STAGE spaces, LOCAL being where the head was at the first frame; `XR_KHR_metal_enable` swapchains, three images each, textures on the application's own device made by `metal.m`; `xrWaitFrame` on Halliday's display frames; `xrLocateViews` from the head Halliday publishes, the eyes half the IPD apart with the fields of view it asks for; `xrEndFrame` showing the first projection layer; actions taken and answered inactive, an action space being the hand's pose). The runtime is the native game side of W14's bridge (`GameSide`), so to Halliday the application is one more game and the app itself didn't change: frames are read back on the application's queue behind its own drawing and copied into the bridge with the pose they were drawn for. Checked with `make openxr-metal-check` (`tools/openxr-metal-check.m`: a Metal session opened the way Klepton's fork opens its runtime, drawing a pattern fixed to the room): 400 frames into `halliday-probe game-host`, the picture upright and its colours right; then into Halliday itself on the headset's display, both eyes, lens-corrected, shown under the application's name. **Open:** speed (the copy through memory gives about half of 90 frames a second at 2000 × 2040 an eye: the textures themselves have to be shared, IOSurface, as planned); the pose predicted to when the frame is shown (it is the one Halliday published last); layers other than the first projection; multisampled and array swapchains tried by nobody yet; seen by the user in the headset with the head moving. | A Metal OpenXR application shows a room-fixed picture in the headset, steady as the head turns, at the display's rate |
| 15.2 ◐ | **Controllers as OpenXR actions**: action sets, the Oculus Touch profile's bindings answered from the Sense controllers (buttons, triggers, sticks; grip and aim poses from W11 E.2's tracking, with what a controller does while it isn't seen), haptics (with E.1's rumble). **Built 2026-11-12, not yet tried on the headset:** while a game or a Quest app has the input, each held Sense controller is that hand in the bridge (`GameBridge.realHands`, from `AppDelegate.updateSense`: where the cameras see it, a guess beside the body until they do; pointing as Halliday's pointer does, tilt and heading included; trigger, grip, stick, its click and touch, cross/square as A, circle/triangle as the menu button, Options/Create as system), which also gives Windows games real hands; and the runtime answers actions from the bridge (`session.rs` `Part`, `part`, `read`, `reading`: one profile's bindings, a Touch controller's when offered; state taken at `xrSyncActions`, with "changed" against the sync before). Recentering from a controller too: PS held 0.8 s is R held (a tap still sets where the controller points), and a recenter now also puts a running game's world back in front of the user (`GameBridge.recenter`: the game's world has an origin in Halliday's, which follows the user until the game connects). With the pointer on a Mac window a controller now does the mouse's part (`MouseOwner.controllerRelease`, `controllerMoved`, `controllerScroll`: a press had no release, so a trigger never clicked a page; the stick scrolls the page), and the pointer goes to what the hand's own ray meets (`updateSense`: from the head, a controller aimed at the dock pointed past it). The user's height in a game's world too (`GameBridge.raise`, `floorLift`, remembered): R1 held and a stick up or down, the sticks then kept from the game. Still to do: grip and aim as two poses (both are the pointing pose now), haptics, the interaction-profile-changed event, a hand's velocity. | A client reads both hands' poses and every button |
| 15.3 ◐ | **A Quest app through Klepton**: Klepton's fork built and pointed at Halliday's runtime, an app from the user's own files, what it asks of the runtime that 15.1 and 15.2 don't yet give, and how a user gets there without a terminal (Games, W14.8). **Klepton's fork runs on Halliday's runtime (2026-11-12).** Built on this Mac with the Command Line Tools alone (Homebrew's `pkgconf`, `sdl3`, `vulkan-headers` and `molten-vk`), with our changes kept as `tools/klepton-halliday.patch`; its OpenXR client makes a native Metal session on `libhalliday_openxr.dylib` and submits frames into the bridge. **Installing and playing from Halliday:** `QuestApps.swift` installs an APK (Files, or `--install-apk`), lists it in Games and starts the runner on it. Nothing in Halliday or in the patch knows an app by its name: Unity and Unreal apps are found by their libraries, an app whose manifest starts a `NativeActivity` by its `android.app.lib_name` (`KL_NATIVE_ACTIVITY_LIB`), all through Klepton's general way in (`KL_UNTESTED`); what one app needs that others don't is a `settings.json` in its own folder (`QuestApp.settings`: the network for its player, settings for the runner). **Apps in two halves** (a web interface that starts a native player): the web half, a Capacitor application inside the package, is hosted by Halliday in a browser tab (`QuestAppWeb.swift`: the package's files served under the app's own scheme, Capacitor's Android bridge answered in Swift, the page's requests to its servers made for it, its downloads and unpacking into the app's folder), and "launch in VR" starts the player with what the page handed over (`KL_APP_SESSION`, `KL_APP_EXTRAS`, answered in the patch's `kl_jni_appsession.c`), plus what such an app's Android side adds on a headset (read from the APK's `classes.dex` with `dexdump`). **General mechanisms found by running apps (2026-11-12 and 13):** download progress as steps; listeners declared as callbacks, as Capacitor's Android side does; paths with a space in them; `XR_FB_space_warp` offered by name (`KL_XR_SPACE_WARP`); libc functions Klepton lacked (`pthread_attr_getschedparam`, `wcsrtombs`); a projection layer's own rectangle (`subImage.imageRect`, for engines that scale their resolution); quad layers composited by the runner (`KL_MOLTENVR_COMPOSITE_PANELS`), and array views of render targets for engines that sample them through array samplers (`KL_VK_TARGET_VIEWS_AS_ARRAY`, a per-app setting; the patch's panel and shader dumps, `KL_MOLTENVR_PANEL_DUMP` and `KL_VK_SHADER_DUMP`, help find such cases); the world's floor at Halliday's floor (`KL_MOLTENVR_LOCAL_FLOOR`); the panel's own resolution (`HALLIDAY_EYE_SIZE`, 2000 × 2040 an eye). Vulkan engines draw through MoltenVK. **Compatibility work (branch `quest-compat`, 2026-11-30):** every app had been killed by macOS at its start since development builds took the hardened runtime, and in every release (status 9, "CODE SIGNING: rejecting invalid page": Klepton relocates an app's libraries in memory before making them executable); the runner now carries `allow-unsigned-executable-memory` (`app/QuestRunner*.entitlements`). OpenGL ES apps draw through ANGLE, carried beside the runner (the fork's patched ANGLE, built from source or its pinned prebuilt pair, `tools/fetch-angle.sh`), on for every app not yet seen drawing with Vulkan, the choice kept per app from its runs (`QuestApps.learnGraphics`); measured headless against `game-host`: a Unity 2019 OpenGL ES app went from one flat colour to its scene, about 90 frames a second at 2000 × 2040 an eye. Then in the headset (the runtime beside the runner made current again: one built before PR #18's bridge played unseen): at full size, with the user's half rate and spacewarp on, 43 to 45 frames a second, the GPU full (Halliday 70 to 80 % of it, spacewarp's optical flow included), 65 to 77 ms from pose to eyes; with both off, 60 to 66 frames a second at 90 Hz and 55 ms, the GPU still full (Halliday about 50 %, the runner 39 %), Halliday's own late latch taken 33 to 35 ms before a frame is seen (21 ms without a game). The user: much more usable; still tearing, stutter, head and hand tracking. So: Quest apps follow the game render scale (`HALLIDAY_EYE_SIZE`), their hands are predicted to when the app's frame is seen (`gameHandLead`), and an OVRPlugin app gets a Touch controller's tracked pose from the grip (`KL_OVRP_TOUCH_FRAME`, Klepton's conversion, off by default under MoltenVR; the user: the angle much better, not perfect). The user then: stutter almost always, the picture lagging the head, a rare vertical tear. Measured on the headset unworn at 90 Hz: "game audio in PS VR2" captured the Mac's mix through ScreenCaptureKit while a Quest app played, which put macOS's recording indicator on the headset's display and its frames through the window server (the log of the worn session: 11 to 15 refreshes lost in 600, the head's orientation 38 to 40 ms old when seen; unworn, 33 to 38 ms against 27 without the capture). A Quest app's sound now goes straight to the headset's own output (the patch's `KL_AUDIO_DEVICE_UID`, `SystemGameAudio.headsetOutputUID`), and no capture runs for it: 27 ms, no refresh lost, the window server off the GPU. What is left is the GPU itself: 97 % busy at its full 1398 MHz (read through IOReport's GPU performance states), Halliday about 55 % of it and the runner 38 %, the app at 77 frames a second for 90 refreshes. Copying its frames through memory is not what holds it: the runtime's own line (`[halliday-openxr] 600 frames`) says 1.7 ms waiting for the GPU's copy and 0.9 ms into the bridge. At a render scale of 80 % (1600 × 1632 an eye, about what a Quest gives such an app by default) the app made 87 to 88 frames a second and the GPU had room. The user then: the stutter almost only in the left eye. Measured with the head turned by a recording (`--replay`) and every frame the app sent kept (`halliday-probe game-frames`): once every 8 frames the left eye's picture was another frame's, under the frame's own pose (its offset to the right eye off by about 6 pixels, then back). The Klepton client never made the shared event an OpenGL ES app's frames signal, so it composited eyes the GPU had not drawn yet; it does now (the patch), and the app's `ovrp_EndFrame` fences its eyes before announcing them: no such frame in 150, and the app at 86 to 88 frames a second at full size, from 77. The user: night and day; but no bodies, the player's or the targets', only their guns floating. Klepton describes OpenGL ES 3.2 where ANGLE has 3.0, and Unity skinned on the GPU with compute shaders that never compiled (Klepton's notes have the same in several other Unity apps, fixed there one app at a time); a Unity app is now told 3.0: the same moment replayed, arms drawn where only a wrist band floated, no compute shader made, the same frame rate. Since 2026-12-03 a Unity app is told 3.2 again, with the ES 3.1 storage limits (`KL_GL_ES31_LIMITS`) and skinning on the CPU by Klepton's `disable-gpu-skinning`: told 3.0, Unity refused one of an app's shaders and drew its surfaces solid magenta, and told 3.2 without the limits it did the same; with 3.2, samplers named past 40 letters lost their pinned unit in Klepton (82 000 "Invalid texture unit!" a run, the environment gone), which the patch now keeps up to 96 letters. Seen whole on one Unity 2023.1 app, by its user; the app the 3.0 was measured on is still to be run this way. **Data files (OBB):** an app's `.obb` installs with its APK when it lies beside it (or in a folder named after the package), on its own for an installed app, or with it from a `.zip` or `.xapk` (SideQuest's bundles), into `userdata/Android/obb/<package>/`, shown in `userdata/obb` too at each run (Unity's `getObbDir()`), with `KL_GUEST_OBB` for Unreal, as Klepton's own launcher places them; tried with made-up data files and a run (the links in place), not yet with an app that needs one. Still to do there: the user's eye on 80 % with FSR against 100 %, and perhaps a lower default for Quest apps; Halliday's own GPU cost while a game shows (a resample of the game's frame at 2304 an eye, then the lens pass); the tearing (perhaps the composited path, gone with the capture, or these frames); whether ANGLE on harms a Vulkan app's first run; the fork's general launch settings (in-app video: `KL_VK_VIDEO_IMPORT`, `KL_MEDIA_EXTRACTOR`, `KL_VTDEC_BGRA`; `KL_VK_VIN_SEPARATE_OFFSETS`; Unreal's `KL_VK_VIN_FILL`; `KL_GL_MSRTT` for Unity's OpenXR plugin); the fork's per-app settings, carried as its data; a headless check of an installed app. Since 2026-12-06 an image copy the app asks for (`glCopyImageSubData`, which ANGLE on Metal lacks) is made through a read framebuffer for every app, between uncompressed 2D, cube map, array and 3D textures: passed through it only failed (seen on an overlay layer's picture). One app's objects still draw white in play, with no error in the log: not found yet. **Next:** the user's runs on the headset (menus, controllers, resolution at 120 Hz); quad layers in Halliday's own runtime; the Games panel's look for a Quest app and for installing, on the design canvas (installing from Games itself is built since 2026-11-15: a plus button in its header and "Install an app" where it is empty open the file browser on `.apk` files, in the panel's existing style). | A Quest app from the user's own files, played in the headset |
| 15.4 | **OpenXR for Windows apps under Wine**: an OpenXR runtime as a Windows DLL beside W14's (the bridge underneath, the registry's `ActiveRuntime`), frames from Direct3D 11 as W14 has them and from Vulkan (to find out first: whether Vulkan works at all under GameHub's Wine). Test app: a Windows OpenXR app, once its WebView2 is settled (by GameHub, or installed into its container by hand as an experiment). | A Windows OpenXR app shows its frames in Halliday |

**Estimates, from reading the sources and not from building anything:** 15.1 to 15.3, one to two
weeks to a first Quest game in the headset with the head tracked, then game by game. 15.4 is its
own piece. **Not verified:** Klepton was not built or run here; which of the user's games it
runs; the fork's macOS 26 floor on this machine.

`tools/fetch-reference.sh` clones Klepton and the fork into `reference/klepton` and
`reference/klepton-moltenvr` (reading only, as everything there).

---

## W16. The companion: Halliday on the Mac's own screen 🟡 (first version built 2026-11-16, not yet used by the user)

Asked by the user on 2026-11-15: a screen on the Mac's remaining display (the monitor, the
laptop's) for what is easier on a 2D page without the headset on: settings, tweaks, installing
apps, display adjustments.

| # | What | Done when |
|---|---|---|
| 16.1 ◐ | **The window** (`CompanionWindow.swift`): a native Mac window, dark, with a sidebar. Overview (the headset, its display's rate, the frames shown a second, the controllers and their batteries, what plays, Recenter, Passthrough), Sound and display (the master volume, interface sounds, the headset's brightness, dimming), Space (mode, panel distance, pointer speed, the toggles, the places as tiles), Apps (install `.apk` files by a dialog or by dropping them on the window; Play, Show files, Remove), Browser (identity, home page, VR page size), Tracking (the extra prediction). In view from the start on the headset, Window > Companion otherwise. Built in the Mac's own style rather than drawn on the canvas first: the window itself is the proposal. Seen in screenshots (Overview, Space, Sound). | The user sets Halliday up from it without the headset on |
| 16.2 | **The mouse between the two**: while the companion is the key window the Mac has the mouse; "Back to the headset" (and Control twice the other way) hands it over. Worn 2026-12-07: Control twice, a click in the companion and "Back to the headset" hand the mouse over and back. With Sense controllers connected, a mouse click on empty space after using a window left the cursor on the Mac's desktop and the keyboard with nobody: fixed the same day (`ControllerPointerPolicy.reclaim`, not yet worn). Not tried: ⌘Tab back to Halliday. | No stuck or lost cursor in a session that goes back and forth |
| 16.3 ◐ | **The second round** (all of it approved by the user on 2026-11-16, with the first version's look; built the same day): an app's own `settings.json` in a sheet that checks it before saving; Windows games (their state, set up, undo, open GameHub); the Mac's windows (bring into VR, send back); Performance (frames shown, GPU time a frame against the display's budget as a chart, what the frame is made of: layers, window pictures copied, passthrough, a video, a game); Controls. Seen in screenshots: Performance and Controls; the others list what is the user's and were not looked at, and none of their actions was run. | The user does each from the window once |
| 16.5 ◐ | **Desktop mode from the companion** (asked by the user, 2026-11-16): a switch in Overview, "In the headset" / "On this Mac's screen", moves the running Halliday to a window on the Mac's screen (the desktop view, the mouse looking around, as without a headset) and back, nothing closed; the headset's display is left black meanwhile. Run both ways by script on the headset's display (`--desktop-mode 5-14`): the view is paced by the Mac's screen, then by the headset's link again, and the interface is back in front after each. Not yet tried by hand: the switch itself in the companion, a game or a video running across it, the mouse's capture in the desktop window. | The user goes to the Mac's screen and back in one session |
| 16.4 ✅ | **What every button does, in VR too** (asked by the user, 2026-11-16): `ControlsGuide`, one list for both, and the Controls panel in the headset (the launcher's Controls, the / key), opening on the topic for what is going on (a game, a video). Seen in a snapshot. | Built |

## W17. Extensions: adapting Halliday to one app without changing Halliday 🟡 (built 2026-11-16, worn 2026-12-07)

**Why.** What one app alone needs (its own plugins, how its player is told what to play) doesn't
belong in Halliday's source, which names no app. Halliday gets a general way in instead:
extensions a person installs, written and kept outside this repository. The design and the authors' guide are [extensions.md](extensions.md).

| Step | What | State |
|---|---|---|
| 17.1 ✅ | **The store and the runtime**: manifest and its checks, installing from a folder or `.zip`, on/off, removing (`Extensions.swift`); one JavaScriptCore context per extension per open app with the `halliday` API, sealed (no fetch, no timers, no file system; paths kept in the app's folder; downloads only to the manifest's hosts) (`ExtensionHost.swift`); the app's folder shared with the page's `Filesystem` (`QuestAppFiles.swift`). | Checked with `--check-extension` on the example and on a real extension: answers, refusals, events, launch files, the sandbox (built 2026-11-16) |
| 17.2 ✅ | **The runner's side**: `kl_jni_appsession.c` answers the player's Java methods from a table Halliday writes from the manifest (`KL_APP_JAVA`: method, signature, answer from a fixed set), instead of names written in the patch. | Patch applies to a pristine Klepton; runner built |
| 17.3 ✅ | **The companion**: an Extensions section, the sheet that says what an extension is before installing it, the guide rendered from the bundle's copy of extensions.md, "Save the example…". `--check-extension` and `--install-extension` for authors. | Built; not yet seen by the user |
| 17.4 ◐ | **The app's code moved out**: app-specific answers that `QuestAppWeb.swift` once held now live in an extension outside the repository. | To try on the headset |
| 17.6 ✅ | **From a GitHub link** (the user, 2026-11-16): the companion's "Or from GitHub" field, a link dropped on it, and the command-line flags take `github.com/OWNER/REPO[/tree/REF[/FOLDER]]`; the archive is fetched once (`ExtensionFromGitHub.swift`, in the privacy check), then the same review sheet, with where it came from. | Fetching, a repository without an extension, a missing one and the cleanup checked against GitHub; a real extension from GitHub not yet (none published) |
| 17.5 | **Later, if wanted**: other kinds of extension (places, panels); a manage view in VR. | — |

## W18. The first public release 🟡 (agreed 2026-11-16; steps 1–4 done)

| Step | What | State |
|---|---|---|
| 18.1 ✅ | Companion "Look for the headset" and a headset plugged in later; permissions asked at launch, each explained, prompts on the Mac's screen (`Permissions.request`); the beam hidden while a video plays with its controls away | Done |
| 18.2 ✅ | Headsets as adapters (`HeadsetAdapter.swift`, PS VR2 the first) | Done, snapshot pixel-identical |
| 18.3 ✅ | Onboarding in the companion (boards 16–18), the headset's take-it-off panel; the app's own icon; the Sense controller drawn after photographs of the real one | Done, tried by the user |
| 18.4 ✅ | Night Glass refined (boards 19–20): glass, app colours, Home, the dock as two capsules, controls, notices, the video bar, Settings as a list | Done |
| 18.5 ✅ | Browser sign-in. Passkeys need Apple's restricted `com.apple.developer.web-browser.public-key-credential` (Account Holder of an organization account; Apple's browser criteria include an address field, search or bookmarks at launch; a managed capability, so a provisioning profile in the app): **deferred past the release**. Passwords: no public API fills from iCloud Keychain in another browser; the user tested it (2026-11-17): macOS's own password AutoFill already offers saved passwords in Halliday's browser, so nothing to build | Passwords work as is; passkeys after the release |
| 18.6 ◐ | Developer ID signing, hardened runtime and entitlements, notarization (the user stores the credentials), a DMG with a designed background, GitHub Releases. **Built 2026-11-16:** hardened runtime everywhere (development too), `app/Halliday.entitlements` (Apple Events only), the Quest runner with none in a release (a Quest app's player measured headless, plain / hardened / Developer ID with library validation: 2881 / 2857 / 2877 frames in 35 s), SDL3 bundled, no home-folder path in any binary (`tools/check-bundled-libs.sh`), `make release` / `dmg` / `notarize` (`tools/release.sh`, `make-dmg.sh`, `notarize.sh`). **Notarized 2026-11-16:** the profile stored, `make release notarize` accepted the app and the DMG on the first submission, both stapled, Gatekeeper: "Notarized Developer ID". **The DMG's window (2026-11-17):** board 21 approved ("Night, all space"), `tools/dmg-background.swift` + Finder through AppleScript in `tools/make-dmg.sh` (the user's choice over dmgbuild). Open: GitHub Releases (with 18.8) | Signed, notarized and stapled; the designed DMG |
| 18.7 | A clean Mac: SDL3 and MoltenVK bundled with the Quest runner, `xz`/`zstd` without Homebrew, macOS 14, versions, licences in the bundle, README screenshots and install; **the first release is 0.1.0** (the user, 2026-11-17: Info.plist, the Cargo workspace, the DLL, whose OpenVR driver version now comes from Cargo) |
|  | **Done 2026-11-17:** `xz`/`zstd` without Homebrew (`unzl` unpacks both: Zstandard by the zstd OpenZL carries, xz by Apple's Compression framework; tested against the reference tools: every xz check type, multi-block, joined zstd frames, a stream without its size, cut and damaged files refused); the bundle's licences (`tools/collect-licenses.sh`, `Contents/Resources/Licenses/`, checked by `make release`); THIRD-PARTY.md gains SDL3, the unpacker's formats and the libraries compiled in (libusb LGPL-2.1, rusb, libc, thiserror, openxr-sys). Left, by the user's choice after the release (2026-11-17): the notarized app on a fresh Mac (a first run without a headset or Homebrew) and macOS 14; the DMG goes on GitHub untested there | |
| 18.9 ✅ | The README redone (asked 2026-11-16): new screenshots of the refined interface, and pictures for what has none (extensions, the companion, onboarding, Games, Quest apps, videos, passthrough), sample data only (`--sample-home`, `--sample-games`, `--videos-folder` with made-up videos; never the companion's Apps, Windows games or Mac windows sections with the user's own); an install section from the notarized DMG | Done 2026-11-17: 13 pictures from placeholders (sample flags, made-up videos from Halliday's own places, a placeholder app's three windows for the layout), each checked; an Install section; `--sample-extensions`, `--ignore-headset`, `--videos-folder` without disks. Found while making them: the Snowfield and Deep space show a seam straight behind the viewer, where their baked picture wraps (the aurora and the nebula break): to fix |
| 18.10 ✅ | Donations: GitHub Sponsors only (the user's listing, public), `.github/FUNDING.yml` for the repo's Sponsor button, a badge and "Support Halliday" in the README; a link only, nothing in the app (no network of its own) | Done 2026-11-17 |
| 18.8 ✅ | The repository made public with one clean commit | Done 2026-11-17: Release v0.1.0 with the notarized DMG, after a check of the code, images and fixtures for personal data |

## W19. Comfort: the world locked in place through quick movements and vibration 🟡 (planned 2026-11-17; 19.1 and 19.2 built the same day)

The user, 2026-11-17: comfort is mostly latency, and what is fixed in space should stay there
through fast movements and vibration. Where things stand (W1 1.6 to 1.12): the head is predicted
in 6DoF (orientation from the 2000 Hz gyro; position as a lever about the neck turned by that
orientation, plus a pivot carried forward with a velocity from the 60 Hz SLAM poses, ~23 ms old
on arrival); the lens pass re-turns each frame with the orientation read again after the scene
is drawn (late latching, CPU side), each row for its own moment; apps' frames are re-turned every
refresh whatever their rate (asynchronous for them) and shifted for the head's place at one
assumed depth (2 m). What is not done: Halliday's own frames are not asynchronous (a slow main
thread loses the refresh); the pose is read when the lens pass is encoded, not when the GPU runs
it; **the headset's accelerometer is not used for the head** (it is for the controllers,
`PlaceFilter`); the panel's frame and line counters (in every IMU sample) are not kept running
(1.8 used them, no code kept); prediction has no measure of its own error while running; the
settings were chosen on one or two recordings. Out of reach: below the display path's floor of
about 14 ms from lens pass to panel (1.8), beam racing (no scanout control on macOS), low
persistence (the panel is full-persistence over DisplayPort), eye tracking (needs a closed
per-user calibration blob).

Every step is measured before it is kept: offline on recordings (`halliday-probe track`: error at
the time a frame is shown, shake while still) or in the log; each new behaviour has a switch to
compare on the headset. Order: what can be measured without the headset first.

| # | What | Done when |
|---|---|---|
| 19.0 | **Recordings and a test that repeats** (one session with the headset, ~30 min). There is one worn recording (`first-wear.hrec`): too little to tune on. Record, 60 s each, with `halliday-probe stream -r`: seated still; slow turns; quick nods and shakes (2 to 5 Hz); leaning and standing up (real translation); the vibration test (the handheld vibration source against the body); walking in room-scale. And a fixed comfort check, done the same way before and after each step: the test card (L) and a panel at 0.6 m, the same movements, a score of 1 to 5 for "stays put", and whether anything trails, swims or doubles. | Six recordings in `recordings/`, their notes; a baseline score |
| 19.1 ✅ | **A scorecard over every recording**: `halliday-probe score [-v NAME:KEY=VALUE,...] [--ahead MS,...] [--per-file] FILE|DIR...` prints, for each tracker variant, at each horizon (12, 24, 34 ms: predicted that far and shown then), summed over the recordings by their frames: orientation and position error at the time shown (mean, p95), shake while still and over all frames, and the fused filter's accelerometer bias. **The truth changed with it:** `evaluate_horizon` and `evaluate_with` compared with the tracker's own view of each SLAM pose, which holds back part of each correction (and, fused, is filtered): a tracker partly measured against itself. Both now use the pose as sent (`HeadTracker::slam_head_pose`); numbers before 2026-11-17 (1.6 to 1.12) were taken the old way. Without fusion, on both recordings, 24 ms ahead: 0.130° (p95 0.235), 1.28 mm (p95 3.97), still 0.64′ and 0.049 mm, over all 2.11′ and 0.203 mm. | Done |
| 19.2 ◐ | **The head's place fused with its accelerometer** (the user, 2026-11-17: "the accelerometer should have been in use for a while"; built without waiting for 19.0). The controllers' `PlaceFilter`, its numbers now a `PlaceTuning` (`CONTROLLER` unchanged, `HEAD` new), on the SLAM tracker's origin: each SLAM pose a fix of its own moment (~23 ms past), each IMU sample turned into the room's frame by the orientation the gyro carries from the newest pose (`sample_orientation`, re-anchored at every pose), gravity taken off (measured 9.80 to 9.83 m/s² at rest on both recordings: the scale is right; the bias left at the end 0.02 to 0.06 m/s²: the axes are). Up to the newest sample the filter's place; past it, the pivot along the filter's velocity less the neck's swing (ω × lever) and the lever turned by the predicted orientation, as without. No sample since the newest pose (a stalled IMU): the unfused path. On by default; `--no-head-fusion` in the app (`Headset.applyFlags`, `halliday_session_set_head_fusion`). **Measured, 24 ms ahead, on the worn recording:** position error 1.40 → 0.57 mm (p95 4.9 → 1.5), shake while still 0.058 → 0.059 mm, over all 0.35 → 0.33 mm; on both recordings 1.28 → 0.67 mm, p95 3.97 → 1.76; orientation unchanged (fusion is position only). The sweep: trusting the accelerometer or the poses more gives less error and more shake while still (the first try, `accel_noise` 0.5, `fix_noise` 1 mm: 0.59 mm, still shake 0.078); `HEAD` is `accel_noise` 1.5, `bias_walk` 0.03, `fix_noise` 3 mm, glide 0.12 s, `fused_still_speed` 0.1 m/s. Tests: a head bobbing 2 cm at 3 Hz, 24 ms ahead, 0.71 mm against 6.65; shaky poses held still; a stalled IMU; a steady glide. **Left:** the headset, the vibration test and leaning (19.0's comfort check, with and without `--no-head-fusion`); the numbers again on 19.0's recordings. | On the scorecard: position error at the time shown and shake lower in leaning, walking and vibration, no worse when still; orientation unchanged; then on the headset, the vibration test |
| 19.3 | **Settings tuned on the whole set**: `still_window_ns`, `still_turn`, `correction_smoothing_ns`, `still_speed`, and 19.2's noise figures, swept on the scorecard. | Defaults changed only where all recordings agree |
| 19.4 | **Asynchronous lens pass**: the lens pass runs every refresh on its own thread, paced by the headset's display, and turns the newest finished eye picture to the newest head; the main thread's frames feed it when they are ready, a late one costs an older picture, not a lost refresh. Debug `--slow-frames MS` (the main thread made late on purpose) to test it with `--test-headset 120`. Switch: `--no-async-lens`. | With `--slow-frames 12` the lens passes keep 120 a second and nothing judders but the scene's own motion; `[stat]` no worse with it off |
| 19.5 | **The pose read on the GPU**: the tracker's thread keeps writing the newest prediction for the drawable's moment into a shared buffer; the lens shader reads it when it runs (once per pass, both eyes alike), not when the CPU encodes it. | The `late latch:` line: the orientation's age when seen down by the encode-to-run time; no tearing between eyes |
| 19.6 | **The panel's clock kept running**: the frame and line counters of every IMU sample give when the panel really starts each frame (1.8: 1.2 ms after macOS's presented time); logged beside macOS's time, and used as the prediction's target if the two part. | A `[display] panel:` line; a change of rate or a hiccup followed within a second |
| 19.7 | **Prediction measured live**: the tracker keeps each prediction and, once the gyro has passed that moment, its error; a `[tracking]` line every 10 s (error, its part that follows the turning rate, which is a timing bias, the still shake). Log only. | The line on the headset, steady from run to run |
| 19.8 | **Self-adjusting prediction** (after 19.7's numbers are steady): a slow loop takes the timing bias out of the trim (bounded, ±3 ms, minutes not frames) and fits the neck lever to the wearer (`halliday-probe axes`, live). Switch: `--fixed-prediction`. | On the headset, the comfort check at least as good as the hand-set 0 ms; the trim settles at the same value from run to run |
| 19.9 | **Depth for apps' frames**: `XR_KHR_composition_layer_depth` in `halliday-openxr` (and the depth through the bridge), the scene shader shifting each pixel by its own depth instead of 2 m; WebXR projection layers' depth where a page gives it. Windows games through the window path stay at the assumed depth. | The vibration test in a Quest app and a 6DoF splat page: near things no longer slide |
| 19.10 | **Space warp, only if needed**: decided from the `pose to eyes` line (an app's own frame rate). Only for apps that draw at half the display's rate or less; needs their motion vectors (`XR_FB_space_warp`'s swapchain, refused today) or MetalFX's frame tools. | A decision written here, with the numbers |

| 19.11 ◐ | **A stutter every few seconds** (the user, 2026-11-17, after 19.2: "an improvement, but some stuttering from time to time, every 4 to 5 seconds"). The 600-frame line counted 2 to 27 frames left out every 5 s; a refresh lost by a late main thread was counted nowhere (only `fps=` dipped to 108 to 119). The recording shows no periodic jump of the tracking itself (the fused tracker's frame-to-frame outliers are fewer than the unfused one's). Built `FrameTrace.swift` (`[hitch]` lines, CLAUDE.md). **The first run (2026-11-18, about 5 minutes on the headset):** 190 refreshes lost to a late main thread and 212 frames left out, most of them right after a late one. The late ones came **every 0.500 s**, the frame before taking 0.1 ms (Halliday's own per-frame work is not it) and 14 to 16 ms going to other main-thread work: the companion's twice-a-second refresh, which read three folders (installed apps, extensions, places) on the main thread and bumped `tick`, re-rendering the whole SwiftUI window every time. Fixed: `refreshStatus` (memory only, values published when changed, `tick` only when `Settings.revision` moved), `rescan` off the main thread every 3 s. Second cause, still open: now and then the lens thread waits 5 to 8 ms for a drawable (bursts at 1.9, 8.5, 17.5 to 20 s in that run) and frames are left out meanwhile. **The second run (2026-11-18, with the fix):** 79 hitches in about 3 minutes, against some 400 in 5; the user: "improved substantially". Left: (a) a late main thread at x.970 s on even seconds: the companion re-rendering for its frame figures, which change with each `[stat]` line (every 2 s), at the next half-second look; fixed by not publishing at all while the headset is worn and the companion isn't the key window (`CompanionModel.isQuiet`). (b) The user: "a small but noticeable stutter when the pointer goes over UI elements, entering and leaving Home". In the log, bursts of frames left out with the lens thread waiting 5 to 8 ms for a drawable and the lens pass taking 2.5 to 4 ms of GPU (0.7 otherwise). On a hover change Halliday plays the hover sound (on the headset its sound goes out over the same DisplayPort link as the frames) and cross-fades the panel (the whole picture copied into the fade's other texture and its mipmaps rebuilt, on the scene's queue; the scene samples both pictures for 120 ms). `[hitch]` lines now list what happened in the 300 ms before them; the test: a run as usual, then one with `--mute`. **Third run (2026-11-18):** muted, the stutter at Home's edges stayed, and the user noticed it is the pointer crossing the panel's edge, not hovering a control; the log had only 16 hitches after start-up in 40 s, none at the crossings. So not a lost frame: at the edge the beam's end jumped in one frame from the air (1.6 m) to the panel, its shading switched between the air's (bright in the middle) and a surface's (only near the end), and the ring popped in or out; head-locked in the middle of the view, that read as the world stuttering. Fixed: the reach and how much it lands glide over `Motion.quick`, the shader blends by it (snapshots at rest identical to before). Next: the user's run; then the drawable waits; then 19.4 (an asynchronous lens pass makes any late frame cost an older picture turned to the head, not a jerk). | No `[hitch]` line at a regular spacing; frames left out only in a few bursts |

| 19.12 ◐ | **Panels coming into view without lost frames** (the user, 2026-11-18: lags as UI comes in and out of view; "can it be pre-rendered?"). Measured in background runs (`--ui-bench`, the slow-redraw line's breakdown): a panel's first draw took 31 to 70 ms on the main thread (Settings 70, the launcher 64, Files 58, Home 30 to 35, quick settings 31), four to eight frames; its glass background 27 to 42 ms of it for the large panels (CoreGraphics, about 9 ms a million pixels), its new SF Symbols about 1 ms each, 8 to 20 a panel; a warm whole redraw 3 to 10 ms (Home's: its seven tiles and four cards). Built: buffers and background glass on a queue of their own, symbols rendered off the main thread, the clocks of Home and the dock redrawn in their part only, local hover for the launcher. Now: first opens 10 to 16 ms, the background 0, the rest the content's first draw. Left: a panel shown again is redrawn whole (`isShown`; 5 to 7 ms, about a frame), kept because panels read live state when they draw; drawing panels off the main thread altogether (a state snapshot per panel, 23 panels) if a frame there still shows; caching drawn tiles and cards. | Opening any panel costs at most a frame |
| 19.13 | **The panel's full sharpness in the middle** (the user agreed the order 2026-11-18: after 19.12). The eye picture is an even grid of 2304 × 2304 over the lens's 105°: 14 to 15 pixels a degree in the middle, where the panel shows over 20, and 35 at 50° out, wasted. The scene is ray-cast, so rays can go in the lens's own shape (dense in the middle) and the lens pass read them back; the 3D places' mesh pass needs the even grid (or a rasterization rate map), and panels' mip choice its pixel size. | The middle of the view as sharp as the panel allows, the frame no dearer. **Built:** per-axis even in angle (`eye_tangent`), `--even-eyes` to compare; snapshot: 12 and 14 pt text in the middle legible where the even grid blurred it. The 3D places' mesh pass is still the even grid (no sharper in the middle); a rasterization rate map would match it |
| 19.14 | **Eye tracking, then foveation** (later, its own branch). Monado's `psvr2_eye.c` (BSL-1.0): the gaze stream on interface 5, endpoint 0x85, switched on by report 0x0C (subcommand 1) sent again every second; per eye a gaze point and direction, blinks, validity; a per-user calibration (`eye_calibration.bin`, from Sony's own setup) optional; camera mode 6 gives the eye cameras' pictures. First: `halliday-probe gaze`, what arrives uncalibrated; then a calibration of Halliday's own (dots to look at); then foveation on top of 19.13. Not PSVR2Toolkit's calibration (its non-commercial request). | Gaze good to a few degrees; then fewer rays where the user isn't looking |

Order: 19.0 needs the user; 19.1 to 19.3 need nothing but recordings (19.1 can start on
`first-wear.hrec`); 19.4 to 19.7 run in the simulator and with `--test-headset`; each ends in a
headset check with its switch. 19.8 waits for 19.7; 19.9 and 19.10 come last.

## Needs hardware (not covered here)

- Sense controllers (W11.E): paired, read, pointing and clicking since 2026-11-12; their place from
  the cameras works offline (E.2 in detail). Open: that place live in the app, the LED pulses in
  step, fusion with the IMU, two hands in games, haptics.
- Audio to the headset (W6 6.4), HDR output to its OLED panels, headset mode (W5 5.17), comfort
  tuning of sizes and distances, and the headset feel of everything built in the simulator.
- The first session was on 2026-11-12 ([first-hardware-session.md](first-hardware-session.md) §8:
  what worked, what was fixed). Left from it: the delay from a frame's pose to the eyes (about
  34 ms; panels don't stay locked when the headset vibrates; parked, to judge again on a quiet
  Mac), sharpness (cast the scene's rays in the lens's own shape, so the eye picture has the
  panel's density everywhere and the lens pass only corrects color; meshes of 3D places keep the
  even grid), slow redraws of the dock and Home, the reference recordings, games on the headset.
