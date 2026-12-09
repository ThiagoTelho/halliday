# CLAUDE.md

Guidance for Claude Code working in this repository.

## Documents

For people using Halliday: README.md, PRIVACY.md, THIRD-PARTY.md, LICENSE and docs/extensions.md.
For people working on it: this file, CONTRIBUTING.md (how to build, what a change needs, the
rules; the issue forms and the pull request template in .github/ ask for the same),
docs/release-checklist.md (the three gates before a release), docs/PLAN.md (architecture, milestones, hardware facts),
docs/ROADMAP.md (the workstreams: steps, measurements, decisions), docs/ui.md (the interface's
rules), docs/first-hardware-session.md, docs/upstream-issues.md, docs/COMFORT.md (the 2026-11-20
investigation of frame loss and lag: read it before any tracking, pacing or frame-loss work),
docs/research/, and the feature notes in docs/ (game-image.md, independent-compositor.md,
sense-tracking.md and the others, with their receipts in docs/validation/). Keep them current in
the same change as the code they describe. They are public: write in them, as in code and commit
messages, nothing personal of anyone working on Halliday (names, the apps, games, videos or sites
they use, their files, disks, rooms, schedules, devices' serial numbers). A machine's own working
notes go in `CLAUDE.local.md` beside this file, which is git-ignored and which Claude Code also
reads.

## What this is

Halliday: a VR platform for macOS, starting with the PlayStation VR2 on Apple Silicon. Read
[docs/PLAN.md](docs/PLAN.md) first: it holds the architecture, milestones and the known hardware facts.

## Commands

```sh
make            # build the Rust core (release) and build/Halliday.app
make run        # build and run the app (ARGS="--replay FILE" etc.)
make open       # build the .app, launch it through macOS (permissions belong to Halliday), tail its log; on the PS VR2 when it is connected, with hand tracking
make smoke      # headless: --probe and --snapshot (no window, no permissions)
make test       # the app's tests (`make app-test`: every tools/test-*.sh, through tools/run-app-tests.sh) and the cargo tests
make headset-check  # the headset path as a person uses it, before a release (tools/headset-check.sh; docs/release-checklist.md): takes the mouse and keyboard for ~15 s; QUIET=1 takes nothing (frames, a panel, recenter), REAL=1 on the connected headset
make openxr       # Halliday's OpenXR runtime and its manifest in build/openxr/ (XR_RUNTIME_JSON=…)
make openxr-check  # a client against the runtime through the real Khronos loader (reference/openxr-sdk)
make openxr-metal-check  # a Metal OpenXR session drawing into Halliday (or halliday-probe game-host), which must run; FRAMES=n
make klepton      # Quest apps: Klepton's runner (reference/klepton-moltenvr + tools/klepton-halliday.patch), the runtime, MoltenVK and ANGLE in build/quest/, then in the bundle (brew: pkgconf sdl3 vulkan-headers molten-vk)
make unzl         # OpenZL's unpacker for Quest apps' packed downloads (tools/unzl.c + reference/openzl), into build/quest/, then in the bundle
make vrclient   # Halliday's OpenVR runtime for Windows games (vrclient_x64.dll; rustup target add x86_64-pc-windows-msvc)
make vr-modules  # the Windows OpenXR runtime (windows-openxr/, LLVM-MinGW + Vulkan headers: HALLIDAY_MINGW_BIN, VULKAN_SDK), its router and the native one; not part of `make` (without it: "The Halliday OpenXR module is not included in this build")
make crossover-preview  # the app with those modules, under a development identity isolated from the updater (tools/package-crossover-preview.sh)
make windows-openxr-check windows-bridge-check crossover-check compositor-check spacewarp-check system-game-audio-check  # PR #18's CPU-only suites, by area (their test-*.sh scripts also run in `make test`)
make release    # build/release/Halliday.app: every Mach-O signed with this Mac's Developer ID, hardened, timestamped (tools/release.sh; the Quest runtime must be in the app)
make dmg        # build/release/Halliday-<version>.dmg from it, signed (tools/make-dmg.sh)
make notarize   # notarize and staple the app, make the DMG, notarize and staple it (tools/notarize.sh; keychain profile "halliday-notary", stored by the person releasing)
make appcast NOTES=FILE  # build/release/appcast.xml: Sparkle's feed for the notarized DMG, EdDSA-signed with the releaser's key, the release's notes (Markdown) embedded and its dates in UTC (tools/make-appcast.sh); check the notes first with `build/halliday --release-notes-snapshot FILE OUT.png`
make publish NOTES=FILE  # the GitHub release v<version> with the DMG and the feed (tools/publish.sh; run on main at GitHub's commit). A release: the version commit ("Halliday X": Info.plist's two strings and the three Cargo.toml) through a pull request like any change, main being protected, after docs/release-checklist.md's three gates (`make lint test smoke`, `make headset-check`, ten minutes worn); then, on main, make release notarize appcast publish NOTES=…
make lint       # privacy check (tools/check-privacy.sh) + rustfmt --check + clippy -D warnings
make fmt        # format Rust code
tools/fetch-reference.sh   # clone GAV, Monado and OpenXR-SDK into reference/ (git-ignored); builds the loader (cmake)
cd core && cargo run -p halliday-probe -- list|info|stream [-s N] [-r FILE] [-n NOTE]|camera PREFIX [--mode N] [-n FRAMES]|hands DUMP.txt [--lag MS] [--fit] [--focal PX] [--mount] [--list]|hands-pair FILE [--lost]|hands-place FILE [--no-lean] [--tune K=V,...]|axes FILE|replay FILE|track FILE|imu FILE|reset|fisheye-pairs PREFIX [-n ROUNDS]|score [-v NAME:KEY=VALUE,...] [--ahead MS,...] [--per-file] FILE|DIR...|synth FILE|game-sim [-s N]|game-host [-s N] [--eye WxH] [--hz HZ]|game-peek FILE.ppm [--overlay N|--skybox]|game-frames N DIR [--step S]
```

CI (`.github/workflows/ci.yml`, GitHub Actions, on every pull request and push to main): `make
lint`, `make`, `make test` and `make smoke` on a macOS runner, and `tools/klepton-halliday.patch`
applied to the commit of Klepton's fork it is made against (`KLEPTON_REV` in the workflow: change
it with the patch). It needs no secret and its token only reads. Rust is the version in
`rust-toolchain.toml`, here and there. Still run `make lint test smoke` before committing.

`halliday-probe` claims the headset exclusively: close GAV or Halliday first. Recordings (`.hrec`) go
in `recordings/` (git-ignored); the format is documented in `core/halliday-core/src/recording.rs`.

## Build notes

- No Xcode project and no SwiftPM: `swiftc` is called directly from the Makefile, so the Command Line
  Tools are enough. (SwiftPM in some Command Line Tools releases is broken: mismatched PackageDescription files.)
- New Swift files in `app/Sources/Halliday/` are picked up by the Makefile once git knows them
  (`git ls-files`: `git add -N FILE` before the first build).
- App icon: `app/Resources/AppIcon.icns` (committed; `CFBundleIconFile` in Info.plist) is generated by
  `tools/make-icon.sh` (needs `rsvg-convert`) from the drawings in `app/Resources/icon/`:
  `AppIcon.svg` (a dark headset on a light tile: smoked glass with a blue aurora along its lower
  edge, four tracking cameras, a status light) and `AppIcon-small.svg`, simplified for 16 and
  32 px. Change the SVGs, never the `.icns`. It holds one look: following macOS's dark, clear and
  tinted icon styles would need a layered Icon Composer document compiled with Xcode's `actool`.
- Signing: `tools/create-signing-identity.sh` makes a local self-signed "Halliday Dev" identity; the
  Makefile signs with it when present (ad-hoc otherwise), always with the hardened runtime, so
  development runs behave as a release does: `app/Halliday.entitlements` (Apple Events, for the
  Music panel, only) and, for the Quest runner, `app/QuestRunner-dev.entitlements` (unsigned
  executable memory: Klepton loads an app's ARM64 libraries itself, relocating them before making
  them executable, and without it macOS kills the runner as the app starts, status 9 and
  "CODE SIGNING: … rejecting invalid page" in the system log, as 0.1.2 did with every app; and
  library validation off: the local identity has no Team ID). A release (`make release`) signs
  every Mach-O again with the Developer ID found in the keychain (never named in the repo),
  hardened and timestamped; the runner then gets `app/QuestRunner.entitlements` (unsigned
  executable memory only). `make quest-libs` (part of `make klepton`, and of every
  `make` once the runner is there: beside a runtime older than the app's side of the bridge an
  app plays but never shows) puts the current OpenXR runtime and SDL3 beside the runner (`@executable_path`) and names the libraries `@rpath`;
  `tools/collect-licenses.sh` (the app rule) puts the licence of everything the bundle carries in
  `Contents/Resources/Licenses/` (libusb's LGPL, the crates', Klepton's, SDL3's, MoltenVK's,
  OpenZL's, Zstandard's, LZ4's; `make release` refuses a bundle without them; keep it and
  THIRD-PARTY.md in step when the bundle gains something). `tools/check-bundled-libs.sh FOLDER` fails on a library loaded from outside the bundle or the
  builder's home folder in any binary's strings (the Makefile's `REMAP`: rustc's
  `--remap-path-prefix` and the C compiler's `-ffile-prefix-map` write it as `~`; keep every core
  cargo call behind it, but not the Windows DLL's, whose rustflags it would replace). The DMG's
  window is board 21 ("Night, all space"): `tools/dmg-background.swift` draws its picture (1× and 2×
  in one TIFF; the Milky Way's band under Finder's names, which Finder writes black or white,
  measured 4.9 and 4.3 : 1), and `tools/make-dmg.sh` has Finder lay out a read-write image through
  AppleScript (macOS asks once to let the terminal control Finder; the disk's custom-icon flag is
  set after Finder saves, which clears it), then converts it to ULFO and signs it. Without it, every build loses the Screen
  Recording/Accessibility permissions. Test window capture/input through `make open` (the .app), not
  the bare binary, so permissions belong to Halliday.
- Sparkle (`tools/fetch-sparkle.sh`, pinned version and checksum, into `reference/sparkle/`; the
  Makefile fetches it when missing): the app links it (`-F reference/sparkle`, rpaths to the
  bundle's `Frameworks` and, for `build/halliday` alone, `reference/sparkle`), the bundle carries
  it without its XPC services (not sandboxed), signed inside out (Autoupdate, Updater.app, the
  framework), as `tools/release.sh` does with the Developer ID. Versions: Sparkle compares
  `CFBundleVersion`; keep it equal to `CFBundleShortVersionString` and raise both every release.
- The Swift app imports the Rust core as module `CHallidayCore` (`app/Sources/CHallidayCore/module.modulemap`
  points at `core/halliday-core/include/halliday_core.h`). Every `extern "C"` function in
  `core/halliday-core/src/ffi.rs` must be declared in that header; a unit test checks the names.

## Core layout

- `psvr2/protocol.rs`: pure packet parsers and encoders (unit tested). Raw axes are kept as sent;
  `tracking_*`/`*_rad_s` helpers apply Monado's axis mapping.
- `psvr2/usb.rs` (feature `usb`, on by default): rusb with vendored libusb, so no Homebrew libusb is
  needed. Follows GAV's sequence: full-speed check, claim interface 7 + alt 1, claim interface 3. One libusb
  context for the whole process (`usb.rs` `context()`), never ended: ending one as the headset left
  crashed the app in libusb's `usbi_hotplug_exit`.
- `psvr2/distortion.rs`: lens/chromatic correction ported from Monado, plus FOV and a GPU mesh.
  `distortion_lut.rs` and `tests/fixtures/psvr2_distortion_reference.txt` are generated by
  `tools/port-psvr2-distortion.py` (needs `reference/monado`); don't edit them by hand.
- `psvr2/camera.rs`: the tracking cameras' frames (header, pixels); `usb.rs` `set_camera_mode` /
  `read_camera`; `tracking/blobs.rs`: the bright spots of a picture (the controllers' LEDs).
  `halliday-probe camera PREFIX` saves frames, `halliday-probe blobs FILE.pgm` lists the spots.
  In the app the session reads the cameras itself (`session.rs` `cameras`, a thread beside the
  status and SLAM readers, with a worker finding the spots; only each view's spots are kept;
  mode 3 gives the bottom pair as views 0 and 1 and the two top cameras as 2 and 3):
  `Headset.setCamera` / `cameraView`,
  and `--cameras MODE [--camera-threshold N] [--leds [CYCLE_MS]]` to switch them on with a log
  line a second (`AppDelegate.updateCameras`); `--camera-dump FILE` also writes every exposure's
  spots, the head's pose at the exposure and each controller's orientation, for
  `halliday-probe hands`. Since 2026-12-07 the same file also holds every controller report as it
  arrived (`report`), every fix the live tracker made (`fix`) and every hand pose given to a
  game with the moment it was for (`pose`): `HandCapture.swift`, the lines' layout in its
  header. A capture of real play is the benchmark for the controllers' tracking: how often a
  hand is found by where it is in view, how long losses last, and how far a predicted pose was
  from where the cameras then saw the hand. `halliday-probe hands` does not read the fisheye
  mode's captures yet. Before a capture, see `[sense] … connected` in the log: controllers
  left lying go to sleep. An exposure's host time takes the wrap of the headset's 32-bit clock
  nearest to now.
- Controllers seen by the cameras (ROADMAP W11 "E.2 in detail": the numbers, the captures, what is next): `tracking/leds.rs` (where the LEDs
  sit on a Sense controller, in its IMU's frame; Monado's numbers), `tracking/stereo.rs` (the two
  bottom cameras in mode 1 as a rectified pair, `PSVR2_BOTTOM`: focal length, centres, baseline
  and pitch, fitted from the user's captures, not read from the headset, the focal length good to
  about 3 %; the camera's frame is the left camera's, x right, y down, z forward) and
  `tracking/hands.rs` (`HandTracker::update`, or `update_with` for the top cameras' pictures too
  (`PSVR2_TOP` in `stereo.rs`: each a `Camera` of its own looking 58° out to its side, used
  alone, not as a pair): a controller's place in the camera's frame and the
  corrections to its IMU's heading and lean, from one exposure's spots and its orientation;
  `calibrate`: the fit that gave `PSVR2_BOTTOM`; `camera_place`: where the cameras sit on the
  headset, from a controller lying still while the head moves, which gave `PSVR2_BOTTOM_PLACE`
  (`StereoPair::in_head` takes a place to the head's frame, good to about a centimeter); `parse_dump` / `at_exposure`: the
  text `--camera-dump` writes, which holds the head's pose at each exposure and each controller
  report's time). `halliday-probe hands DUMP.txt [--lag MS] [--fit] [--focal PX] [--mount] [--list]` runs them
  over a capture (`recordings/cameras/`, git-ignored; `tests/fixtures/sense_spots_1s.txt` is one
  second of the first: spots and orientations, no picture). In the app on the headset (on by default
  since 2026-11-12, `--no-hands` for without; camera mode 0x10, the bottom fisheyes, since 2026-11-13
  (`--narrow-cameras`: mode 3, all four cameras cropped): `AppDelegate.trackHands`, through
  `halliday_hand_open` / `_update`; the saber leaves
  from the hand that points while the cameras saw it within the last second; a `[hands]` log
  line a second). With it the LEDs' pulses are kept in step with the cameras
  (`AppDelegate.syncLEDs`: each controller's clock followed against the host's, its pulses put
  2.3 ms after each exposure's time, sent again ten times a second through
  `SenseControllers.syncLEDs` on a queue of its own; `--led-offset MS`, `--led-sweep` to find the
  offset again, `--led-free` for unsynced pulses). A place is carried forward along its velocity
  when drawn and through short losses, and eased (`handPlace`); the heading the cameras see is
  the pointer's (`seenHeading`, with the user's PS calibration as `headingOffset`). Since
  2026-11-16 a place is fused with the controller's accelerometer (`tracking/place.rs`,
  `PlaceFilter`: a Kalman filter per axis over place, velocity and the accelerometer's bias; it
  stays at the newest fix's time and carries a copy through the samples since, to any moment
  asked for; held in `sense.rs`'s `Controller`, which feeds it every report's acceleration in
  the room's frame once the cameras gave the room's yaw; `halliday_sense_place_fix` / `_place` /
  `_room_yaw`): `handPlace` asks it for the moment the frame is seen. Through a loss the
  accelerometer carries the place for a quarter of a second, then the velocity dies away; a
  large correction is glided over. `--no-hand-fusion` for the fixes alone, carried along their
  velocity and eased, as before. In its simulation (a swinging hand, fixes 35 ms late): 3 mm
  where the old way gave 44, and 16 mm at worst through a 200 ms loss where it gave 314. Since 2026-11-13: a settled heading doesn't jump more than 25° on fewer
  than 12 sightings, and a lost controller's search tries ±30° around it for its first 3 s
  (`HEADING_JUMP`, `RESCAN_AFTER`: four LEDs a picture fitted the ring turned 90 to 160°, 5 to
  16 % of all fixes worn); the lean the solver finds (`HallidayHandFix.tilt`) turns the pointer
  too (`AppDelegate.seenLean`), not only the heading.
- Controllers in play (ROADMAP W11 "E.2 in detail", "In play"; the first priority since
  2026-12-07): the benchmark is a capture of real play replayed by `halliday-probe hands-pair
  FILE [--lost] [--gravity] [--feed PART] [--list] [--sightings FILE] [--alignment X,Y,Z] [--bottom-only]`
  through `PairedHandTracker`: how often each hand is found, each loss's length, jumps. Each exposure is fitted by its own
  picture's size (`picture_geometry`, since 2026-12-08: a capture in which passthrough went on
  and off was replayed in one geometry, both hands "lost" for as long as the other mode lasted). Run it
  on every capture in `recordings/cameras/play-*.txt` before and after any change to the solver,
  and keep a change only when several captures gain: the found rate moves by a few points on
  tiny changes. `--lost` says for every exposure without a fix why (`Why` in `hand_pair.rs`)
  and how many spots each camera holds that the other hand did not use. Camera mode 4
  (`--four-cameras`): all four cameras' whole fisheyes at half size (`MODE4_SCALE`,
  `PSVR2_TOP_FISHEYE`), the headset's own tracking mode, not the default (no passthrough
  picture in it). In the solver: `MANY_SIGHTINGS` (12 LEDs may leave `MAX_RMS_MANY` 4 px over,
  `SCAN_RMS_MANY` 2.4 in a search; fewer LEDs stay at 2 and 1.15: wider there took wrong
  fits), `PAIR_ROWS` 3 px, `LEAN_FEEDBACK` (three tenths of each fix's lean go into the
  orientation the next exposures are fitted from; a fix reports the whole correction, so the
  app is unchanged), and of two unconfirmed fits wanting the same LEDs the strong one goes on.
  Between reports: `sense.rs` follows the curve through three reports (`curve_turn`), and the
  cameras' correction is taken whole when large (`CameraOrientationCorrection`); both behind
  `Settings.senseMotionCompensation` ("Controller motion compensation", on; for a link that
  reports often enough not to need it). macOS holds two controllers at 15 ms a report, and no
  call from an app changes that. Where a hand is told to be: `halliday-probe hands-place FILE
  [--no-lean] [--tune KEY=VALUE,...]` runs a capture's `PlaceFilter` again and measures every
  pose given to the game against where the cameras then saw the hand (by the fix's age; and
  how a hand held still trembles): run it on every capture before and after a change to
  `place.rs` or to what feeds it. A pose is carried about 95 ms past its newest fix; the
  accelerometer goes into the room through the cameras' heading and lean
  (`sense.rs` `room_acceleration`, `halliday_sense_room_lean`, since 2026-12-08), and is
  trusted less the harder the hand accelerates (`PlaceTuning::accel_noise_moving`). The passthrough's lens numbers (`HeadsetAdapter.swift`) are
  checked against the core's by `tools/test-passthrough-lens.sh`.
