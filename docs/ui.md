# Halliday's interface: Night Glass

Halliday draws its own interface in VR. The layout follows what people already know from standalone
headsets: panels in an arc around the user, a bar under each panel to move it, a dock below, and a
pointer beam ("saber"). The look is Halliday's own, called **Night Glass**. No other company's
visual design, icons or names are copied.

Design reference: a private design canvas (boards below), not published with the repo.
Boards 1–5 are the first round. Boards 6–9 are round 2, the production pass (real glass, every
state, panel states, motion), approved by the user on 2026-11-10 and built in bulk 5. Boards 10–11
are round 3 (the home state and window layouts), approved and built in bulk 6b. Both bulks were
passed by the user on 2026-11-10.
Propose visual changes there first; this file and `NightGlass.swift` follow it.

## Units: dmm

Sizes are in **dmm**: one millimeter seen from one meter away. A size in dmm is an angle
(1 dmm ≈ 0.057°): it says how big something looks at the distance it was designed for. The dock is
sized for 1 m and the bars of a panel for the default panel distance (1.4 m).
`NightGlass.meters(_:at:)` converts; `VRPanel` draws its texture in dmm units at
2 pixels per dmm (`VRPanel.pixelsPerDmm`).

| Element | Size (dmm) |
|---|---|
| Center panel | 960 × 600 |
| Side panels | 640 × 600, 2° gap in the arc |
| Dock buttons | 64 |
| Toolbar buttons, tabs | 40–44 |
| Smallest target | 40, with 8 between |
| Panel bar handle | 140 × 10 (hit area 180 × 40) |
| Text | display 28, title 20, body 16, label 14, caption 12 (never smaller) |

Panels keep their size in meters: the panel distance setting and dragging move them for real, so a
panel farther away looks smaller (decided 2026-11-09, after size compensation made the distance
slider look like it did nothing on a monitor). Halliday's own bars are sized in dmm for the default
distance and then scale with their panel.

