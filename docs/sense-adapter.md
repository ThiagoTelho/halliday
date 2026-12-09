# The controllers' own Bluetooth adapter (optional)

Status, 2026-12-08: the core's Bluetooth host and the app's use of it are in and were worn for
two sessions. The companion's Controllers section (below) shows the adapter and pairs
controllers with it; both controllers were paired through it on the real hardware the same day.
The adapter was pulled out and plugged in again with Halliday open: it was let go and taken
again, and both controllers came back by themselves (macOS took some seconds to show the
replugged adapter on USB; the log's `adapter: USB shows …` line tells that from a look that
missed it). A controller paired with the adapter no longer connects to the Mac by itself.

## Why

macOS holds two Sense controllers on its own Bluetooth at one report every 15 ms each (67 a
second), and no call from an app changes that. A controller's orientation between two reports
is then a guess, and a hand's place is predicted across more time than it needs to be. A USB
Bluetooth adapter that macOS has no driver for is left alone by it, and Halliday can drive it
itself: one controller then reports about 780 times a second, two about 400 times each.

Measured worn, the same song before and after (how far a pose given to the game was from where
the cameras then saw the hand; median, 9 in 10, 99 in 100):

| | the Mac's Bluetooth | the adapter |
|---|---|---|
| reports a second, each of two controllers | 67 | about 390 |
| pose error, cm | 1.9–2.2 / 6.4–7.8 / 12–14 | 0.6–0.7 / 2.0–2.3 / 4.2–5.0 |
| the solver's lean correction, median | about 8° | 5.5–5.8° |
| found by the cameras | about the same | 94.8 % and 96.7 % |

The adapter is an accessory, never a requirement: with none plugged in nothing of this runs,
and the controllers on the Mac's Bluetooth behave exactly as before.

## What is supported

Adapters built on Realtek's RTL8761B (`adapter/usb.rs` `KNOWN`: the TP-Link UB500 and Realtek's
own ids). It must be plugged into the Mac directly: among USB hubs the link dropped at 1.5 m.

What to buy: the TP-Link UB500 is recommended (the one all of this was developed and measured
with); any adapter built on the RTL8761B (also written RTL8761BU) should work. No other chip is
supported yet: each family needs its own start-up and firmware load.

Halliday says whether it recognizes what is plugged in (`adapter/usb.rs` `look`, `kind`:
descriptors only, nothing opened): no USB Bluetooth adapter, one it drives, or a Bluetooth
adapter (USB class E0/01/01 on the device or an interface) it has no support for, which is
left alone and named by its USB id so it can be reported.

## In the companion

The Controllers section (`ControllersPane`; `halliday --companion-controllers-snapshot OUT.png
[absent|unsupported|ready|pairing|failed]` draws it offscreen with made-up controllers, and
`make smoke` does):

- **Controllers**: each one's battery, which radio it is on and how many reports a second.
- **Bluetooth adapter · optional**: that Halliday works without it and what it adds; its
  status, what is plugged in, whether Halliday recognizes it, what to do when it doesn't or
  when the adapter fails; the recommended adapter and the chip to look for.
  A "Look again" button while it isn't ready (the look runs by itself every two seconds; the
  button also tries again an adapter given up on after three failed starts). The log says
  `adapter: USB shows …` at every change of what is plugged in.
- **Pair a controller with the adapter**: the steps, the button (a search of 60 s), each
  hand's pairing with Forget, and how to go back to the Mac's own Bluetooth.
- **Without the adapter**: pairing with the Mac itself, and a button to its Bluetooth settings.

All of its wording is `SenseAdapterGuide`'s and `SenseAdapterSummary`'s (`SenseLink.swift`,
pure, tested by `tools/test-sense-link.sh`).

## How it works

- `core/halliday-core/src/adapter/`: `hci.rs` (the adapter's commands, events and data
  packets), `realtek.rs` (the firmware an RTL8761B needs at every power-up, cut into the pieces
  its download command takes; after Bumble's `rtk.py`, Apache-2.0), `host.rs` (the Bluetooth
  host itself, a state machine with no I/O: start-up, the paired controllers' keys, links,
  the lead of each link, encryption, L2CAP, the two HID channels, pairing by "just works"),
  `usb.rs` (the adapter on USB and the three threads that run a host on it). Exposed as
  `halliday_adapter_*`.