- The bottom cameras' whole field (camera mode 0x10, the default since 2026-11-13; `--narrow-cameras`
  for mode 3's four crops; ROADMAP W11 E.2): modes 1 and 3 send rectified crops of 82°; mode 0x10 sends the two bottom cameras' raw
  fisheye pictures (BC4, `camera::decode_bc4`, about 1000 × 1016 each, one above the other),
  some 170° across together. Their lenses are `stereo.rs` `PSVR2_BOTTOM_FISHEYE` (a `Camera`
  with `fisheye` set: Kannala-Brandt, fitted with `halliday-probe fisheye-pairs` from the same
  still room in modes 1 and 0x10); `HandTracker::set_bottom_fisheyes` (`halliday_hand_set_fisheyes`)
  fits spots in the fisheyes' own pixels and pairs them on the rectified pair's rows. The session
  decodes kind 11 for the spots and keeps the compressed picture for passthrough
  (`HallidayCameraView.format` 1), which the GPU reads as `.bc4_rUnorm`; `see_through_fisheyes`
  in the shader takes each eye through its own side's fisheye (`Renderer.fisheyes` repeats the
  lens numbers: keep in step) with the headset's tone curve fitted the same night. No top cameras
  in that mode. Never scan the headset's GET reports: 0x80 hung it until it was unplugged.
- `tracking/`: VTS clock sync, head tracker (SLAM + gyro prediction; the position is carried
  forward through a pivot at the neck, `NECK_LEVER`; steadiness: a SLAM pose's correction is
  taken gradually, the velocity trusted less when slow, the gyro averaged longer while the head
  is still: `TrackerConfig`'s `correction_smoothing_ns`, `still_speed`, `still_window_ns`,
  `still_turn`, chosen with `halliday-probe track`, which prints the view's shake for a table
  of settings: change them only with those numbers in hand), replay evaluation (`halliday-probe track FILE`
  also prints the error at the time a frame is shown; `halliday-probe axes FILE` fits the SLAM
  position's axes to a head turning about the neck). Since 2026-11-17 the position is fused with
  the headset's accelerometer (ROADMAP W19.2, `TrackerConfig::fuse_accelerometer`, on): the
  controllers' `PlaceFilter` with `PlaceTuning::HEAD`, the SLAM poses as fixes of their own
  moment, each IMU sample turned into the room's frame by the gyro-carried orientation
  (`sample_orientation`) with gravity taken off, up to the newest sample; past it the neck's
  lever as before; with no sample since the newest pose (a stalled IMU) the unfused path.
  `--no-head-fusion` in the app to compare. `halliday-probe score FILE|DIR` is the scorecard
  (W19.1): tracker variants (`-v NAME:fusion=0,fix_noise=0.002,…`, the keys in
  `tracker_variant`) over every recording at once, error at the time shown and shake; its
  truth, and `evaluate_horizon`'s, is the raw SLAM pose (`HeadTracker::slam_head_pose`), never
  the tracker's own smoothed view. Only `recordings/first-wear.hrec` is worn (`calm-turns.hrec`
  lay on its side).
- `session.rs`: USB (auto-reconnect) or replay source + tracker, thread-safe; `ffi.rs` exposes it as
  `HallidaySession`, wrapped in Swift by `app/Sources/Halliday/Headset.swift`. Host time everywhere is
  `CLOCK_UPTIME_RAW` ns (`time.rs`), the clock of `CACurrentMediaTime()` and display links.