Placement: panels 1.4 m away (the panel distance setting, 0.8–3 m), about 2° below eye level
(`WindowManager.arcDrop`; higher when a tall window's bar would enter the dock's band); dock 1.0 m
away, 27° below (clear of the panels' lower edge). Starting values, to be tuned on the headset.

## Color and materials

| Token | Value | Use |
|---|---|---|
| Glass | `#14161E` at 60% (78% for large panels full of text: file browser, settings) over the place behind it, blurred | panel surfaces; hairline edge (white 12%), a light top rim and an edge light along the top; a soft shadow around it. Over a window the tint is denser (see "Real glass") |
| Warning | `#F0A04B` | something couldn't be done, a limit was reached, a field with no match |
| Text | `#F2F3F7` | primary text and active icons |
| Secondary | `#A9AEBD` | captions, idle labels |
| Accent | `#8AB4FF` | focus, the saber, "open" dots, hover edge of windows |
| Private | `#B69CFF` | private tabs only |
| Hover / press | white 13% / 26% (buttons 16% / 28%, rows 10% / 22%) | control under the saber / while pressed |
| Lifted | white 13% | active tab, selected segment |
| Chip | `#ECEEF4` at 96%, text `#16181F` | tooltips: the one light surface |

Shape: panels radius 28, controls full pill, cards radius 14.

## Real glass

Built in bulk 5 from design board 6. A panel tells the renderer where its glass is
(`VRPanel.drawGlass`, or `declareGlass` for a glass it draws itself); the scene shader then:

- shows the **place behind it blurred** on the glass: the coarse levels (about level 5) of the
  place's 360° picture (the baked places have mipmaps, images have them), or the plain sky
  for Grid and Focus, a little more saturated. Only the place is blurred: a window behind a panel
  stays sharp under a denser tint (three quarters of what the tint let through is taken away), so
  text on the panel never fights what is behind;
- drops a **soft shadow** around the glass on whatever is behind (about 34 dmm wide, 10 dmm down, at
  most 45%); Mac windows get one around all of them (`QuadLayer.castsShadow`);
- never uses CoreGraphics shadows (tens of ms per redraw).

Over a video that surrounds the viewer there is no blur, only the tint.

## Controls and states

Built from design board 7; the drawing is in `Controls.swift` and every panel uses it, so a control
looks and behaves the same everywhere.

| Control | Rest | Hover | Pressed | Disabled |
|---|---|---|---|---|
| Icon button (`iconButton`) | symbol `#D2D6E2`, no fill (`backed`: white 8%; `selected`: white 13%) | white 13%, symbol white, 6% larger | white 26%, a little smaller | symbol `#5E6475` |
| Button (`button`) | white 9% | white 16%, 3% larger | white 28%, smaller | white 4%, text `#5E6475` |
| Main action (`kind: .main`) | accent 20%, accent text | accent 36%, white text | accent, dark text | as above |
| Row or card (`row`) | nothing (or a faint fill) | white 10% | white 22% | — |
| Selected row | accent 20% with a 1.5 accent ring | | | |
| Text field | black 32% | black 42% | focused: `#0E0F15` with an accent ring (`focusRing`; amber when there is no match) | |
| Slider, toggle, segmented | `slider`, `toggle`, `segmented` | knob grows | accent halo around the knob | |

A busy button keeps its size and shows a spinner in place of its symbol (`busy:`).

Every panel has four moments (design board 8): **content**; **loading**, in the shape of what is
coming (`skeleton`, `skeletonRows`), breathing; **empty**, which says what belongs here and offers a
way to get it; and **error**, which says what happened in plain words and offers the one thing to do
next (`message(… action:, problem:)`). `--panel-state loading|empty|error` shows them in the file
browser. Notices come in three kinds (`NoticePanel.Kind`): information, a warning (amber, and it may
carry a button: "8 windows fit in VR · Choose one to send back") and progress (a spinner: "Opening
Notes", until the window is here).

## Motion

Built from design board 9. Three speeds (`Motion` in `Renderer.swift`), driven per frame, never by
timers:

| Speed | Time | Used for | Where |
|---|---|---|---|
| Quick | 120 ms | hover and release of controls (the panel's picture cross-fades: `setNeedsDisplay(fade: true)`), a window's hover glow, the saber between idle / over a target / pressed (its ring closes into a dot) | `QuadLayer.previousTexture` / `fade`, `hoverAmount`, `Renderer.saberEnergy` |
| Standard | 220 ms | panels, notices, the dock and video controls arriving and leaving: a fade, growing from 96% | `QuadLayer.shown` / `presence`, `VRPanel.isShown` / `isVisible`, `AppDelegate.shown(_:_:)` |
| Travel | 420 ms, ease in-out | windows sliding to new places in the arc when one joins, leaves or is dragged out; panel distance; recentering: windows, dock and open panels glide to the new front, turning around the viewer | `QuadLayer.glide` / `settle`, `VRPanel.glide(around:)`, `WindowManager.arrange` |

Rules: a press shows at once (no fade); what follows the hand follows it 1:1 (a dragged window, a
slider, a list) and eases only for the others; a new destination takes over mid-way; a layer's
`position` is always where it is going (pointer tests and attached bars use the destination) and
`rendered` is where it is drawn; nothing overshoots; the world never moves. A change of place dips
the old one to black and brings the new one up (`Renderer.setEnvironment`); dimming eases.
**Reduce motion** (Settings) keeps the fades and removes growing and gliding (`Motion.reduced`).

Also animated (2026-11-10): toggles slide and segmented controls move their selection
(`VRPanel.eased`, quick); the page buttons of lists and grids cross-fade to the new page (a glide
while scrolling redrew the whole panel every frame and smeared at 120 Hz: it waits for a GPU
version); a change of layout moves and resizes the windows together, their bars fading meanwhile;
the caret blinks (on 0.6 s of every 1.06 s, solid after each keystroke);
going into or out of a video, a picture around the viewer or a VR page fades the view up from
black in 0.4 s (`Renderer.fadeScene`).

Not animated yet: Halliday fading in at launch and out at quit, Mac windows leaving VR (their
picture is gone before they could fade), sliders easing to a clicked value, tabs moving, the
suggestions unfolding (ROADMAP W12 C.4).

## Sound

`Sounds.swift`: eight short tones made from sine waves (no audio files): the pointer landing on a
control (very quiet, at most one every 70 ms), press, release, a panel opening and closing, a
notice, a problem, a key. Played on the Mac's sound output for now; the "Sounds" slider in Settings
sets their level (0 is off). `--mute`, and the scripted snapshot modes, are silent.

## The saber

A beam from its origin to where the pointer lands: a near-white core about 2 mm thick, an accent
glow around it that fades along its length, and a ring where it meets a surface.

| State | Look |
|---|---|
| Idle (pointing at nothing) | faint, fades out by 1.6 m, no ring |
| Over a target | brighter; ring with a center dot; the target shows its hover state |
| Pressed | brightest; the ring closes to a dot; the action fires on release |
| Grab | the panel's handle turns accent and the panel follows the beam |

With the mouse there is no hand, so the beam fades in toward its end instead of starting bright.
Origin: below the chin while the pointer is the mouse; a controller's tip once the Sense
controllers work (W11.E). Only the origin changes.

## Windows and recentering

Mac windows are shown with rounded corners and anti-aliased edges (the scene shader cuts each layer
with a rounded-rectangle distance; `QuadLayer.cornerPixels`). The window under the pointer glows: a
soft accent halo outside it and a thin line of light on its edge; there is no drawn outline.

Recentering brings the interface to where the user looks (`AppDelegate.recenterUI`); it never turns
the user. Holding the recenter button (R; a controller button later) for 0.8 s does it from
anywhere, with a ring filling in the middle of the view (`Renderer.recenterProgress`).

## Placement

Where windows go is decided in one place, `WindowManager.arrange` (geometry in `Placement.swift`):

- **The arc**: windows side by side at the panel distance, left to right in the order kept in
  `arcOrder`. A new window goes in where the user is looking, or just right of the window of the
  same app that opened it; the others slide apart.
- **Rows**: a row wider than about 200° sends its outermost windows to a row above, leaning toward
  the user.
- **The dock's band** (`ReservedZone`): no window or window bar enters it. A window in the arc above
  the dock sits higher by what its bar needs; a dragged window stops at the band.
  Halliday's own panels keep out of it too (`OverlayPlacement`, `AppDelegate.overlayBelow`): a
  panel goes at its own angle below eye level, or higher when it is tall enough for its lower
  edge to come within 20 mrad of the band. The dock is nearer and drawn over panels, so a tall
  one (Settings, 920 dmm) ran down behind it and its bottom rows could not be pointed at.
- **Hand-placed windows** stay where they were put. The arc leaves room around the ones at about its
  distance; one dropped on another settles beside it; a remembered place that is taken, or inside
  the band, is not used.
- **Order**: Halliday's panels and the dock are drawn over windows, notices over everything
  (`QuadLayer.tier`); within a tier, far to near.
- **The dock and the keyboard** keep their offset from the head and glide back once they are more
  than 12 cm from where that offset puts them (`AppDelegate.follow`); a change of mode recenters
  everything.
- **Not in the model yet** (ROADMAP W12 E.2): the dock, keyboard, notices and overlay panels still
  place themselves (`VRPanel.place`, `AppDelegate.overlayDistance`).

- **Layouts** (Windows panel): Arc, Side by side, Focus and Grid scale the windows in VR (the
  real windows keep their size); the one in use is the large one. Remembered per set of apps.
- **Free places while dragging**: dashed outlines left, middle and right of the arc and above it,
  lit within about 10°; dropping over one settles the window there.

## Home

Shown while nothing is open (`HomePanel.swift`, board 10): time and date, favourites (up to seven,
pinned by holding an app in the launcher), and up to four "continue" cards. 1.6 m, 6° above eye
level, 840 dmm wide; it fades when anything opens and follows the user like the dock.

## On a monitor: desktop view

Without the headset, Halliday shows the **desktop view**: one undistorted view (about 95° across)
at the window's own resolution. The headset's real output (both eyes, lens-warped) squeezed into a
window is blurry by nature; P switches to it for debugging (`--headset-view` starts in it).

## Quality bar

Set by the user on 2026-11-09: Night Glass must look and feel like the interface of a shipping VR
product, not a working prototype. The work is W12 in [ROADMAP.md](ROADMAP.md). A component is done
only when all of this holds:

- **It never misses.** A press always does something visible within one frame; a click fires even
  with a small slip (24 dmm); every control is at least 40 dmm with its padding and counts 8 dmm
  around it; the frontmost panel under the pointer takes it, and nothing behind does.
- **Every state is designed**: rest, hover, pressed, focused, disabled, loading, empty, error.
- **Nothing changes in a single frame**: panels open and close, hover and press ease (120–200 ms),
  and so do transitions between scenes, windows joining or leaving the arc, lists, the saber and
  every other state change (ROADMAP W12 C.4a–e). Motion is interruptible and can be reduced in
  Settings.
- **It reads as a material**: glass with the scene blurred behind it, a soft shadow, clean edges at
  any angle and distance.
- **It belongs to the whole**: the same grid, paddings, radii, icon weight and type rules as every
  other panel, and a place in the composition of the full scene.
- **It was approved on the canvas first**, in all its states, before being built.

State on 2026-11-10 (bulks 5, 5b and 6b passed by the user): real glass, shadows, one set of
controls with every state, panel moments, motion at three speeds, sounds, placement, layouts and
the home state are built. Known gaps: curved panels and the composition review (C.7), the motion
listed under "Motion", one grid and set of paddings checked panel by panel and text sharper than
CoreText at small sizes (C.5), sound placed in space, the placement model for the dock, keyboard,
notices and overlays (E.2), the window in use coming forward (E.6).

## Environments

The user should stand somewhere, not in a void. Three kinds, described with their costs in
[ROADMAP.md](ROADMAP.md) (W12.D): 360° images, procedural scenes in Night Glass's own style, and
modeled 3D scenes with baked lighting. Built so far: Dusk (the default), Terrace, Focus and the
original Grid; from board 13, Sea (a moon and its path on a slow swell), Dunes (big dunes at first
light around a small flat), Forest (a clearing ringed by conifers, with fireflies), Snowfield
(snow to low hills under an aurora) and Deep space (stars, a nebula and a small planet; no floor);
from board 12 (option A), the Pavilion, the lounge: a polished floor 60 m across on a summit, under
a roof 15 m up with a round opening, on eight slender columns, above a sea of clouds at dusk with
peaks rising out of it (the far view is baked; floor, roof and columns are traced live by
`pavilion` in the scene shader, so they hold still as the user moves and walks);
plus any 2:1 image or 3D scene in the Environments folder (`Environments.swift`; the shader
functions are under "Environments" in `Shaders.swift`, and `Renderer.bakeEnvironment` paints every
procedural place but Focus and Grid into a 360° picture a strip per frame). What must move faster
than the bake refreshes (the sea's glints, the fireflies, sand blowing off the dunes) is drawn live
over it in `liveTouches`, kept to the pixels where it can appear; the fireflies' positions are
worked out once per frame on the CPU (`Renderer.fireflies`). Each place has one thing that slowly
moves and is dark behind the panels. Every environment has a dimmed variant for
video and stays calm enough for hours of use; panels taking a light color from the place is still
to do (ROADMAP W12 D.5).

## Code

- `NightGlass.swift`: tokens and drawing pieces (glass, fills, text with `tabular:` digits for
  numbers that change in place, SF Symbols, chip).
- `Controls.swift`: every control and every panel moment (see "Controls and states"). New panels
  use these; a panel never draws a button of its own.
- `Sounds.swift`: interface sounds.
- `VRPanel.swift`: base class of Halliday-drawn panels (2 texture pixels per dmm; a changed panel
  is redrawn once before the next frame, reusing its bitmap and texture; the glass is drawn once in
  `drawBackground` and copied in; text lines and symbols are cached in `NightGlass`; no CoreGraphics
  shadows. A large panel redraws in about 2–4 ms; `--ui-log` prints draw and upload times); controls are declared while drawing;
  `hover` / `press` / `release` take a world ray. A panel that shows a spinner or a skeleton is
  redrawn about 30 times a second while visible (`animates`).
- `WindowPicker.swift`: the Windows panel, with the layout bar (`WindowManager.setLayout`).
  `Placement.swift`: the placement geometry (`ViewRect`, `ReservedZone`, `ViewGeometry`) and
  `SlotPanel`, the free places shown while dragging. `Notice.swift`: notices. Panels that must be in front of
  everything are placed with `AppDelegate.overlayDistance`.
- `KeyboardPanel.swift`: the virtual keyboard (0.85 m away, 31° below eye level, in the dock's
  place). Keys act on press. `AppDelegate.keyboardTyped` routes text to the field being edited or
  to the app of the window in use (`postKey`).
- `SettingsPanel.swift`: the full settings. Launcher, Windows panel, file browser and Settings are
  exclusive.
- `AppLauncher.swift`: the Apps panel (Halliday's own apps, then the Mac's; typing filters).
  Launcher, Windows panel and file browser are exclusive (`AppDelegate.closeOverlays`).
- `Dock.swift`: the dock.
- `PhotoViewer.swift` (Photos and its bar), `NotesPanel.swift` (Notes), `FileBrowser.swift`
  (Videos and Files), `ClockPanel.swift` (Clock), `MusicPanel.swift` (Music): the built-in apps,
  drawn with the same controls and panel moments. `HomePanel.swift`: the home state.
- `PanelBar.swift`: the bar under every window: ✕ closes the window for real, ↩ sends a Mac window
  back to the desktop, and the grab handle (drag to move, scroll for distance, two clicks to return
  to the arc).
- `ResizeHandle.swift`: the arc at a window's corner (shown by `AppDelegate.updateResizeHandle` when
  the pointer is within 34 dmm of the corner); hold and drag to resize the real window.
- `BrowserSettings.swift`: the browser's own settings, attached to the right of its window
  (`VRPanel.attach(rightOf:)`). Dragging lives in `AppDelegate` (`beginDrag` / `continueDrag` / `endDrag`) and places
  the window through `WindowManager.place` (`MacWindow.placement`: pose and scale).
- `Settings.swift` (UserDefaults: mode, panel distance, dimming, environment, pointer speed,
  sounds, reduce motion, the browser's settings) and `QuickSettings.swift` (the
  panel above the dock, opened from its first button, the gear; sliders use `VRPanel.onDrag`). `AppDelegate`
  applies them (`applySettings`, `anchorIfNeeded`); `WindowManager.anchor` moves the arc.
- `FileBrowser.swift`: the Videos and Files panel (1.3 m away): places, folder list with
  thumbnails, scrolling through `AppDelegate.scrolled`.
- `VideoControls.swift`: the player's bar (1.1 m away, 20° below eye level). `AppDelegate` hides it
  and the dock while a video plays and the pointer rests (`lastPointerActivity`).
- `BrowserBar.swift`: the browser's tabs, toolbar and address bar, attached above the page
  (`VRPanel.attach(above:)`), as wide as the page. Suggestions hang below it over the page
  (`VRPanel.extraSurface`, `QuadLayer.sortBias`); the same field finds text in the page. The address bar is typed with the Mac keyboard
  while Halliday has the keys (`AppDelegate.typed`, ⌘V through `HeadsetView.paste`).
- `Shaders.swift`: the environments, the saber and its ring, the glass blur and shadows,
  premultiplied blending of layers, which `Renderer.render` sorts by tier and then far to near.