- The app: `SenseAdapter.swift` (the handle), `SenseLink.swift` (pure: each link's LED timing,
  and when the adapter is taken or let go), and in `SenseControllers.swift` a look every two
  seconds for an adapter plugged in or pulled out. The companion (`ControllersPane`) shows
  `SenseAdapterSummary` and asks through `setAdapterPairing` (a search of 60 s for controllers
  in pairing mode) and `forgetOnAdapter`. A controller on the adapter is a `Device`
  like one on the Mac's Bluetooth, with the same calibration, reports, LEDs and vibration; a
  hand is whichever link connected it last.
- The firmware is Realtek's, redistributable, as the linux-firmware project carries it:
  `tools/fetch-adapter-firmware.sh` takes it pinned by tag and fingerprint into
  `reference/adapter-firmware/` (never committed), and the Makefile puts it in the bundle
  (`Contents/Resources/adapter/`) with its licence. `make release` refuses a bundle without it.
- The paired controllers' keys are kept in
  `~/Library/Application Support/Halliday/Controllers/adapter-pairings.txt`, readable by the
  user only. Addresses and keys are never logged.

## What the real hardware taught

- The adapter must lead both links. As the follower on two links it left a 24 ms hole every
  44 ms. The lead is asked for once a link is encrypted, and again while the link is busy.
- A paired controller that reconnects looks into the host's service directory (SDP) at once,
  before anything is encrypted, and hangs up when that channel is refused. The host answers
  every search "nothing found".
- A channel a controller asks for before its link is encrypted is told to wait, not refused.
- A freshly plugged adapter has no USB configuration chosen; the host chooses the first.
- The first command of a start may fall on an adapter not yet awake: the reset is sent again.
- A long event arrives in many small USB packets, and a read that times out in the middle must
  keep what it got (rusb's own reads throw it away, and every event after is misread).
- The LEDs' pulses must sit about 1.5 ms earlier than through the Mac's Bluetooth
  (`SenseLink.ledOffsetMs`: 0.8 ms against 2.3): with the Mac's offset the cameras saw almost
  no light and hands were lost all the time. One offset for both hands is enough as far as play shows: each hand's lights are
  as steady in size over a session as through the Mac's Bluetooth (ROADMAP W11, 2026-12-08).
- When Halliday quits it ends the links, and the controllers switch off by themselves.

## Open

- Holes of 24 ms in one hand's reports, about three a second in stretches, on either link
  (1.2 to 1.7 a second in two captures of play, 3 to 4 % of the time). A hole is real (the
  controller makes a report only when it can send one). What the captures show (2026-12-08):
  the holes of a hand come 345 ms apart, give or take 15; inside a hole the other hand sends
  16 to 18 reports, twice its usual rate; a hole follows no report sent to the controller.
  So the adapter stops polling one link and gives the other every slot, for the length of
  a link's default poll interval (40 slots, 25 ms): what an adapter does with a link whose
  controller had nothing ready at a poll, which a controller filling its reports on a clock
  of its own would give on a steady beat. Halliday now asks the adapter to poll each link
  at least every 2.5 ms (HCI QoS Setup once a controller is announced, `POLL_LATENCIES_US`
  in `host.rs`; refused, the next figure up to 10 ms, then the adapter's default; the log's
  "a link is polled at least every … ms" is the adapter's answer). **Not tried on the
  hardware yet**: whether Realtek's firmware turns the figure into the poll interval, and
  whether the holes go, is to be seen with `halliday-probe adapter`, which prints each
  hand's holes a second, with and without `HALLIDAY_ADAPTER_QOS=0`.
- A controller paired with the adapter no longer connects to the Mac by itself (tried
  2026-12-08): it is paired with the Mac again in the Mac's Bluetooth settings.

## Flags

`--no-sense-adapter` (leave an adapter alone for a run), `--adapter-keys FILE`,
`--adapter-firmware DIR`, `--led-offset MS` (one offset for both links). `HALLIDAY_ADAPTER_QOS=0`
in the environment leaves the links at the adapter's own poll interval. `halliday-probe
adapter [-s SECONDS] [--pair] [--firmware DIR] [--keys FILE] [--forget]` runs the host without
the app and prints each controller's reports and holes a second; `HALLIDAY_ADAPTER_TRACE=1`
adds the commands sent and each event's first three bytes.