- `video.rs`: VR video format detection (GAV's rules), exposed as `halliday_video_detect`.
- Games under Wine (ROADMAP W14): `halliday-bridge` (no_std) is the shared file's layout, used by
  both sides; `game_bridge.rs` is Halliday's side (`GameBridge`, exposed as `halliday_bridge_*`) and
  a native game side (`GameSide`, for tests and `halliday-probe game-sim`). `halliday-vrclient` is
  the Windows DLL games load: its own workspace, `no_std`, built for x86_64-pc-windows-msvc with
  rust-lld (`.cargo/config.toml`), imports through `raw-dylib`, and provides `memcpy`, `__chkstk`
  and `_fltused` itself. Its interfaces are in `src/iface/` (one module per interface, methods named
  in snake case after Valve's); `src/iface/tables.rs` is generated by `tools/gen-openvr-tables.py`
  from `openvr.h` at tags v1.0.10, v1.0.12, v1.4.18 and v1.7.15 (`reference/openvr`): every version's C++
  table and its C function table (`FnTable:…`, Unity's SteamVR plugin uses those), with a method
  not yet written as a stand-in that logs its first call (a stand-in writes none of the game's out
  pointers: Unreal sized a texture from `IVRExtendedDisplay::GetWindowBounds` left unanswered).
  Add a method by writing the Rust function
  and rerunning the script (`--check` tells whether the file is current); a method returning a
  struct by value takes the result pointer right after `this`. Every method logs its first call to
  `OpenVR/vrclient.log`, which appends (Unity loads the runtime several times; Halliday deletes the
  log when it starts). `input.rs` is SteamVR Input (`IVRInput_007`: the action manifest and Vive
  bindings, read with `json.rs`, answered from the emulated wands). `overlay.rs` is `IVROverlay`
  (016, 018, 020: overlays into the bridge, pictures from D3D11 or GL textures, raw pixels or a file
  through `wine_get_unix_file_name`; an overlay that takes the mouse gets focus, move, button and
  scroll events from Halliday's `Pointer` in the bridge, v6, at `PollNextOverlayEvent`, and
  `ComputeOverlayIntersection` uses `halliday-bridge` `math::overlay_hit` with the heights Halliday
  publishes). `scene.rs` is the rest of what a compositor does: the
  heartbeat thread, fades, the grid, the skybox (a cube's faces made equirectangular), Halliday's
  requests as events (`VREvent_Quit`, dashboard and input focus), frame timing
  (`GetFrameTiming`) and pose prediction (two display frames ahead). Pacing (`d3d11.rs`, end of
  file): a D3D11 frame's last submit ends an event query, and the next `WaitGetPoses` waits for it
  (at most three display frames), as SteamVR does, so a game can't queue frames drawn from old
  poses; `HALLIDAY_GPU_WAIT=0` in the game's environment turns it off; the log's `pacing:` line
  every 600 frames. The bridge's pictures are
  RGBA, top-down, premultiplied (`halliday-bridge/src/picture.rs`, tested on the Mac, as is
  `math.rs`: the DLL has no `std`). The DLL pins itself before starting threads (Unity loads and
  unloads it several times: a thread left in an unloaded DLL crashed the Unity game), and a read from a
  thread other than the one that submits switches on D3D11's multithread protection. `glfix.rs`: macOS has no OpenGL 3.2+ compatibility contexts, so at
  VR_Init the DLL redirects the game's `wglGetProcAddress` import and turns such a request into a
  core one (the OpenGL game needs it), and then translates the game's shaders at `glShaderSource`
  (`halliday-bridge/src/glsl.rs`, tested on the Mac); compile and link failures are logged with
  their source. `halliday-probe game-peek FILE.ppm` saves the newest frame a game sent. `gl.rs` and `d3d11.rs` start
  each eye's GPU copy (pixel buffer / staging texture, two per eye) and map it a frame later; the
  runtime's copy threads (`runtime.rs`: `worker` and three `helper`s, a stripe of rows each) copy the rows into the bridge and the worker publishes, and
  the game's thread unmaps a frame after (`settle_job`). D3D11 works on GPTK; `crt.rs` holds the C runtime
  pieces (`memcpy` is `rep movsb`), shared with `vrtest` (`make vrtest`: a stand-in D3D11 game);
  the runtime logs the copy time every 600 frames. That copy is now the fallback: `present.rs`
  (W14.9, docs/research/zero-copy-frames.md) sends frames through a window instead when Halliday
  can capture one (bridge v5: `present_enabled`, `present_origin`): a borderless window
  "Halliday frames <pid>" on Halliday's display for game frames, both eyes side by side below an
  8-row band holding the frame's number (`halliday-bridge` `fill_band`/`read_band`), the frame's
  pose under that number in `present_frames`. Direct3D 11: a swap chain on the game's own device
  (GPU copies, `Present`); OpenGL: a context sharing the game's (`glfix::context_like_the_games`)
  on the runtime's own thread (`gl_thread`: Apple's OpenGL makes a context reading a texture
  another drew wait for that GPU work, about 7 ms for the OpenGL game), which blits and swaps.
  `submit` asks `present::route` at each frame's first eye: copies only (`Bridge`), the window
  and copies while it starts (`Both`, until Halliday's `present_seen` shows it captured one), the
  window only (`Window`); back to both when Halliday stops seeing frames, copies for good after
  10 s unseen or any failure (the log says why). `halliday-probe game-host` plays Halliday's side of the bridge
  without the app (a still head and controllers), so runtime tests don't open Halliday's window;
  the Unity game doesn't get past its loading screen with it. Debug a game outside GameHub with GameHub's own Wine and its
  sandbox (`arch -x86_64 env DYLD_INSERT_LIBRARIES=…/libsandboxfs.dylib SANDBOXFS_LAYER_MANIFEST=…
  WINEPREFIX=… WINEDEBUG=+debugstr,+wgl wine "C:\…\Game.exe"`; the values are in GameHub's
  launch log, `com.gamemac.www/wine-engine/wine-logs/`).
- Which cameras (2026-12-08, `CameraModePolicy.swift`, `tools/test-camera-mode-policy.sh`): the
  headset has no mode with both a picture for passthrough and the top cameras (Monado's list
  ends at 0x10; modes 0x11 to 0x21, 0x30, 0x40, 0x80 and 0x100 send nothing), so the mode
  follows the need: mode 4 (all four cameras at half size) while passthrough is off, mode 0x10
  (the bottom pair's whole pictures) while it is on; `AppDelegate.updateCameras` asks again
  when `cameraModeWanted` changes. `--four-cameras` / `--two-cameras` hold one mode for
  comparing. The tracker's geometry is read from each exposure's own picture size
  (`CameraModePolicy.geometry`), never from the mode asked for: the old mode's pictures still
  arrive around a change. Measured worn with arms overhead, wide and behind the shoulders
  (`recordings/cameras/wide-*.txt`): found 75 and 78 % with four cameras, 62 and 54 % with
  two, losses over a second 4 against 23; in a frontal fast song four cameras are level on
  found rate and a little coarser (pose error 1.0 cm median against 0.7; the bottom lens model
  at half size was refitted and is right, the loss is the 512 x 508 pictures). Where this file
  says mode 0x10 is the default, that is now the default with passthrough on. The switch
  was worn the same day (instant, as the wearer saw it). In mode 4 an exposure's top pictures
  arrive a few milliseconds after its bottom ones: `trackHands` waits for them up to 12 ms
  (`CameraModePolicy.ready`); solved at once, nine exposures in ten went without their top
  cameras (live 67 and 69 % found where the replay found 75 and 78). Worn the same day: live 91
  and 96 % found in wide motion, the replay of the same capture 92 and 96, poses about 8 ms
  older for it (1.0 cm median from where the hand then was). `HALLIDAY_CAMERA_PICTURES=FOLDER`
  in the app's environment saves one exposure in twenty of mode 4's pictures (they show the
  room: a folder under `recordings/`), for work on the spots' middles. Done 2026-12-08 from saved pictures (`halliday-probe spot-middles FOLDER`): in mode 4 an LED is a few saturated pixels, so its middle sat on whole and half pixels; its dim fringe, one pixel around, is now taken into the middle (`BlobOptions::halo`, mode 4 only). The two bottom cameras then disagree on a spot's row by 0.43 px (half of pairs; in mode 0x10's pixels) where they did by 0.96 for spots of 1 to 3 pixels, 0.43 against 0.82 for 4 to 8, 0.45 against 0.59 for larger; a fringe of two pixels, or a higher floor, was no better. Worn the same day: the live spots equal the same exposures' saved pictures run through the probe; with the controllers held near (spots of 14 pixels, their middles moved 0.13 px) the solver's fit is the same either way, 0.65 px on the same exposures: what is gained is on the small spots of a hand at arm's length, measured in play the same day (a capture with its pictures, the same exposures' spots found both ways): the solver's fit 0.38 px where it was 0.46 (median; better on 65 % of exposures), 0.32 against 0.40 for a hand beyond 70 cm, the same within 50 cm; the hand's place moves by a millimeter or so.
- The controllers' own Bluetooth adapter (optional; docs/sense-adapter.md: read it before
  touching any of this; 2026-12-08): macOS holds two controllers at a report every 15 ms, so
  Halliday drives a USB Bluetooth adapter macOS has no driver for (Realtek RTL8761B) with a
  Bluetooth host of its own, `core/halliday-core/src/adapter/` (`hci.rs`, `realtek.rs` the
  firmware load, `host.rs` the host as a state machine with no I/O, tested against a stand-in
  adapter in `host_tests.rs`, `usb.rs` the threads; `halliday_adapter_*`), about 400 reports a
  second from each of two controllers (with 24 ms holes in stretches, cause unknown: the
  firmware refuses a shorter poll interval, docs/sense-adapter.md "Open"; `halliday-probe adapter`
  needs `--keys` with the app's pairings file to connect the app's controllers). In the app: `SenseAdapter.swift`, `SenseLink.swift`
  (pure: the LED offset per link, 0.8 ms on the adapter against 2.3; when the adapter is taken
  and let go; `tools/test-sense-link.sh`), and `SenseControllers` looks for it every 2 s. With
  no adapter nothing of it runs: the Mac's Bluetooth path must stay as it is. Firmware:
  `tools/fetch-adapter-firmware.sh` (pinned, never committed), in the bundle with its licence.
  Keys in Application Support/Halliday/Controllers/adapter-pairings.txt; never log an address
  or a key. `halliday-probe adapter [--pair] [--watch]` runs the host alone (`--watch`: follows it plugged in and pulled out, as the app does) (`HALLIDAY_ADAPTER_TRACE=1`).
  The companion's Controllers section (2026-12-08, `ControllersPane`; `--companion-controllers-snapshot
  OUT.png [absent|unsupported|ready|pairing|failed]`, in `make smoke`) shows each controller's link,
  whether Halliday recognizes the adapter plugged in (`halliday_adapter_look`: none, known, or a
  Bluetooth adapter it can't drive, by USB class), what to buy (`SenseAdapterGuide`: the TP-Link
  UB500, Realtek's RTL8761B only; optional, said first) and pairs and forgets controllers (`SenseAdapterSummary`,
  `setAdapterPairing`, 60 s; both controllers paired through it on the hardware 2026-12-08, and the adapter pulled out and plugged in again with Halliday open: let go, taken again, both controllers back by themselves; macOS took some seconds to show the replugged adapter, which the log's `USB shows` line tells). After changing the core, check the fix is in
  the app's binary before a hardware test (`strings -a build/halliday | grep …`): a build once
  left the app linked against the old library, and on 2026-12-08 a session ran a bundle whose binary
  predated the core's change though `make` had run after it (`make lint test` between them): run `make`
  last, and where no string tells, see the change's effect in the first seconds of the capture.
- `sense.rs`: the PS VR2 Sense controllers (ported from Monado's `pssense`): input reports over
  Bluetooth or USB (CRC checked), the IMU calibration, and an orientation per controller (gyro,
  the accelerometer holding "up", a gyro bias learned at rest); exposed as `halliday_sense_*`. The
  app reads the HID reports (`SenseControllers.swift`, IOKit, the devices seized: shared, macOS
  opened its Games app at every PS press) and feeds them in. The tests use reports captured from
  the user's controllers. `halliday --sense-probe [SECONDS]` prints what they send, no window;
  with `--leds 1 [--led-cycle-ms MS]` it also makes their tracking LEDs pulse (`led_report`:
  the first thing Halliday sends to a controller; "all on", phase 6, lights nothing). Camera
  frames saved by `halliday-probe camera` show the user and their room: they stay in the
  scratchpad and are never published or committed.
- PR #18's controller tracking (docs/sense-tracking.md, paired-controller-tracking.md,
  paired-controller-reacquisition.md, controller-exposure-orientation.md,
  sense-led-feedback-and-touch.md, controller-pose-frames.md, controller-alignment.md): both
  controllers are fitted to one exposure's spots together (`tracking/hand_pair.rs`,
  `hand_pair_ffi.rs`; a weak fit can no longer take the other controller's LEDs), a lost one is
  confirmed on a second exposure before it jumps, each controller's orientation is taken at the
  exposure's own time from a history of its device clock (`sense_orientation_history.rs`,
  `SensePoseTimeline`), the camera work is a serial worker solving every exposure in order (the newest two may wait; an exposure that waited for a controller's report is no longer dropped for the one after it: `HandExposureStaging.ready` gives the oldest first, since 2026-12-08)
  (`HandTrackingWorker`), optional per-device camera profiles (`CameraTrackingProfiles`; generic
  geometry by default). Output to a controller is serialized and keeps the LEDs' programmed
  timing through vibration (`sense_output.rs`, `SenseOutputPolicy`, `SenseLEDProgramming`,
  `SenseLEDSynchronizer` with feedback from what the cameras see); the capacitive contacts are read
  (`GameControllerTouch`); calibration reads are retried off the input thread
  (`SenseCalibration`). In games the aim is the documented Sense mounting (49.87° about local X,
  `SenseAimDefaults`), separate from the menu pointer; OpenXR's grip and aim are resolved apart
  from a declared source frame (`GameControllerPoseFrame`, bridge `controller_frames.rs`). A PS
  tap no longer calibrates the tilt (holding it still recenters). The head pose carries a tracking
  generation (docs/coherent-head-tracking-generation.md) that a recenter or relocalization bumps.
- Windows OpenXR (PR #18, `windows-openxr/`, docs/host-launch-and-routing.md and the folder's
  README): a source-built x64 OpenXR runtime for games under Wine/CrossOver (D3D11, D3D12, Vulkan
  1/2; C++17, LLVM-MinGW, Khronos headers 1.1.58 vendored in `include/`), on the same v6 bridge
  with versioned additions in `halliday-bridge` (projection, frame timing, haptics, producer
  leases, focus, motion, panels), paired GPU readback (`readback_batch.h`), and a router DLL
  (`windows-openxr/router/`) that sends a process to Halliday or to its previous runtime.
  `make vr-modules` builds it; the app installs it per bottle (`WindowsOpenXRSupport`,
  `WindowsRuntimeFiles`). The native macOS runtime gained Metal and Vulkan 1/2 frontends
  (`core/halliday-openxr/src/vulkan.cpp`, docs/native-runtime.md; `NativeOpenXRSupport`).
- OpenXR on the Mac (ROADMAP W15): `core/halliday-openxr` is the runtime an application loads
  (`libhalliday_openxr.dylib`; through the Khronos loader with `XR_RUNTIME_JSON`, or opened
  directly as Klepton's fork does). `lib.rs`: negotiation, instance, system, views; `session.rs`
  (macOS): sessions, spaces, `XR_KHR_metal_enable` swapchains, the frame loop, actions (answered
  from the bridge's controllers under a Touch controller's names: `Part`, `reading`; grip and
  aim are one pose, no haptics yet; a frame goes to Halliday with the head its layer's views
  are of, `drawn_for`, found among the heads given at the last waits: never the newest head,
  an engine has waited for its next frame by the time it ends one, and Klepton's client
  submits the pose its app really drew with); `metal.m` (compiled by `build.rs`): the textures and reading one back. It is the native
  game side of the games' bridge (`GameSide::open_as`, `poll_frame`, `submit_as`), so Halliday
  shows an OpenXR application as it shows a game, and the app has no OpenXR code of its own.
  `HALLIDAY_BRIDGE` names another bridge file. Klepton's fork (`reference/klepton-moltenvr`,
  with `tools/klepton-halliday.patch` applied) loads it when `KL_OPENXR_RUNTIME` names the
  library: `make -f Makefile.moltenvr CC='xcrun clang' MVK_INC=-I/opt/homebrew/include
  build/<name>-moltenvr-shared` (its shared-library target) in its `source/`, run from a folder holding the unpacked APK
  (the fork's `launcher/library.py` shows the layout and the `KL_*` settings). Test without the app: `halliday-probe game-host`
  (with `HALLIDAY_BRIDGE=FILE` for both sides, beside a running Halliday without touching it),
  then `make openxr-metal-check`, then `halliday-probe game-peek FILE.ppm`.
- Quest apps (ROADMAP W15.3): `apk.rs` reads an APK's binary `AndroidManifest.xml`
  (`halliday_apk_manifest`; `halliday-probe apk FILE [--xml]`). In the app, `QuestApps.swift`
  installs an APK into Application Support/Halliday/Quest/<package>/ (`payload`, `app.apk`,
  `userdata`, `app.json`, `latest.log` of the last run), lists them and starts Klepton's runner
  on one (`Resources/quest/`, from `make klepton`; without it Play says so). They show in Games
  (`GameEntry.quest`), an `.apk` opened in Files installs, Games' plus button (and its empty
  state's "Install an app") opens the file browser on folders and `.apk` files only
  (`FileBrowser.Mode.apps`, starting in Downloads) and comes back to Games, and `halliday --install-apk FILE` /
  `--quest-apps` / `--play-quest PACKAGE` do the same from a terminal.
  `QuestApps.install` takes an `.apk`, an app's data file (`.obb`, named
  `main|patch.<versionCode>.<package>.obb`, for an app already installed), a `.zip` or `.xapk`
  holding an APK (its names checked from the archive's own directory, `zipNames`, before
  anything is unpacked: no absolute or `..` path), or a folder holding one. Data files
  (`findData`: `*.<package>.obb` beside the APK, and the whole of a `<package>/` or
  `Android/obb/<package>/` folder there) are copied (cloned on the same disk) into
  `userdata/Android/obb/<package>/`, where Android keeps them (the runner's `/sdcard` is
  `userdata`); a newer `main` replaces the old one. Before each run `prepareData` links them into
  `userdata/obb`, which is what Klepton answers for `Context.getObbDir()` (Unity), and an Unreal
  app gets `KL_GUEST_OBB=Android/obb/<package>`. An Unreal app whose manifest says its content
  is outside the package (`bPackageDataInsideApk` false) and has none is flagged (`needsData`:
  the companion's row, a notice at Play); Unity has no such marker. Installs run one at a time,
  APKs before data files (`AppDelegate.installQuestApp`: files dropped together arrive one by
  one). To try installs without touching the real folder: `CFFIXED_USER_HOME=DIR halliday
  --install-apk FILE` (the runner's bridge still follows `HOME`). The runner is a child
  process, ended with Halliday. Klepton's settings (`KL_*`) are set in `QuestApps.launch`.
  `launch` also sets what Klepton's own launcher sets for every app (its
  `launcher/shared-runtime.json` and `runtime_policy.py`; since 2026-12-02): no watchdog
  (`KL_ALARM=0`), the rendered cone mapped onto the display's (`KL_MOLTENVR_NATIVE_CONE`: Unity's
  OculusXR plugin is told both eyes' union), `KL_MOLTENVR_RECENTER_WATCH`, video inside apps
  (`KL_VK_VIDEO_IMPORT`, `KL_MEDIA_EXTRACTOR`, `KL_VTDEC_BGRA`), `KL_VK_VIN_SEPARATE_OFFSETS`,
  `KL_VK_VIN_FILL` for Unreal, `KL_GL_MSRTT` for a Unity app carrying `libUnityOpenXR.so`,
  `KL_VK_EYE_CHECK=0`; not its `KL_NET_OFFLINE`. In an app's `settings.json`, a `"runner"`
  setting with an empty value takes that setting away (some are on by being there at all).
  Apps that draw with OpenGL ES (most older Unity apps) need ANGLE, OpenGL ES on Metal, which
  `make quest-libs` puts beside the runner: built from source in
  `reference/klepton-moltenvr/vendor/out/Release` when it has been (the fork's `make
  angle-fetch`, about 12 GB, then `gn gen` with `is_debug=false angle_enable_vulkan=false
  angle_enable_swiftshader=false` and `autoninja … libEGL libGLESv2`; bootstrap depot_tools with
  its `ensure_bootstrap` first; it needs full Xcode, Chromium's build calling `xcodebuild`), else the fork's prebuilt pair (`tools/fetch-angle.sh`, pinned to
  its release's checksum and both libraries' fingerprints). `QuestApps.launch` turns it on
  (`KL_GLFB`, `KL_GLFB_MTL`, `KL_VRR=0`, `KL_ANGLE_DIR`) for every app not yet seen drawing with
  Vulkan; after each run `learnGraphics` takes what the run printed (`RunOutput`: `[egl] context` or `[vk]
  vkCreateInstance`) and keeps `"graphics"` in the app's `app.json`. Without ANGLE an OpenGL ES
  app runs and sends frames, but they are one flat colour.
  ANGLE gives OpenGL ES 3.0 while Klepton describes 3.2, as a Quest has. A Unity app is told
  3.2 with the ES 3.1 storage limits (`KL_GL_ES31_LIMITS` in `QuestApps.launch`, since
  2026-12-03): Unity refuses, without a word, a shader that asks for more than the device
  says it has, and draws it solid magenta (told 3.0, or 3.2 with those limits at zero, whole
  surfaces of a model). Skinning stays on the CPU (Klepton's `disable-gpu-skinning` for every
  untested Unity app: ANGLE compiles no compute shader, and nothing on bones was drawn).
  Told 3.2, Unity takes each sampler's pinned location for its texture unit; the patch keeps
  pins for names up to 96 letters (Klepton's 40 dropped the long ones unsaid: 82 000 "Invalid
  texture unit!" in a run, the environment gone) and names the uniform in `ERRSRC
  glUniform1i` lines. Magenta: look for Unity refusing shaders; black or missing surfaces
  with "Invalid texture unit!" in `latest.log`: pins. An app's `settings.json` may still say
  `KL_GLES_VERSION`.
  ANGLE on Metal has no `glCopyImageSubData` (core in 3.2): the patch makes a copy between
  uncompressed textures through a read framebuffer for every app (2D, cube map faces, 2D
  array, 3D; Klepton's emulation was for listed titles and plain 2D only, and a copy passed
  through just failed, an overlay layer's picture left blank; 2026-12-06). Compressed sources
  still need Klepton's CPU shadow (`KL_GLFB_COPYIMAGE_EMU=1` in an app's `settings.json`).
  Text in a Quest app (2026-12-03): while an app's text field is open (the platform's own
  keyboard: Unity's `TouchScreenKeyboard`, Unreal's virtual keyboard, held open by
  `KL_UE_KEYBOARD`), the Mac's keyboard types into it, and Halliday's virtual keyboard does
  too. The runner (the patch's end of `kl_jni_softinput.c`, `KL_SOFT_INPUT_STDIN`) prints
  `[keyboard] open` (` secure` for a password's) and `[keyboard] closed`, which `RunOutput`
  reads (`QuestApps.onTextField`, a notice), and takes a command a line on its standard input
  (`QuestApps.type`: `+TEXT`, `<`, `!` done, `x` cancelled). `AppDelegate.questTyped` (first
  in `gameKey`) gives every key to the field meanwhile: Return ends it, Esc cancels it, ⌘V
  pastes. The text is in no log. A keyboard an app draws for itself in its own world is not
  the platform's: it is typed on with the controllers, as on a headset (Klepton passes an app
  no hardware keys). Not run on an app yet.
  **Nothing in Halliday or in the patch names an app, and nothing may:** an app is started
  through Klepton's general way in (`KL_UNTESTED`; a `NativeActivity`'s library from the
  manifest, `KL_NATIVE_ACTIVITY_LIB`), a fix found on one app is a general mechanism or a
  switch (`KL_XR_SPACE_WARP`, on for all), and what only one app needs is a setting in that
  app's own folder (`settings.json`: `"network"` (false keeps it offline, `KL_NET_OFFLINE`; apps
  are online otherwise, as on a headset, since 2026-11-30, with Meta's own hosts refused,
  `KL_NET_NO_META`: there is no Meta account, and the player is Klepton's stand-in offline
  user; the companion's per-app Internet switch writes it), and `"runner"`, a dictionary of `KL_*`
  settings; `QuestApp.settings`), never a table in the code; what one app needs that is code
  (its own plugins, how its player is told what to play) is an **extension** for it, outside
  Halliday's source (below). A person's apps are theirs to
  know of: no app's name, package or content goes into code, docs or commit messages.
  A player that is told what to play by its app's other half gets it from `KL_APP_SESSION` /
  `KL_APP_EXTRAS`, and its own Java methods are answered from the table in `KL_APP_JAVA`
  (`kl_jni_appsession.c` in the patch, which names no method). An app whose interface
  is a web application inside its package (Capacitor) opens as that interface in a
  browser tab, `QuestAppWeb.swift`: the package's `assets/public` served under the app's own
  scheme, Capacitor's standard plugins answered in Swift (`Device`, `NetworkInfo`, `Filesystem`
  inside the app's `userdata`), the page's requests to its servers
  made by Halliday for it (`CapacitorHttp` and `/_capacitor_http_interceptor_`: from the page
  they are refused, cross-origin; this is in the privacy check's list). The app's own plugins
  are answered by its extensions (docs/extensions.md): `Extensions.swift` (manifest, checks,
  install from a `.hallidayext` folder or `.zip`, on/off in UserDefaults `disabledExtensions`,
  in Application Support/Halliday/Extensions/<id>/), `ExtensionHost.swift` (one JavaScriptCore
  context per extension per open app; the `halliday` API: `answer`, `emit`, `player.launch` /
  `onEnded`, `files.download` (only to the manifest's `network` hosts) / `unzip` / `unpack` /
  `remove` / `path`, `uuid`, `later`, `log`), `QuestAppFiles.swift` (the app's folder, shared
  with the page's `Filesystem`: paths kept inside it, downloads, unzip, unpacking xz,
  Zstandard and OpenZL (one frame, or a file in pieces of a frame each), all by
  `Resources/quest/unzl` (`make unzl`: OpenZL and the zstd it is built on, xz by Apple's
  Compression framework; macOS carries neither tool); in the privacy check's list), the companion's
  Extensions section (`CompanionExtensions.swift`: install sheet, switches, the guide rendered
  from the bundle's copy of docs/extensions.md, "Save the example…" from `extensions/example/`)
  and `halliday --check-extension FOLDER [--call Plugin.method JSON …]` /
  `--install-extension FOLDER` (`ExtensionCheck.swift`); both, and the companion's "Or from
  GitHub" field (or a link dropped on it), also take a GitHub link
  (`ExtensionFromGitHub.swift`: `github.com/OWNER/REPO[/tree/REF[/FOLDER]]`, the archive fetched
  once, redirects kept to GitHub, ≤ 25 MB; in the privacy check's list; the link is kept in the
  installed extension's `.halliday-source.json`). Extensions hold plain files only (no symbolic
  links). Extensions for one app live outside
  this repository. "Launch in VR" is the extension's
  `halliday.player.launch`, with the session it builds; what an app's Android side adds is found
  with `dexdump` (below). The runner
  composites an app's own panels into its eye pictures (`KL_MOLTENVR_COMPOSITE_PANELS`: the
  runtime shows projection layers only) and takes its poses in LOCAL lowered to the floor
  (`KL_MOLTENVR_LOCAL_FLOOR`: a guest's world has its floor at y = 0). With `--app-web-log` it
  saves each of the app's panels as the app drew it, 5 s and 30 s in (`panels/panel-N-n.ppm`
  and `-alpha.pgm` in the app's folder; `target-N` are the app's own render targets behind
  them). `KL_VK_SHADER_DUMP=DIR` in the runner's environment saves every shader module's
  SPIR-V (`brew install spirv-cross spirv-tools` to read them): that is how menus drawn grey
  were traced to an array sampler on a 2D view (`KL_VK_TARGET_VIEWS_AS_ARRAY`, off unless
  an app's `settings.json` asks for it: it would break an engine that samples its targets as
  plain 2D).
  Halliday has a master volume (`Settings.volume`, half until the user sets it, remembered;
  `AppDelegate.applyVolume` gives it to the video player, to a Quest app's player through the
  runner's `KL_AUDIO_VOLUME_FILE`, read four times a second, written by `QuestApps.setVolume`,
  and to the interface sounds under their own level): a slider in quick settings and on the
  video's bar, and the Mac's volume keys (`AppDelegate.volumeKey`) while the Mac's output has no
  volume itself, as the headset's DisplayPort sound, which plays everything at full. A browser
  page's or a Mac window's sound is not Halliday's to set.
  A Quest app's sound goes straight to the headset's own output (`KL_AUDIO_DEVICE_UID`, the
  device's Core Audio UID from `SystemGameAudio.headsetOutputUID`, a HAL output unit in the
  patch's `kl_audio.c`), and "Game audio in PS VR2" captures nothing while it plays
  (`QuestApps.soundInHeadset`): the capture put macOS's recording indicator on the headset's
  display, and its frames went through the window server, later and uneven (2026-11-30).
  The runtime's `[halliday-openxr] 600 frames` line (in the app's `latest.log`) says how often
  a frame is submitted and what its readback and copy into the bridge cost. The GPU's clock
  and busy time without root: IOReport's "GPU Stats" / "GPU Performance States" (`GPUPH`), the
  frequencies in the pmgr's `voltage-states9`; with a Quest app it ran at its full 1398 MHz.
  The Klepton client composites an OpenGL ES app's eyes only after the app's GPU work for them
  (the patch's shared event in `kl_moltenvr.mm`, registered with `kl_glfb_set_gpu_fence`, and
  a fence at the legacy `ovrp_EndFrame`): without it, which only the fork's other frontend made,
  a composite read eyes not yet drawn, and one eye showed another frame's picture under the
  frame's pose every few frames, a stutter in that eye at every head turn (2026-11-30). To see
  such a thing without wearing the headset: `--replay recordings/first-wear.hrec` turns the
  head, and `halliday-probe game-frames N DIR` keeps each eye's picture (luminance, a pixel in
  4 each way) and pose of the next N frames a game sends; each eye's offset against the other,
  and its position against the pose, should be steady from frame to frame.
  To run a Quest app's player without Halliday's window, on a bridge of its own: the
  environment `QuestApps.launch` sets, with `HALLIDAY_BRIDGE` naming a file and
  `halliday-probe game-host` on the same file. A Quest app is asked for the panel's own size an eye
  (`HALLIDAY_EYE_SIZE=2000x2040` from `QuestApps.launch`, read by the runtime's
  `asked_eye_size`; `--quest-eye WxH` for another), not the bridge's 1440 × 1468, times the
  game render scale (Settings → Game image, `gameRenderPercent`; from the app's next start).
  Its hands are predicted `GameBridge.lead` further ahead than Halliday's own frame
  (`AppDelegate.gameHandLead`, at most 60 ms): the native runtime hands an app the pose as
  published, and nothing corrects the hands once drawn; `--no-hand-lead` for without.
  `KL_OVRP_TOUCH_FRAME=1`: an OVRPlugin app gets a Touch controller's tracked pose from the
  grip (Klepton's `klovrp_grip_to_touch`, off by default under `KL_MOLTENVR`, measured by
  Klepton on a PS VR2 Sense frontend); OpenXR apps take the grip as it is.
  To see what a Quest app's Java side does, `dexdump -d`
  (Android build-tools) on its `classes.dex`. `--app-web-log` logs the bridge's
  calls and the requests' addresses; `--quest-player-only` skips the web half. Before starting a
  test run of the app, check no Halliday is already running: `open` then hands the arguments to
  nobody, and quitting "the test" quits the session already running.
- `synthetic.rs`: synthetic recordings (`halliday-probe synth FILE`) for work without a headset.
- `recording.rs`, `summary.rs`: record/replay format and statistics.

## App layout (`app/Sources/Halliday/`)

- `main.swift`: modes (`--probe [--replay FILE]`, `--snapshot FILE [--yaw DEG] [--pitch DEG]
  [--no-lens]`, default GUI, `--replay FILE` to start on a recording). `AppDelegate.swift`: output
  choice (4000×2040 screen → borderless fullscreen, else preview window), sources, keys.
- Keys (`AppDelegate.handleKey`; R and walking are in `HeadsetView.keyDown`): A apps · M Mac windows ·
  B browser · O videos (⇧O the Mac's file dialog) · E files · N notes · K keyboard · / controls · T passthrough
  (also the Fn button under the visor, tapped; held 0.8 s it recenters, as R and PS do: `TapOrHold`,
  the tap acted on at its release, since 2026-12-06, asked for in issue #22) · `,` quick
  settings · `.` settings · R held 0.8 s recenters (`recenterHold`; so does PS held on a Sense controller) · P desktop / headset view ·
  V watch the browser's video in VR · Space, ←/→ (also previous / next photo), F projection,
  G stereo, C subtitles, X close (video or photo) · L test card · D lens · 1/2/3 mouse / replay /
  headset · Esc closes the top panel (address bar, settings, keyboard, launcher, files, notes, clock,
  music, photo, immersive page, picker, video, games), then quits; while a game runs, Esc brings
  Halliday up over it and, with nothing left to close, goes back to it · W/A/S/D/Q/E walk in
  room-scale, and always while a game has the input (seated: back in place when it stops); while a
  game has the input, ⌥ + mouse moves the right hand (⌥⇧ the left), the wheel its reach, H brings
  both back.
  Menu shortcuts are in `MainMenu.swift`.
- Spaces: Accessibility can't see or move windows in a Space that isn't in view. Launching an app
  (`AppDelegate.launch`) and bringing a window from another Space (`WindowManager.bring`) therefore
  activate the app (macOS switches to its Space; a new app opens on the active display, which
  `focusVirtualDisplay` makes the virtual one) and then `takeFocusBack`. The virtual display's
  desktop is covered by `BackdropWindow`, so the Mac's wallpaper never shows in VR.
- The preview window never uses macOS full screen (a Space of its own would cut it off from other
  apps' windows, which can't be moved between Spaces): `toggleFillScreen` covers the screen instead.
- `HeadsetView.swift`: CAMetalLayer view paced by `NSView.displayLink` on its own screen; on the
  headset by a CVDisplayLink for its display (the view's link ticked at 60 Hz there), in a
  borderless `HeadsetWindow`, with the mouse captured while Halliday is the active app and no
  Sense controller is in use (Control twice frees it, onto the main display). That window
  passes clicks through (`ignoresMouseEvents`, since PR #18: a game's window keeps its focus)
  except while the mouse is locked to Halliday (`AppDelegate.setPointerLock` sets it): the
  locked cursor sits in the middle of the headset's display, and a click passed through there
  landed on the desktop under the window, another app became active and the lock was gone, at
  the first click of a mouse or trackpad (0.1.2 and 0.1.3; fixed 2026-12-06, issue #22). The Mac's
  keyboard on the headset (2026-12-03): since PR #18 that window could never be the key
  window and Halliday was never made active for it, so nothing typed on the Mac reached a
  text field chosen in the headset. With `Settings.macKeyboardInHeadset` (on by default; the
  companion's "Type with the Mac's keyboard in the headset") `HeadsetWindow.canBecomeKey` is
  true and `AppDelegate.takeKeyboard` (a field of Halliday's chosen: address bar, Notes, the
  launcher's search) activates Halliday and makes the window key; a press on one of
  Halliday's own browser windows already in front gives that window the keys
  (`MouseOwner.takeKeys`: `press` raised a window only when another covered it). Never by
  itself: only a chosen field takes the Mac's keys. Worn 2026-12-07: the letters arrive. A Mac window's
  interaction ended by the person's own mouse or keyboard (a click on empty space, Control
  twice, Option+Esc) gives the mouse and the keyboard back to Halliday whatever controllers
  are connected (`ControllerPointerPolicy.reclaim`, asked by `mouseOwnershipChanged`): with
  Sense controllers connected it gave both up, the cursor on the Mac's desktop and no key
  reaching Halliday (found worn that day; the fix worn 2026-12-08: both came back). `Pacer` measures when frames are
  really shown (`addPresentedHandler`; the log's `600 frames shown` line) and the pose is predicted
  that far, plus `--lookahead MS` (0 by default since 2026-11-15: the 6 ms found by eye at the first
  session predicted past the frame's moment once the late latch was in; `[` and `]` change it
  live). `--pace` lets the pacer start frames itself, aimed at a refresh: it didn't hold
  at the first hardware session (docs/first-hardware-session.md §8), so it is off. On a
  monitor the renderer runs in desktop view (`Renderer.desktopView`: one undistorted view at window
  resolution); P or `--headset-view` shows the headset's two warped eyes. `--keys-snapshot` frames
  are taken in the current view. On the headset (any `TrackedSource` with the warped eyes) a frame
  is drawn in two parts (late latching, `LateLatch.swift`, `Renderer.renderLatched`, ROADMAP 1.7).
  Since PR #18 the two parts are decoupled by its compositor (`IndependentLensPresenter`,
  `CompositorRefreshDriver`, `CompositorSceneMailbox`, `LateDisplayTimeline`, `LateHeadPose`;
  docs/independent-compositor.md): every display pulse (CVDisplayLink, before the main thread)
  takes the newest completed scene from a three-slot mailbox and lens-passes it with a fresh head
  pose, so a late scene repeats the one before, turned, instead of losing the refresh; scenes
  belong to an epoch and a tracking generation (a recenter or a relocalization retires them);
  `renderLatched` returns true when no new scene was needed. Its log line is `[presenter] … actual
  presents: realImage/generatedImage, refreshGaps, interval p50/p95/p99` every 600 presents. An
  earlier asynchronous lens pass (`AsyncLens`, docs/COMFORT.md C3) did the same job and was not
  kept. What follows about composited presenting is history: `watchCover`,
  `--composited-no-sync` and `--display-sync` are gone from main. Composited or
  direct (formerly `HeadsetView.watchCover`): while any capture runs (a Mac window or the browser in VR, or
  another app recording the screen), macOS's recording indicator (`StatusIndicator`, above every
  window level, a privacy guarantee) sits in the headset display's corner, and the headset's
  picture is composited by the window server (Metal HUD: "Composited", not "Direct"); frames that
  waited for the refresh then took 3 to 4 refreshes to the panel, mixed, 28 ms from pose to eyes.
  The view looks once a second for any window over its own on that display and logs it. No way of
  presenting while composited was steady (measured on the headset): not waiting for the refresh
  (`--composited-no-sync`) gives 7 ms but 7 % repeated frames, the whole view jiggling (the user:
  worse than the steps); holding lens passes to a point of the refresh, aiming poses at the
  composite, `present(at:)`: no better. Only staying direct is steady: the open lead is macOS's
  "Displays have separate Spaces" off (a menu bar, so the indicator, on the main display only;
  untested, needs a log-out). `--display-sync` / `--no-display-sync` force one. `screencapture` shows the indicator
  too. Headset runs need nobody wearing it: `open -g --env MTL_HUD_ENABLED=1 … --no-activate
  --sample-home`, `--app halliday:browser --browser-url …` for a window. Then:
  the main thread draws the scene into one of two eye textures and never waits for a drawable;
  the `halliday.lens` queue, once the GPU has drawn it, takes a drawable, asks the tracker again
  for the same moment and encodes the lens pass on a GPU queue of its own, turned by the
  difference (`distort_vs`, `LensWarp`). The log's `late latch:` line says how old the
  orientation is when a frame is seen, and `frames shown … after their lens pass` the display's
  own delay (12 to 14 ms; frames already go straight to the display: `MTL_HUD_ENABLED=1` shows
  "Direct", launched with `open --env MTL_HUD_ENABLED=1`; `screencapture -D 2` reads it off the
  headset's display). The lens pass also turns each row of the panel for the moment it lights
  (`LensWarp.scan`, `distort_vs`: the panel lights top to bottom over 2040/2200 of a refresh,
  the pose is for the middle row, and the gyro's rate carries each row from there, as GAV
  does; `--no-scanout` for without, `--scanout-scale F` another length or direction; only
  with the late latch). `--no-late-latch` draws a frame in one piece as before; `--drawables 2`
  (it once halved the frame rate on the headset; no longer with the compositor, see `[gap]` below) is for experiments.
- PR #18's game image and cadence (docs/game-image.md, game-cadence.md, automatic-half-rate.md,
  game-spacewarp.md, game-view-geometry.md): Settings → Game image (headset and companion's
  Sound and display): render scale 50 to 100 % (1:1 is 2016 × 2048 an eye), FSR 1 EASU and RCAS
  (`GameUpscaler`, `app/Resources/fsr1/`, AMD MIT), an outer-edge field-of-view crop negotiated
  before the game renders (`GameImageSettingsGeometry`, `ProjectionGeometry`), all off by default;
  size and crop apply to the next game session, filters live. Cadence: 90 or 120 Hz chosen live
  (`PSVR2RefreshModes`, confirmed before it is saved; macOS puts the headset back at 90 Hz when the Mac's displays are rearranged, as when the browser's virtual display arrives, so the chosen rate is asked for again after a change of displays, `HeadsetRefreshKeeper`, at most three times in 30 s: until 2026-12-07 every session with the browser ran at 90 whatever was chosen), and the game's budget Off / Half / Auto
  (`GameHalfFrameRateMode`, `GameFrameCadence`, `GameAutoFrameRate`: Half after two 0.5 s windows
  under 97 % of the refresh, full-rate probes from 5 s, backing off 8/16/30 s) while head,
  controllers and display stay at full rate. Spacewarp 2× (`GameSpacewarp*`, `GameOpticalFlow`,
  `app/Resources/amd-optical-flow/` and `spacewarp/`, macOS 15): image-only prediction of the
  refresh between two real game frames with AMD's optical flow, real frames never fed back,
  cuts and snap turns falling back to the real pair; off by default. Source image times (HLFT
  records in the v6 bridge, `GameSourceImageTime`, docs/source-image-timing.md).
- PR #18's performance HUD (`PerformanceHUD`, docs/performance-hud.md): head-locked GAME FPS
  (producer publications), DISPLAY FPS (actual presents) and POSE→DISPLAY, drawn in the lens pass
  (`performanceHUD` in `distort_fs`); `Settings.gamePerformanceHUD`, off by default.
- PR #18's game audio (`SystemGameAudio`, `SystemAudioBuffer`, docs/system-game-audio.md): while a
  VR game presents, the Mac's mix (ScreenCaptureKit, Halliday's own audio and the microphone
  excluded) goes to the headset's DisplayPort audio, 48 kHz stereo, bounded buffer; "Game audio
  in PS VR2", **on by default** (`Settings.gameSystemAudio`); asks macOS's audio-recording
  permission (`NSAudioCaptureUsageDescription`).
- PR #18's launching (docs/host-launch-and-routing.md, controller-focus-and-resume.md):
  `CrossOverLibrary` (bottles, external Steam libraries, manual imports), `CrossOverLauncher`
  (CrossOver's `wine --bottle … --start`, or `steam://launch/APPID/vr`), reversible registration
  of the runtimes in a bottle (`OpenVRRegistration`, `WineOpenXRRegistration`: a receipt
  `halliday-openxr-state.json` restores the previous runtime), a router choosing per process
  between Halliday and the game's previous runtime (`AutomaticVRPolicy` writes
  `OpenVR/runtime-policy.json` for it; `ExternalVRActivity` reads only a local stats file), Resume
  focusing the verified game window (`GameResumeFocus`, `NativeProcessIdentity`), and controller
  rays that never become the Mac's mouse during a game (`ControllerPointerPolicy`).
- `Renderer.swift` + `Shaders.swift`: scene pass (ray-cast per eye into a side-by-side texture, quad
  layers, the saber) then distortion pass. On the headset each eye's picture is lens-shaped
  (`eye_tangent` / `eye_point` in the shaders, `Renderer.eyeShaped`, `SceneUniforms.eyeShape`,
  `LensWarp.shape`): its columns and rows evenly spread in angle, not over the image plane, about
  22 pixels a degree everywhere instead of 14 to 15 in the middle and 35 at the edge, for the same
  pixels; the lens pass converts back. The 3D places' mesh pass stays on the even grid (rasterized)
  and is read at the converted point; the desktop view is never shaped. `--even-eyes` for the even
  grid. Shaders compile at runtime from a string; `SceneUniforms`,
  `LayerData` and `LensWarp` exist in both files and must match.
- A headset connected after launch (2026-11-16): `AppDelegate.lookForHeadset` runs at every
  change of the Mac's displays (`didChangeScreenParametersNotification`, a second later) and from
  the companion's "Look for the headset"; a PS VR2 display that appeared is taken on by
  `adoptHeadset` (its window, `TrackedSource`, `Renderer.setEyeSize(2304)`, the view moved as
  `setDesktopMode(false)` does). A headset unplugged or switched off (2026-11-28,
  `headsetDisplayLeft`): the mouse is let go at once (the event tap stopped, the pointer lock
  off, the window passing clicks through) and, the display still gone a second later (a change
  of refresh rate can drop it for a moment), the view goes to the desktop window on the Mac's
  screen with what is open, the headset's window closed, a notice and the companion; it comes
  back through `adoptHeadset` when the headset does. The view gets a fresh Metal layer in each new
  window (`HeadsetView.viewDidMoveToWindow`): a layer moved from the preview window kept
  presenting composited, no frame reported shown, poses about 10 ms older (2026-11-29). Before, macOS moved the borderless headset
  window onto the Mac's screen, frozen (its display link gone) and holding the mouse: no click
  reached the Mac. The session forgets the camera mode when the link drops, so
  `updateCameras` asks for it again after a reconnection (`cameraStarted` reset while the link
  is down; before, the cameras, and the controllers' places, stayed off). Debug:
  `--ignore-headset-at-launch` (start on the Mac's screen
  with the headset there; `--look-for-headset-at SECONDS` then takes it on, as the companion's
  button does), `--ignore-headset` (never take it on in this run: screenshots, as the
  browser's virtual display made it look again), `--test-headset-at SECONDS HZ` (the test display made later, as a
  plug-in).
- Permissions (`Permissions.swift`): Screen Recording and Accessibility, each with why and what
  Halliday never does with it (`PermissionsCard`, also for onboarding); asked at launch when one
  is missing (the companion opens on it, a notice in the headset); Screen Recording applies after
  "Reopen Halliday" (`Permissions.reopen`).
  **Every permission request goes through `Permissions.request`**: macOS shows its prompt and
  System Settings where Halliday's active window is, which in VR is the headset's display, where
  nobody can answer; `request` first puts the companion in front on the Mac's screen
  (`bringAskerForward`, with a notice in the headset), then asks 0.4 s later, at most every 20 s
  per permission. Never call `CGRequestScreenCaptureAccess` or a prompting
  `AXIsProcessTrustedWithOptions` anywhere else (decided 2026-11-16).
  Folders macOS guards (Desktop, Documents, Downloads, iCloud Drive, disks under /Volumes) are
  asked for at a program's first read of one, and the read waits for the answer: with the headset
  connected that question went to its display, unseen, and every folder after it waited too
  (2026-11-17). macOS can't be asked beforehand, and bringing the companion forward before every
  new place interrupted folders already allowed, so `FileBrowser.load` reads at once and calls
  `Permissions.watchRead`: a guarded place not read before, still reading 0.3 s later with the
  headset connected, is waiting for the question, which `moveQuestionsToMac` moves to the Mac's
  screen (Accessibility, UserNotificationCenter's windows) while the companion comes forward.
  `opened` remembers each place read or refused (UserDefaults `openedGuardedPlaces`). A new
  reader of the user's files outside the browser goes through it too.
- The beam's reach and how much it lands on a surface are eased over `Motion.quick`
  (`AppDelegate.beamReach` / `beamSurface`, `Saber.surface`, `saberEnd.w` an amount in the
  shader, which blends the beam's two shadings and fades the ring by it): crossing a panel's
  edge, its end jumped from the air to the panel and the ring popped in one frame, which in the
  headset read as the world stuttering (2026-11-18). Its direction is never eased.
- While a video plays with its controls put away, the beam and hilt are not drawn
  (`renderer.saber = nil`); they return with the controls (trigger or grip, or the mouse).
- Headsets as adapters (`HeadsetAdapter.swift`, 2026-11-16): `HeadsetAdapter` holds everything
  about one model (display recognition `panelPixels`/`isDisplay`, `fov`, `distortionMesh`,
  `scanFraction`, `renderEyeSize`, `appEyeSize`, `openSession`, passthrough `cameras`, names,
  `connectionHelp`, `requirements`); `PSVR2` is the first; `Headsets.current` (UserDefaults
  `headset`, chosen in onboarding) and `Headsets.supported`. `headsetPanelPixels`, `Optics`,
  `Renderer.cameraFocal`/`cameraCentre`/`cameraPitch`/`fisheyes`, `LensWarp.scanDuration` and
  Quest apps' eye size forward to it (the smoke snapshot came out pixel-identical). The core's
  `psvr2/` stays the PS VR2's driver; a new headset adds a driver there and an adapter here. Not
  yet behind it: the Sense controllers (`SenseControllers.swift`, `sense.rs`) and the headset's
  own controls in `ControlsGuide`.
- Setup, the first-time onboarding (design canvas boards 16 to 18, approved 2026-11-16):
  `Setup.swift` (the steps Welcome, Headset, Permissions, Your space, Controls, Ready, in the
  companion, which shows `SetupView` in place of its sections while `Setup.shared.showing`; the
  step and `setupDone` in UserDefaults; Overview offers to finish it; `HallidayMark` is the
  bundle's own AppIcon.icns, never redrawn; `SenseSchematic` (a controller from above as held,
  drawn after photographs of the real one: the hoop's wide band, the handle through it, the head
  on the band) and `HeadsetSchematic`, also in the companion's Controls) and
  `SetupPanel.swift` (the headset's first-launch panel: take it off, set up on the Mac; no dock or
  Home meanwhile; "You're ready" when the Mac's setup ends). Debug: `--setup-done` (as if done),
  `--setup-panel` (the headset's panel in any run), `--setup-snapshot PREFIX` (each step drawn
  offscreen to PREFIX-N.png and both controllers, every part numbered, to
  PREFIX-controllers.png, `CompanionSnapshot.swift`, no window shown; run it from a copy of the
  .app so the icon comes from the bundle).
- Night Glass refined (boards 19 and 20, approved 2026-11-16): `NightGlass.appColors` (each of
  Halliday's apps has its colour; the accent stays for focus and selection), `drawAppTile`,
  `drawPictureArea`, `drawSection` (section names in sentence case), `fillGradient`, `topLight`,
  `glow`, `litTop`/`litBottom`; glass tint 0.52 with the place's colour through it (shader
  saturation 1.6) and a second, close contact shadow; main buttons, toggles, sliders and the
  selected segment lit; Home's large light clock and picture cards; the dock as board 19's two
  capsules (`Dock.swift`: the clock alone, a running timer under it, opening the Clock app; then
  quick settings, the places and the tools, the open place as its app's lit tile): a panel may
  have two glass areas of the same corner radius (`VRPanel.drawGlass(_:_:_:radius:)`,
  `LayerData.glass2`, `glass_sd` in the shader); app tiles' gradients extend to their whole
  shape and their shadow is soft, of their own colour; notices with a lit round icon; the video bar one 980 × 92 capsule (`iconButton(lit:)` for
  its play button); Settings as board 20's list (`SettingsPanel.row` / `sliderRow`: a coloured
  tile, the setting, its control at the right, the row lit under the pointer), under the places
  and a "Halliday, on this Mac" header.
- `PoseSources.swift`: mouse / replay / USB. `Headset.swift`: wrapper over the C API.
- Mac windows in VR: `WindowManager.swift` (pick, move onto the virtual display, arc layout,
  restore; `refresh()` at ~15 Hz follows window frames and finds menus/popovers/dialogs as popup
  layers), `WindowCapture.swift` (a ScreenCaptureKit stream per VR window that another VR window overlaps on
  the virtual display, or whose picture keeps changing (the display capture's changed rectangles,
  `CaptureStream.takeChanges`, falling inside it at 8 of the last second's 15 looks; kept 10 s
  after it quiets): shown from the display's capture, a page with one thing moving copied all 18.7
  million pixels and their mipmaps 40 to 60 times a second and cost the headset a frame in ten;
  `updateOwnCaptures`; the display's stream runs at 60 fps; `--log-dirty` logs the first changed
  rectangles, `--virtual-display-hz HZ` another rate for the virtual display (120: the window
  server's GPU share with a moving page went from 37 % to about 20 % at 60); the others show their region of the display's capture;
  a window stream → its own mipmapped texture,
  so windows may overlap on the virtual display, which is smaller than what several large windows
  need, without showing each other; plus one stream for the whole virtual display: popup layers
  show their region of it via `QuadLayer.uvRect`, and so does a window until its own stream
  delivers; macOS 26's recording badge over a captured window's title-bar buttons is covered in the
  shader (`MacWindow.badge`, `LayerData.patch`; it is in the window's pixels, so no capture filter
  removes it) and its corner window is never a popup; `--shared-capture` turns the per-window streams off; a click or a scroll on a covered
  window raises it there first: `MouseOwner.isFrontmost`; max 24 layers),
  `VirtualDisplay.swift` + `app/Sources/CVirtualDisplay/` (private CGVirtualDisplay, 2880×1620
  points at 120 Hz; keep all use there), `AXWindow.swift` (Accessibility, 0.3 s timeout), `WindowLedger.swift` (original frames
  on disk, written before every move; leftovers restored at launch).
- `BrowserHistory.swift`: visited pages and bookmarks (JSON in Application Support/Halliday;
  never private tabs), suggestions and the start page's and the history page's HTML (`halliday://history`, `halliday://start`
  links between them, handled in `BrowserWindow`'s navigation policy; ⌘Y).
- Several browser windows can be open (`AppDelegate.browsers`, at most four; `browser` is the
  current one). Each has its own `BrowserBar` (`browserBars`) and can show `BrowserSettings` beside it.
- The dock and the keyboard follow the user lazily (`AppDelegate.follow`: their offset from the
  head, kept at placement; they glide back once 12 cm off), and a change of mode recenters the UI.
- `BrowserWindow.swift` (B): a window of tabs (`BrowserTab`, one WKWebView each) on the virtual
  display, showing only the active page (no AppKit toolbar: the VR bar is `BrowserBar.swift`). Pop-ups become tabs from WebKit's configuration (keeps `window.opener` for OAuth); private
  tabs share one non-persistent data store; Safari user agent plus touch signals so pages see an
  Apple Vision Pro (`visionIdentityScript`; `--desktop-identity` turns it off); JS dialogs/uploads as sheets,
  downloads to ~/Downloads. WebXR, "Watch in VR" and the `BrowserWindow` API act on the active tab.
  Each tab injects `app/Resources/webxr-bridge.js`
  (Halliday's own `navigator.xr`, copied into the bundle by the Makefile) and talks to it through the
  `halliday` message handler (page = untrusted: only `session`/`console` messages are acted on).
  While immersive, the page's canvas is shown in the browser's top layer (popover), above any
  overlay of the page, and stamped with the pose id along the top edge, 12 squares in from the left
  (`STAMP_OFFSET` in the bridge = `AppDelegate.stampOffset`): the page fills the window up to its
  rounded top corners, which clip anything in the corner.
  WebXR Layers live in the bridge: `XRWebGLBinding` / `XRGPUBinding` projection layers and
  `XRMediaBinding` video layers are composited by `GLCompositor` (or, for WebGPU, shown from the
  bridge's own canvas) and stamped like a base layer. The stamp's squares sit at exact multiples of
  width/360 (`stampSquare`), and eye sizes are even (`eyeFor`): Halliday reads at those fractions.
  The eye size offered to pages is `Settings.vrPageEye` (browser settings); the head position of
  each sent pose is kept for positional reprojection (`SceneUniforms.projShift`, one assumed
  depth for the whole scene, 2 m: `Renderer.reprojectionDepth`, `--reprojection-depth M`). The
  pose sent to an immersive page, and the one published to a Quest app, is the head predicted
  for when the frame drawn with it is seen (`AppDelegate.headAhead`, by `xrLead` /
  `GameBridge.lead`, measured from the stamps; Windows games' runtime predicts by itself)
  only with `--app-prediction`: it showed nothing, and so far ahead a vibration of the head
  goes into the pose.
  To test pages served locally: `python3 -m http.server 8765 --bind 127.0.0.1` in a scratch
  folder, then `--browser-url http://127.0.0.1:8765/page.html` (file URLs can't load videos).
  Debug: `--keys-snapshot b FILE --browser-url URL --browser-js CODE`; `__halliday.stats` in the page.
  During an immersive session the log gets an `xr usage:` line (5 s in, every 30 s, and at the end):
  the features the page asked for, its input listeners, which input-source properties it reads and
  how many clicks Halliday sent. Start there when a page's VR controls don't react.
- VR interface, "Night Glass" (rules, sizes and the quality bar in [docs/ui.md](docs/ui.md); keep it
  and the code in step; the bar is a shipping VR product's, see ROADMAP W12, and visual changes are
  approved on the design canvas before they are built): `NightGlass.swift` (tokens, drawing pieces, dmm units), `VRPanel.swift` (a Halliday-drawn
  panel: CoreGraphics texture in dmm, controls with hover/press/click through Halliday's own
  pointer, never the tap), `Dock.swift` (bottom menu; `WindowManager.uiLayers`), `AppLauncher.swift` (A, or the dock's Apps:
  Halliday's apps and the Mac's; starts a Mac app and brings its window in; holding an app pins it
  to Home), `Settings.swift` + `QuickSettings.swift` (mode seated / room-scale, panel distance, dimming;
  opened from the dock's gear or the `,` key) + `SettingsPanel.swift` (environment, space,
  pointer speed, keyboard, reduce motion, sounds; `.` or ⌘,; the browser's identity, home page,
  zoom, VR page size and history are in `BrowserSettings.swift`), `KeyboardPanel.swift` (virtual keyboard,
  K or the dock; types into Halliday's fields or, with a window in use, into its app), `ResizeHandle.swift` (the arc at a window's corner), `PanelBar.swift` (handle and close under each
  window; dragging is in `AppDelegate`, placement in `MacWindow.placement`), `BrowserBar.swift` (the browser's tabs,
  toolbar and address bar above its page; typed through `AppDelegate.typed` while Halliday has
  the keyboard; a tap-ending click on a panel is forwarded by `clickedOutsideWindows`). The saber
  (`Renderer.saber`) and the night environment are in the scene shader; layers are premultiplied
  and drawn far to near. Debug: `--pointer YAW PITCH` aims the pointer (degrees),
  `--browser-settings` opens the browser's settings panel, `--address TEXT` types in the address bar, `--find TEXT` searches the page, `--resize-test DW DH`
  resizes the first VR window, `--launch PATH` starts an app as the launcher does, `--ring F` draws the recenter ring,
  `--click X Y` (repeatable) clicks a spot of the view, `--notice TEXT` shows a notice, `--bring NAME`
  brings an app's windows in, `--ui-log` logs what became of every press and what Accessibility
  answers, `--show-hit-areas` outlines controls, `--drag-test DX DY` drags the first VR window by its bar, `--ui-bench` logs each panel's redraw time
  (panels redraw at most once per frame, into a bitmap and texture they keep; the log also names any
  redraw over 6 ms; avoid CoreGraphics shadows in panels, they cost tens of ms), `--panel-state loading|empty|error`
  shows that moment of the file browser, `--mute` silences the interface sounds, `--reference-boxes` shows the colored
  orientation boxes, L shows the test card, `--keys-later KEYS` presses KEYS 4 s after launch,
  `--snapshot-delay S` sets how long `--keys-snapshot` waits (6 s), `--look-later YAW PITCH` turns
  the mouse's head 4 s in, once the dock and Home are placed (`--pitch` at launch places them
  with it: `--look-later 0 -24` shows the dock in a snapshot), `--no-activate` keeps Halliday in
  the background at launch (with `open -g`: test runs never take the keyboard; one that did
  typed what was being typed elsewhere into a note), `--close-first` closes the first
  Mac window in VR for real 10 s after launch (it acts on a real window).
- Layouts (board 11): `WindowManager.layout` (`setLayout`, `layoutRows`, `MacWindow.layoutScale`,
  which `nominalDistance` follows), `inUse` (set from presses, also through the tap's
  `pressedWindow`), layouts per set of apps (`layoutsBySet` in UserDefaults), drop places while
  dragging (`dropSlots(for:)`, `joinArc`, `SlotPanel` in Placement.swift). Home (board 10):
  `HomePanel.swift`, shown by `AppDelegate.updateBrowserBar` while nothing is open; favourites
  are `homeFavourites` (pinned by holding an app in the launcher), the windows in VR at quit
  are `lastVRApps`.
- Placement (docs/ui.md "Placement", ROADMAP W12.E): `WindowManager.arrange` is the one place that
  positions windows (arc order `arcOrder`, rows, room around hand-placed windows, the dock's band
  `reserved`); the geometry is in `Placement.swift` (`ViewRect`, `ReservedZone`, `ViewGeometry`).
  `QuadLayer.tier` puts Halliday's panels (2) and notices (3) over windows (0) whatever the
  distances. Halliday's own panels are placed in height by `AppDelegate.overlayBelow`
  (`OverlayPlacement.swift`, pure, tested by `tools/test-overlay-placement.sh`): the panel's own
  `below`, or higher when its glass would run down into the dock's band (`Dock.zoneTop`): on the
  headset the dock covered the bottom rows of Settings (2026-12-07). Every `place(…
  overlayDistance(X.distance) …)` goes through it; a wiring test fails on one that doesn't. `--drag-test` remembers the dragged window's place in UserDefaults like a real drag.
- Craft (docs/ui.md "Real glass", "Controls and states", "Motion", "Sound"): `Controls.swift` draws
  every control and every panel moment (loading, empty, error) for all panels: use it, never draw a
  button by hand. A panel's glass goes through `VRPanel.drawGlass` (the shader blurs the place
  behind it and drops its shadow: `LayerData.glass`, texture slots 27–50 hold each layer's previous
  picture for cross-fades). Motion is in the renderer, per frame (`Motion`, `QuadLayer.presence`,
  `glide`, `hoverAmount`): a layer's `position` is its destination, `rendered` where it is drawn;
  panels are shown and hidden through `VRPanel.isShown` and stay in `uiLayers` while `isVisible`
  (`AppDelegate.shown`). `Sounds.swift` plays the interface tones. Launching the app to test plays
  sounds on the user's speakers unless `--mute` (the snapshot modes are silent).
- 3D places (ROADMAP W12 D.4): `Scene3D.swift` loads scene files through ModelIO; the renderer's
  geometry pass (`drawGeometry`, `mesh_vs`/`mesh_fs`) writes color and distance per eye into
  targets the scene shader reads (textures 51 and 52; `projFlags.z` = 1 when a scene is shown);
  panels always draw over geometry. A scene is swapped with its environment at the dark moment
  of a change of place (`setEnvironment(_:texture:scene:)`). The shader library also has the
  lens mesh's `MeshVertex`: geometry vertices are `PlaceVertex`.
- `Environments.swift`: the place the user stands in (`Settings.environment`): Grid 0, Dusk 1,
  Terrace 2, Focus 3, Sea 5, Dunes 6, Forest 7, Snowfield 8, Deep space 9, Pavilion 10 (the lounge:
  baked far view, floor/roof/columns traced live by `pavilion`) (scene shader; 4 is a
  2:1 image from Application Support/Halliday/Environments, a 3D scene from there uses 3). All but
  Grid and Focus are baked by `Renderer.bakeEnvironment` (`env_bake_fs`, `Renderer.isBaked`) into a
  4096×2048 texture, a strip per frame; keep new procedural places on that path (drawn live they
  cost too much at 120 Hz), with only what must move fast in `liveTouches` (fireflies come from
  the CPU in buffer 2, `Renderer.fireflies`).
  Debug: `--environment ID`.
- `CompanionWindow.swift` (ROADMAP W16): the companion, Halliday's window on the Mac's own
  screen for what is easier with the headset off: an ordinary Mac window (SwiftUI in an
  `NSWindow`, the only SwiftUI in the app) with the headset's and controllers' state, the
  settings (all through `Settings.shared`, so VR and the window are in step; the session's
  state is read twice a second, `AppDelegate.companionStatus`, through `CompanionModel.refreshStatus`:
  memory only, each value published only when it changed, `tick` bumped only when
  `Settings.revision` moved; the folders (apps, extensions, places) by `rescan` on a task of its
  own every 3 s; nothing at all while the headset is worn and the companion isn't the key
  window, `isQuiet`. The main thread also starts the headset's frames: a scan and a whole
  re-render twice a second cost a refresh each time, a stutter every half second, and even a
  re-render for the frame rate, every 2 s, cost one, 2026-11-18), the apps installed from `.apk`
  files (a file dialog, or a file dropped anywhere on the window; Play, Show files, Remove),
  the places, the browser's settings and the extra prediction; since the second round also an
  app's own `settings.json` (a sheet that checks it), the Windows games (set up, undo, open
  GameHub: `GameLibrary`), the Mac's windows (bring into VR, send back: `WindowManager.candidates`
  / `bring` / `sendBack`), Performance (the `[stat]` line's figures as `CompanionFrame`, a chart
  against the display's budget) and Controls. In view from the start when
  Halliday is on the headset (never in test runs: `--no-activate`, the snapshot flags,
  `--test-headset`, `--no-companion`), else Window > Companion (⇧⌘C). While it is the key
  window the mouse is the Mac's (`companionIsFront`, its `onFocus` releases the pointer lock),
  and "Back to the headset" hands the mouse and keyboard back (`backToHeadset`). "Quit
  Halliday" (asks first) is the app's ordinary quit. Closed by its red button, it comes back
  with a click on Halliday in the Dock (`applicationShouldHandleReopen`, on the headset), the
  Dock icon's menu ("Show Companion") or the Window menu. Its Overview also moves Halliday
  between the headset and the Mac's own screen without a restart (`AppDelegate.setDesktopMode`,
  "desktop mode"): the `HeadsetView` goes to a `PreviewWindow` on the Mac's screen in the
  desktop view, paced by that screen and looked around with the mouse, the headset's window
  stays with a black view, and back; what is open stays open, the interface is recentered a
  moment after each switch, and the desktop window's red button goes back to the headset
  (debug `--desktop-mode A[-B]`: to the Mac's screen A seconds in, back at B). A section's
  title is in the window's clear title bar; the bar stays clear while the page is at its top, and once it is scrolled a strip of the
  window's colour comes in under the title (`TitleBarBacking`, from the scroll view's own
  offset; always there before macOS 15), so a scrolled page doesn't run through the title
  (2026-12-07).
- `SystemState.swift`: the Mac's thermal state, low power mode and Halliday's memory at the end of
  each `[stat]` line, a `[thermal]` line at each change; `scene=` and `lens=median/shortest` there
  are the two passes' own GPU times (the lens pass is fixed work: when it rises, the GPU got
  slower; fed by the compositor, counted apart since a scene may be
  shown in several refreshes). Every launch replaces the log and its predecessor: copy a session's log
  somewhere (`recordings/logs/`, git-ignored) before test runs when it is evidence.
- `PagePicture.swift` (docs/COMFORT.md F17 and C8, 2026-11-20): any screen capture puts macOS's
  recording indicator on every display, the headset's too; with it there and a window for the
  window server to keep, the headset's frames reach the panel one to two refreshes later,
  unevenly, and everything lags (the dock too). So Halliday's own windows (the browser) are not
  captured: a `CARenderer` draws the window's content view's layer tree (a web view's page is
  layers in Halliday's own process) into the texture its `QuadLayer` shows, when something
  changed. A window is captured after all, by a stream of its own, while a video plays in its
  page (drawn by another process: blank otherwise) and while an immersive page presents; the
  virtual display's capture runs only while something needs it (menus, dialogs, other programs'
  windows). `--capture-pages` for the capture as before; `pages=` in `[stat]`. A renderer draws
  nothing of a layer given to it in the same turn (wait a moment), and the transform is about
  the layer's anchor point. Other programs' windows can only be captured: they keep the lag.
- Not kept after #18's compositor came, described in docs/COMFORT.md: an asynchronous lens
  pass (C3) and a GPU floor (F3d: macOS lowered the GPU's clock under Halliday's frames and never
  raised it when frames then missed, 60 to 87 frames a second for the rest of a session; the
  floor kept the GPU busy between frames). With the compositor the clock did not fall in two
  5-minute sessions (2026-11-28); if frames fall like that again after some minutes, the floor
  is the first thing to bring back. It does fall with the browser open (2026-12-07, docs/COMFORT.md
  F3e: 0.6 % of refreshes lost against 0.13 % with a floor rebuilt for the compositor, unworn);
  the floor waits for a worn comparison. The lens pass's shortest time in `[stat]` reads the clock:
  0.99 ms is 1398 MHz, 1.24 is 1110, 1.70 is 808, 2.24 is 612.
- `FrameTrace.swift` (ROADMAP W19.11): on the headset (and `--test-headset`) every refresh lost is
  a `[hitch]` line: "main thread late" (the frame started over one and a half periods after the
  one before) or "left out" (the lens thread still had two frames), with the frame before's
  main-thread parts (`FrameTrace.shared.part` marks in `HeadsetView.frame` and
  `AppDelegate.frameTick`), the time the main thread spent on other work between frames, and the
  last frames' scene, lens-wait, drawable-wait and lens GPU times, and what happened in the 300 ms
  before (`FrameTrace.shared.note`: interface sounds, panel redraws whole or in part, with or
  without a fade; `gpuNote`: panel uploads over 0.5 ms on the GPU); at most 12 a 5 s, then a
  count. With #18's compositor a late scene no longer loses a refresh (the one before is shown
  again, turned): "main thread late" now means the content stalled, and refreshes really lost
  are the `[presenter]` line's `refreshGaps`, each told by a `[gap]` line (2026-12-07,
  `CompositorPresentationTelemetry.Gap`, at most 12 a 5 s): the last five presents, the late
  one last, each with its pulse and scene, the time since the present before, and what it
  spent from the pulse to asking for a drawable, waiting for it, encoding, in the GPU's queue,
  on the GPU, and from its commit to being shown. Found with it, unworn on the headset: about
  1 % of refreshes are lost in bursts of a fraction of a second (the catch a wearer sees now
  and then), and in every one Halliday's own work was on time, done about 6 ms before its
  refresh, the picture shown a refresh late all the same; the cause is not known (bursts came
  with other programs busy on the GPU in some runs, but an animation on the Mac's own screen
  brought none). `--drawables 2` holds 120 with the compositor and halves the delay from the
  head's orientation to the eyes (12 ms for 25 to 28), with slightly more refreshes lost: not
  worn yet, three stays the default; `drawn` is fed from the presenter's lens pass. The
  companion redraws every 2 s once the headset is off: hitches then on a 2 s grid are its own.
  (`[gpu-share]` logs an IOKit look over 2 ms.)
  Look there first for any stutter: a regular spacing between lines names a timer. Debug:
  `--companion`, `--companion-section NAME`. Never screenshot its Apps, Windows games or Mac windows
  sections: they list what is on the Mac running it.
- `ControlsGuide.swift`: what every button and key does, in one list (`ControlsGuide.topics`:
  controllers, videos, in a game, keyboard), shown by `ControlsPanel` in VR (the launcher's
  Controls, the / key, `--app halliday:controls`; it opens on the topic for what is going on)
  and by the companion's Controls section. A mapping changed in `updateSense`, `handleKey` or
  `HeadsetView.keyDown` is changed there in the same commit. A topic holds at most 11 entries
  (the panel in VR has a fixed height; `tools/tests/test_companion_controls.py` checks it). The
  companion's section opens with the headset and both controllers drawn (`HeadsetSchematic`,
  `SenseSchematic`, their parts lettered and numbered), each with its legend beside it, or
  under it in a narrow window (`ControlsPane.drawing`: a stack that takes the width left; as a
  grid the legends ran out of the card). `halliday --companion-controls-snapshot OUT.png
  [WIDTH]` draws the section offscreen (`make smoke` does): look at it after changing it.
- `MainMenu.swift`: the menu bar (Edit menu, so ⌘C/⌘V work at all; for the browser ⌘N new window,
  ⌘T, ⇧⌘N, ⌘W, ⌘L, ⌘R, ⌘F find, ⌘D bookmark, ⌘Y history, ⌘= ⌘- ⌘0 zoom, ⌘[/⌘], ⌃Tab and ⇧⌘[/⇧⌘]
  for tabs; ⌃⌘F fills the screen; ⌘, settings).
- Built-in apps (ROADMAP W13): Files is `FileBrowser` in its `.files` mode (E, or the launcher:
  every file; pictures open in Photos, plain text in Notes, the rest in their Mac app through
  `AppDelegate.openWithMac`); `PhotoViewer.swift` (a picture on a screen, or around the viewer when
  2:1, with `PhotoControls`; it shares theater mode and `Renderer.videoSphere` with the video
  player, so the two are exclusive; debug: `--photo FILE`); `NotesPanel.swift` (N: text files in
  Application Support/Halliday/Notes, typed through `AppDelegate.typed` / `keyboardTyped`).
  `ClockPanel.swift` (time, timer and stopwatch; `ClockModel` keeps running with the panel closed
  and the dock shows the timer) and `MusicPanel.swift` (Music or Spotify through `NSAppleScript`
  on a background queue, only to a player that is running; testing it asks the user's Mac for
  Automation permission). Debug: `--app halliday:clock` opens one of Halliday's own apps.
- `FileBrowser.swift` (O, or the dock's Videos): folders and videos of the Mac in a Night Glass
  panel; ⇧O opens the Mac's own file dialog instead. As Videos it is a wall (`drawWall`, three
  tiles across, two rows): each video's picture large, of one eye and the middle of a picture
  all around (`VideoPlayer.guessFormat` on the name and frame shape), a badge for what it is
  ("180° · 3D"), its length, a line for how far it was watched and "… left" under its name
  (`VideoPlayer.resume`); a tile under the pointer shows three pictures from along its video
  in turn and the frame's size (`requestPreviews`, `redraw(at:)`, not `animates`); folders are
  tiles of their first four videos' pictures with how many they hold (`requestFolderPictures`);
  "Continue watching" in the places lists the videos left unfinished (`VideoPlayer.unfinished`). Files and the `.apk` chooser stay lists. A folder still loading after 5 s says the disk isn't answering (`stalled`: an external disk gone quiet, or macOS's access prompt waiting on the Mac's screen), with Try again; the read goes on and its result still replaces it. Info.plist explains the access macOS asks for (removable and network disks, Desktop, Documents, Downloads).
  Debug: `--videos-folder PATH` (nothing remembered: use it for screenshots, with made-up
  videos; the places list still names the user's disks). A panel opened by `--keys-snapshot`'s
  keys at launch is placed before tracking starts and may be out of view on the headset:
  `--keys-later KEYS --snapshot-delay 9 --keys-snapshot ""` instead.
- `VideoControls.swift`: the player's Night Glass bar, in two levels: the bar (the video's
  name and what is left of it, seek, ±10 s, play/pause, the master volume, View, hide, close)
  and the view drawer above it while View is on (`VideoViewPanel`, attached to the bar: zoom,
  projection, stereo, subtitles, audio, the passthrough backdrop, recenter; its clicks go
  through `VideoControls.choose`; debug `--video-drawer`); hidden with the dock while playing
  and the pointer rests. With the pointer on the seek bar, `ScrubPreview` above the bar shows
  the picture at that place and its time (`VideoControls.updatePreview`, once a frame: one
  request at a time, the nearest picture the file gives quickly; local files only). A next
  button plays the folder's next video by name (`VideoPlayer.next(after:)`), and a video's end
  offers it in a notice (`VideoPlayer.onEnded`). With a Sense controller only a pull of the trigger or the grip brings them back, never
  the controller moving (its pointer moves with every turn of the head; once up they stay while
  the hand moves over them), and the bar's hide button or cross (square on the left) puts them
  away at once (`dismissChrome`, `chromeDismissed`). A 3D video under them is shown flat (the
  left eye's picture to both eyes) and dimmed meanwhile (`Renderer.videoUnderInterface`,
  `videoView`): its depth fought the panels. With the head rolled, a 3D video's (and a 3D
  layer's) right eye fades into the left eye's picture between 10° and 25° of roll against the
  picture's horizontal where the head looks (`Renderer.stereoFlattening`, `videoView.x` / `.z`):
  the eyes' offset, horizontal in the video, became partly vertical between eyes on a slant and
  near things doubled; `--stereo-roll A-B`, `--keep-stereo-on-tilt`; the snapshot's `--roll DEG
  --stereo-card` shows it. Zoom (`VideoPlayer.zoom`, 0.5 to 2.5:
  `VideoSphere.zoom`, angles from straight ahead scaled in the scene shader; a cinema screen's
  width) and the tilt (`VideoPlayer.tilt`, the pointing hand's stick while it is on no panel:
  where "straight ahead" looks in a video around the viewer, `VideoSphere.tilt`, until a
  recenter). Debug: `--video-view ZOOM YAW PITCH` with `--video`. A video made for passthrough
  (`VideoPlayer.Backdrop`: a flat green, blue, black or grey backdrop where the room belongs,
  or a mask carried in the frame, the picture in the upper or left half and its mask, white
  for the video's own, in the other; the view drawer's eye button goes through them, first "Automatic" (`Backdrop.auto`: the
  backdrop's own colour, found in the video twice a second by `VideoPlayer.scanBackdrop`:
  6 400 pixels of one eye's picture read from the decoded frame and heaped by brightness and
  hue, the fullest heap the backdrop when it covers a sixth of the picture, its spread the
  tolerance; eased, so the key follows the video's light; `videoKey.w` 6 and `videoKeyFit`); a
  file named "passthrough" starts on Automatic and one named "alpha" on the mask below; debug:
  `--video-backdrop N` (1 is Automatic), and the log's `[video] passthrough: a backdrop found`
  line):
  `VideoSphere.key`, keyed in the scene shader by the colour's hue (`videoKeep`), black where
  keyed until passthrough is on, which the choice switches with it on the headset. Built from
  how such videos are usually made, no real file seen yet: a mask packed some other way (into
  a fisheye frame's corners, say) is not read.
- Video extras: subtitles (the file's tracks through `AVPlayerItemLegibleOutput`, or an `.srt`
  beside the file: `SubtitleCue`; drawn by `SubtitlePanel`; C or the bar's button cycles), audio
  tracks, HDR tracks tone-mapped in `yuv_fs` (`YUVParams.range.w`), MKV repacked through ffmpeg when
  it is installed (`VideoPlayer.repack`, into Caches/Halliday/Repacked). A video whose picture
  macOS refuses (Finder shows no picture, AVPlayer plays the sound alone; its video track's
  `isPlayable` is false): HEVC labelled `hev1` (the same picture as `hvc1`, which alone macOS
  accepts; VLC takes both) whose `hvcC` holds its parameter sets is played as it is, through a
  resource loader that reads the sample entry's label as `hvc1` (`RelabeledVideo.swift`, the
  scheme `halliday-hvc1`, also for the wall's pictures and the scrub preview: nothing copied,
  the file untouched; found 2026-12-01 with the user's videos). A codec the Mac can't decode at
  all (AV1 before the M3, VP9, 10-bit H.264) gets a notice with an estimate and a Convert button
  (`VideoPlayer.onAsk`; never started unasked: a long 8K video took hours): ffmpeg to HEVC on the
  hardware encoder (`VideoConversion.swift`: `Job`, progress notices, cancelled by closing or
  opening another; into Caches/Halliday/Converted, keyed by size and date, reused), about 1.4×
  real time at 4K on an M2 Pro; the wall's pictures of such files come through ffmpeg
  (`VideoConversion.picture`, the key frame before the moment, or the converted copy).
- `GameBridge.swift`: a VR game under Wine through Halliday's OpenVR runtime: installs the DLL in
  Application Support/Halliday/OpenVR, publishes the head and two emulated Vive wands, blits the
  game's frames (wrapped Metal buffer over the shared file) and gives `AppDelegate` a `View` each
  frame: the projection layer, the game's overlays as `QuadLayer`s (`Renderer.gameLayers`, drawn
  over its frames instead of Halliday's own panels), its loading skybox (`Renderer.gameSkybox`, a
  `VideoSphere`) and its two fades (`gameFade` over its frames, `gameBackgroundFade` over the
  place; overlays aren't faded). A game runs from its first frame until VR_Shutdown or its
  heartbeat stops; with no frame for 0.5 s (loading), or when it asks for the grid or suspends
  rendering, Halliday's place shows instead (with its skybox). Halliday's quit asks the game to
  quit (`requestQuit`); `setDashboard` tells it Halliday's interface is over it (W14.10, not used
  by the interface yet). A game's world has an origin in Halliday's (`originPlace`,
  `originTurn`: the floor under the user and the way they face, following the head until a
  game connects, set again by `recenter(head:)`, which `AppDelegate.recenterUI` calls): poses
  are published in the game's world, and its frames' poses and overlays come back through it.
  R1 held with a stick up or down raises or lowers the user in the game's world (`raise(by:)`,
  `floorLift`, kept in UserDefaults). Holding PS on a Sense controller recenters as R does (`recenterHold`); since PR #18 a tap no
  longer sets where the controller points (it brought accidental calibrations). While a game has the input, a held
  Sense controller is that hand (`realHands`, set by `AppDelegate.updateSense`: place from the
  cameras, aim as the pointer's, its buttons under OpenVR's ids; PS still calibrates), and the
  mouse's hand stands in for one that isn't held. `gameActive` makes the mouse turn the head, clicks the trigger/grip and Space/Tab/arrows
  the touchpad and menu (`gameKey`), and W/A/S/D/Q/E walk; with ⌥ the mouse moves the right hand
  instead (⌥⇧ the left: `GameBridge.aim`, from the shoulder, turned with the body, kept until H
  brings both back), the scroll wheel its reach (`scroll(by:shift:)`). A hand whose ray meets an
  overlay that takes the mouse (`point(at:)`) publishes where (`halliday_bridge_set_pointer`) and
  draws the saber from the hand (`pointing`). Each published head pose carries a stamp
  (`HallidayBridgePose.stamp`) that comes back with the game's frame: the log's `pose to eyes`
  line (every 600 frames) is how old a frame's pose is when it reaches the eyes. `halliday --install-openvr PREFIX|gamehub` (main.swift; then exits) points a Wine prefix, or every
  GameHub container, at it. Test
  without a game: `halliday-probe game-sim` while Halliday runs. `--game-keys SPEC` presses the
  controllers' inputs on a schedule once a game presents (`space@20-23,space+right@26-27,left-tab@30-31`;
  see `scheduleGameKeys`; also `dashboard@A-B`, `quit@T`, `aim:YAW:PITCH:REACH@A-B` (degrees,
  meters; `left-aim:…` the left hand) and `scroll:N@A-B`); `--game-shots "T1,T2" PREFIX` saves
  the view at those seconds after the game's first frame (`--shots-at` counts from launch); the
  runtime's log names the action sets a game turns on and the first actions that fire, and
  Halliday's log each game key the first time and each change between the game's frames and the
  place (with why). `halliday-probe game-peek FILE.ppm [--overlay N | --skybox]` also lists the
  game's overlays. `vrtest` exercises overlays (its green panel takes the mouse and marks each
  click), the skybox, fades, a loading pause and quitting; its own printed lines don't reach the
  log under GameHub's Wine, so the runtime logs the first overlay event of each kind it delivers.
  `--test-headset HZ` makes an invisible display the headset's size and drives it as the
  headset at HZ, paced by a timer (a display link on a virtual display stays at 60 Hz, and macOS
  refreshes it at 60 whatever its mode, so presents don't wait for it): for measuring the
  headset path at 90 and 120 Hz without the headset; the log's `[display] paced:` lines.
  Frames through a window (`GameFrames.swift`): once a game's runtime beats, Halliday makes a second
  virtual display, "Halliday Games" (1920 × 1080 at 1×, 240 Hz; `GameFramesDisplay`, needs Screen
  Recording permission, else the copy), tells the runtime where it is, captures the runtime's
  window with ScreenCaptureKit (`GameFrameCapture`, band read on the capture queue, recaptured when
  the stream stops, resized with the game's eyes) and copies the image below the band into the
  projection layer's texture on the GPU; whichever of window and bridge has the newer
  `frame_index` is shown. The log says the window's state and, every 600 frames, what the capture
  delivered and missed. `--copy-frames` turns the window path off (to compare the two). The
  window is kept out of the Mac windows picker and the cursor off its display.
  Over a running game (ROADMAP 14.10, board 14 A): Esc brings Halliday up (`setGameAway`): the
  game is paused through the dashboard events (`GameBridge.setPaused`, its controllers let go,
  its keys stay with Halliday), its world dims and blurs (`Renderer.gameAway`, scene shader
  `game_away`), Halliday's panels are drawn over it instead of its overlays, and `GameBar.swift`
  offers Back, Recenter and Quit (asks first; Force quit after 10 s, `GameBridge.forceQuit`),
  and what one sets without leaving a game: Halliday's volume, seated or room-scale, the
  floor's height in the game's world (`GameBridge.raise(meters:)`), passthrough, the headset's
  brightness (`Settings.brightness`, also in quick settings; `AppDelegate.updateBrightness`
  sends the headset's own command, Monado's and GAV's, when it changes and at each connection,
  nothing while it is full), the time and the controllers' batteries, and "Calibrate pointer"
  (`calibratePointerSoon`: three seconds to point at the middle of the view). PS tapped on
  a Sense controller brings Halliday up over a game or a Quest app and goes back, as Esc does
  (where a controller points is then set with Create or Options while Halliday is up).
  Esc again (with no panel open) goes back; Esc never quits Halliday while a game runs.
  `--game-keys away@A-B,quitask@T` scripts it. Games (ROADMAP 14.8, board 15):
  `GameLibrary.swift` finds GameHub's VR games and their state, `GamesPanel.swift` shows them
  (`--app halliday:games`; `--games-choose` skips the first-time screen without writing anything; `--sample-games` shows
  example games);
  Play opens `gamehub://launch/steam/<id>`.
- `VideoPlayer.swift` (O): resume positions of local files in UserDefaults; AVPlayer → YUV → GPU conversion; `Renderer.videoSphere` (360/180/fisheye)
  or a cinema `QuadLayer` with `stereo`. Debug: `--video FILE` opens a file at launch.
- `WindowPicker.swift`: the M panel, a `VRPanel`: every window with its state (in VR, ready,
  minimized, full screen, another Space); `WindowManager.candidates()` classifies them (Accessibility
  only lists the windows of the Space in view) and `bring(_: Candidate)` un-minimizes or leaves full
  screen first. `Notice.swift`: short messages in VR (`AppDelegate.notify`). Windows that close or
  minimize leave VR (`dropMissing`); new standard windows of a VR app join (`adoptIfStandard`).
  Debug: `--picker-snapshot FILE`. Careful with scripted clicks while the picker is open: a click on
  a card acts on the user's real window.
- Testing by launching the app shows Halliday's window on the user's main display: it switches that
  display away from a full-screen app's Space, and test windows can catch the user's mouse.
- Pointer lock (`AppDelegate.setPointerLock`) only works while Halliday is the active app; it is
  re-applied in `applicationDidBecomeActive` because activation lags the request.
- While a window is in use, `AppDelegate.updateAppCursor` draws the system cursor (when it is not
  the arrow) at the pointer and hides the saber's ring (`Saber.hidesRing`); a drag follows the
  pointer onto other windows (`MouseOwner`: `lastDragPoint`, `dragOver`).
- Passthrough (ROADMAP W11 E.4): `AppDelegate.togglePassthrough` / `updatePassthrough` (the Fn
  button's tap, `fnButton`; its hold recenters, the bottom cameras' newest picture from `Headset.cameraImage`, kept by the
  session only while it is on, and the cameras' frame at the exposure), `Renderer.setCameraPicture`
  (two R8 textures in turn, slot 53) and `see_through` in the scene shader, which replaces what
  is behind the panels (`SceneUniforms.seeFromWorld`, `seeParams`). The camera numbers are
  `PSVR2_BOTTOM`'s, repeated in `Renderer.cameraFocal` / `cameraCentre` / `cameraPitch`: keep
  them in step. With `--no-hands` it switches the cameras to mode 1 itself. A game's frame
  marked `see_through` (the bridge's `Frame`, set by the OpenXR runtime for a layer blended by
  its alpha: a Quest app with passthrough under its scene) keeps its picture, and the room
  shows where its alpha is clear; any other game's picture is replaced by the room.
  `halliday-probe game-peek` says how much of a frame's alpha is clear.
- Sense controllers in the app (`AppDelegate.updateSense`, once per frame): the hand that last
  pulled a trigger or grip has the pointer until the mouse moves; its aim is its orientation,
  predicted to when the frame is seen (`sensePredicted`), times a tilt and a heading per hand
  (`calibrateSense`: the heading at each controller's connection and at every recenter, the tilt
  too through "Calibrate pointer" (`calibratePointerSoon`, three seconds to point at the middle of
  the view); since PR #18 the PS, Create and Options buttons no longer calibrate; the tilt is
  kept in UserDefaults, 42° until then), turned into the head's frame for `InputState.point`. The pointer's ray
  still leaves from the head, aimed at what the hand's own ray meets when the cameras see the
  hand (4 m out when it meets nothing), so near panels are hit where the saber shows; on a Mac
  window the controller posts the mouse's events itself (`MouseOwner.controllerRelease`,
  `controllerMoved`, `controllerScroll`: the tap only sees a real mouse). Unseen, the saber is
  drawn from a guessed place (below), `fromHand`, which also draws its hilt in the scene shader.
  A hand the cameras don't see (2026-12-08, `LostHand.swift`, `tools/test-lost-hand.sh`): past the fused place's 0.6 s it is no longer put at a fixed spot in front of the body (a hand behind the back was drawn in front of the chest) but carried from where the cameras last saw it, about a point 30 cm behind the controller (the elbow) by how far the controller has turned since, and along with the head; blended in from 0.25 s after the newest fix, kept within 0.95 m of the eyes, forgotten at a recenter, and a hand found again glides to its place. For a game's hands and the beam's start (`AppDelegate.handPlaceOrGuess`); the fixed spot only until the cameras have seen the hand once. On captures of play, fixes hidden for 0.6 to 4 s from hands in view: 18 to 20 cm off (median; 40 at the 90th percentile) against 30 to 38 held still and 46 for the fixed spot; at the first fix after real losses 8 to 22 against 23 to 32. Worn 2026-12-08: the hidden hand looked believable; coming back into view it lagged a moment and made a small jump at the edge of the cameras' view, then moved smoothly (unmeasured: that session's capture was not written).
  Trigger and grip go through `clickedInView` / `releasedInView`, the stick through `scrolled`.
  `--no-sense` leaves the controllers alone.
- On the headset, tracked heights are lifted (`TrackedSource.lift`) so the eyes are 1.25 m (seated)
  or 1.65 m (room-scale) up when tracking starts, when the headset is put on and at a recenter:
  the headset's own zero is wherever its tracking began, and with the eyes below the place's
  ground everything under the horizon was hidden behind it, the saber included.
- Input: `MouseOwner.swift` (event tap on its own thread) + `InputState.swift` (per-frame snapshot).
  While the tap is on, a press on one of Halliday's panels (published to `InputState` as blockers)
  is forwarded to the main thread (`panelPress`/`panelRelease`/`panelScroll`, never waited for) and
  the window stays in use.
  **Safety rules, non-negotiable:** while the tap is on, every input event on the Mac waits for it.
  The tap thread must never wait on the main thread, on other apps (Accessibility) or on I/O; keep
  the watchdog; never swallow keyboard events except the exit combo; always park the cursor on the
  main display when leaving. A bug here once forced a hard restart.
- Never call Accessibility on Halliday's own windows from a background queue: for our own process
  the call runs AppKit on that thread and macOS aborts the app ("Must only be used from the main
  thread"). `MouseOwner.raise` raises own windows on the main queue for this reason.

## Performance notes

- GPU time per frame (desktop view, 4000 × 2040, 2026-11-10): 3.6 / 6.4 / 8.6 ms with 0 / 3 / 8
  windows. The scene shader leaves a layer at once where a pixel is clear of it (its `reach`);
  keep anything new in the layer loop behind that test.
- A capture's copy for the GPU costs by its size (the whole virtual display is 18.7 million
  pixels, copied and mipmapped), and a window whose content keeps changing sends one every
  refresh: one such window took a frame from 4.4 to 7–9.6 ms on the headset's display
  (2026-11-15), enough with more to drop the view to 60–80 frames a second. Windows are copied
  60 times a second at most, in turn (`WindowManager.updateTexture`, `due`; 6.4–6.9 ms with it),
  except an immersive page's (`capturesEveryFrame`). The log's `[stat]` line says what a frame
  was made of (`layers=`, `captures=N (MP)`, passthrough, video, game) and who had the GPU
  (`gpu-share=`, each program's share since the line before, from IOKit: `GPUShare.swift`;
  `gpu=` is a frame's span on the GPU's clock, which counts waiting for other programs' work
  too), and the run before is kept as `~/Library/Logs/Halliday.previous.log`.
- Capture streams cost even when their content doesn't change (ScreenCaptureKit reports the whole
  window as changed every frame): don't add streams per window without need.
- A panel's picture reaches its texture through the GPU's queue (`Renderer.updateLayerTexture`),
  never `replace`: a CPU write landed while a frame was reading it and before its mipmaps, and
  panels flickered under the pointer on the headset. A panel whose hover shows only inside the
  hovered control says so (`VRPanel.hoverIsLocal`, Home so far): a change of hover then redraws
  and uploads only those controls (Home whole took 9 to 13 ms, a dropped frame at 120 Hz). The
  scene shader takes four samples per pixel of a layer (one shimmered through the lens pass).
- A panel's first draw no longer runs on the main thread in full (ROADMAP W19.12): its two
  buffers (bitmap and the background's copy, 15 to 20 MB each for the large panels) are
  allocated and touched on `bufferQueue`, and its background glass is drawn there too
  (`drawBackground` is called once on the main thread only to record its `GlassPiece`s:
  backgrounds draw glass through `drawGlass` and nothing else); the panel stays marked until
  they arrive and fades in as before. An SF Symbol not rendered yet is rendered on
  `NightGlass.symbolQueue`, and the panels that lacked it redraw when it arrives
  (`VRPanel.symbolsArrived`). First opens went from 31 to 70 ms to 10 to 16. A change confined
  to one place redraws only it: `setNeedsDisplay(region:)` (Home's and the dock's clocks; hover
  in a panel with `hoverIsLocal`: Home and the launcher; not Settings, whose rows light past the
  hovered control, nor controls that grow under the pointer). The `[ui] slow panel redraw` line
  says where the time went (background, content, upload, symbols still to come).
- Panels' moving parts: `VRPanel.eased` (redraws the whole panel every frame while moving: only for
  small, brief changes such as a toggle; never for scrolling a list, which smeared at 120 Hz), `redraw(at:)` (one
  redraw at a time, e.g. the caret), `animates` (about 30 a second: spinners, placeholders).

## Privacy

Halliday makes no network connection of its own (PRIVACY.md says what that means in full).
`tools/check-privacy.sh`, run by `make lint`, lists every place in the code that may reach the
network and fails on any other: a new one needs a real reason from the user's own action, an entry
in that script and a line in PRIVACY.md, in the same change. Never add analytics, telemetry, crash
reporting or remote logging, and no update check beyond the one the user turns on (below).
Updates (opt-in, Sparkle, since 2026-11-17): `Updates.swift` is the only place Sparkle is used
(the privacy check enforces it); setup's Ready step asks once (off until the user says yes), the
companion's Overview has the switch, "Check for updates" and "Install…", and the app menu "Check
for Updates…". Info.plist: `SUFeedURL` (the latest GitHub release's `appcast.xml`),
`SUEnableAutomaticChecks` false, `SUEnableSystemProfiling` false, `SUAllowsAutomaticUpdates` false,
`SUPublicEDKey` (the releaser's Sparkle key; `generate_keys` keeps the private one in their
keychain, never anywhere else). With the headset connected Sparkle's window would land unseen on
its display, so a scheduled check that finds an update says so in the headset and the companion
(`standardUserDriverShouldHandleShowingScheduledUpdate`), and installing brings the companion
forward first. Release notes (2026-11-28): each release's Markdown notes are embedded in the feed
(`make appcast NOTES=FILE`, dates in UTC), so Sparkle's window shows them, the companion shows
them beside a waiting update (`Updates.waitingNotes`, `ReleaseNotesView`), and the notes of the
update being installed are kept (`updater(_:willInstallUpdate:)`, UserDefaults
`installedUpdateNotes`) for a "What's new in Halliday X" card and a notice at that version's first
launch; `--release-notes-snapshot FILE OUT.png` draws a notes file as the card shows it. Test runs
never start the updater. Logs (2026-11-30, `LogPrivacy.swift`): the companion's Overview has **Keep logs** (`keepLogs`,
on by default; off: `log()` writes nothing, stdout and stderr go to /dev/null, and the logs
already written are deleted, Halliday's and the Quest apps' runs') and **Hide app names in logs**
(`logPseudonyms`, on by default): every log line goes through `LogPrivacy.redact`, which puts
each Quest app's pseudonym (`QuestApp.alias`, "Game N", given at install in install order by
`QuestApps.assignAlias`, counted in `Quest/next-alias`, never reused, kept on reinstall) in place
of its name and package, for every app this run has known (removed ones too). Halliday's own
lines go through `log()`: never `print` app or file names in the running app. A Quest app's
runner prints into a pipe Halliday reads (`RunOutput`): its `latest.log` is written through the
same filter, and what Halliday needs from it (graphics, the last failure) is read there, logs or
not; its crash report comes the same way (`KL_CRASH_LOG` empty: no copy in `/tmp`). Files the
user installs from are logged by their kind only (`notify(…, logged:)`): their names may name
the app before Halliday knows which. Not covered yet: Windows games' and Mac windows' names, and
the Windows runtime's `vrclient.log`.
Data Halliday keeps stays in the user's Library
(PRIVACY.md lists each file); keep that list in step when adding a store.

Screenshots for the README (made from placeholders: nothing of the person taking them in
them): `--sample-home` (example Home cards instead of one's own), `--sample-extensions` (only
the bundled example in the companion's Extensions), `--videos-folder DIR` (made-up videos; the
file browser then lists no disks, whose names are personal), `--ignore-headset` (a connected
headset is never taken on, which the browser's virtual display otherwise triggers),
`--sample-games` (example games in the Games app instead of one's library; no action writes),
`--layout NAME` (a layout for one run, not remembered), `--yaw`/`--pitch DEG` (turn the head at
launch), and `-AppleLanguages "(en)"` as two separate arguments to force English dates whatever the system's language. Never publish a
screenshot that shows anyone's files, apps, history or notes. Halliday keeps itself out of App
Nap while running (`ProcessInfo.beginActivity`): its window on the Mac is often hidden.

## Conventions

- **Every bug fixed and every feature added comes with an automated test, in the same change**
  (decided 2026-12-06), one that `make test` runs, so CI runs it on every pull request. For a
  bug: write the test, see it fail on the old behaviour, then fix; the test says which issue it
  guards. Put the decision where a test can reach it: Rust in `core/` (`cargo test`), or for the
  app a pure Swift type, no AppKit, compiled with its tests by a script (`tools/test-NAME.sh`
  with `tools/tests/NAMETests.swift`, as `ControllerPointerPolicy` is; a Python check of the
  source may pin that the app really asks the tested type, `test_controller_pointer_wiring.py`).
  `tools/run-app-tests.sh` runs every `tools/test-*.sh` there is, so a new script needs no
  listing; it names the few not run and why (bring them back, never add to them). A test no
  target runs is not a test: one failed unseen for days. What can only be seen on the headset
  is said plainly ("not tried on the headset yet") beside the automated part, never instead of
  it.
- **The headset check** (`make headset-check`; docs/release-checklist.md): what a unit test can't
  reach, the window server and the headset's window, run on a display of the headset's size
  (`--test-headset`, a synthetic recording). `--headset-check [quiet]` (`AppDelegate.runHeadsetCheck`)
  posts a real click and real keys through macOS (the keys only while Halliday's own window has
  the keyboard), opens the launcher, recenters, writes `[check] NAME: key=value` lines and quits;
  `tools/headset_check.py` judges the log, and its rules are tested in `make test`
  (`tools/test-headset-check-verdict.sh`). `--log-file PATH` sends a run's log there, the real
  logs untouched. A fault found on the headset that it could have seen gets a check there with
  its fix. Not a `tools/test-*.sh`: it needs a window server and takes the mouse, so CI never
  runs it. Its first run found `--test-headset` stopping Halliday at launch (the timer's
  handler inherited the main actor: Swift 6 traps at its first tick; `@Sendable` now), and its
  first whole run, with a headset connected beside the test display, that AppKit moves the
  headset's window onto the Mac's main screen at a change of displays
  (`_displayChangedSoAdjustWindows`) and nothing brought it back: the locked cursor over the
  bare desktop, the first click making another program active.
  `AppDelegate.keepHeadsetWindowOnItsDisplay`, a second after every change of displays, puts it
  back and locks the cursor to its middle again. Whether people met this outside the check
  (a change of refresh rate drops the display for a moment) is not known. The `[check] cursor:`
  line says what the window server has under the cursor (`halliday@LEVEL` or `other@LEVEL`,
  front to back): read it first when the click check fails. 11 of 11 on 2026-12-07.
- Protocol, tracking, math and timing code goes in Rust (`core/`). Apple framework code goes in Swift (`app/`).
- When porting from Monado, GAV or PSVR2Toolkit, say so in the file header and keep THIRD-PARTY.md in step.
  Don't copy GPL code. Never add Sony binaries or firmware.
- `reference/` holds other projects for reading only; nothing in the build depends on it. (Besides
  GAV, Monado, the OpenXR SDK and OpenVR's headers: Klepton and its MoltenVR fork, for ROADMAP W15.)
- The GitHub repo is on a personal account, not an organization.
