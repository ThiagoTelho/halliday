# Contributing to Halliday

Help is welcome: code, a report of what happened on your Mac, a game or app that does or doesn't
run, a place to stand in, a fix to the docs. This page says how to build Halliday, what a change
needs before it can be merged, and the few rules that are not negotiable.

## Ways to help

- **Tell us what happened.** A bug report with the log is worth a great deal: Halliday runs on
  few Macs so far, and most faults show only on a headset. Use the issue forms.
- **Report a game or an app.** Whether a Windows VR game or a Quest app runs, and how, with its
  engine and graphics API. The compatibility form asks for what is needed.
- **Pick up an issue.** Those labelled `good first issue` are self-contained; `help wanted` are
  larger. Say in the issue that you are taking it, so two people don't.
- **Propose something larger.** Open an issue first and describe it. Halliday has firm ideas
  about privacy and about its interface ([docs/ui.md](docs/ui.md)); agreeing on the shape before
  the code saves everyone's time. Changes to how the interface looks are agreed on a drawing
  before they are built.

## Build and run

An Apple Silicon Mac with macOS 14 or later, the Xcode Command Line Tools and Rust (the version
in `rust-toolchain.toml`; `rustup` installs it by itself). No Xcode project and no Homebrew
package is needed for the app itself.

```sh
make            # the Rust core and build/Halliday.app
make run        # run it in a window on the Mac's screen: no headset needed
make open       # run the .app through macOS, so permissions belong to Halliday
make lint test smoke   # what CI runs: do it before you push
```

Without a headset Halliday runs in a window, the mouse looking around, and nearly everything
can be worked on that way. `halliday-probe synth FILE` makes a recording of a head looking
around, and `--replay FILE` plays one. [CLAUDE.md](CLAUDE.md) is the map of the code and of
every debug flag; [docs/PLAN.md](docs/PLAN.md) the architecture; [docs/ROADMAP.md](docs/ROADMAP.md)
the working notes of each workstream.

## What a change needs

1. **A test, in the same change.** Every bug fixed and every feature added comes with an
   automated test that `make test` runs, so CI runs it on every pull request. For a bug, write
   the test first and see it fail. Put the decision where a test can reach it: Rust in `core/`,
   or for the app a plain Swift type compiled with its tests by a `tools/test-NAME.sh` script
   (any script of that name is run; `tools/test-controller-pointer-policy.sh` is a model).
2. **`make lint test smoke` passing.** CI runs them on every pull request; `main` only changes
   through one.
3. **The docs in the same change.** CLAUDE.md and the notes in `docs/` describe the code as it
   is: a change that makes them wrong corrects them.
4. **Say what you could not try.** If a change touches the headset path (display, input,
   tracking, controllers) and you have no headset, say so in the pull request: "not tried on
   the headset". That is fine and expected; it tells the maintainer what to try before a
   release. `make headset-check` runs the path on a display of the headset's size without one
   (it takes the mouse and keyboard for about 15 seconds; `QUIET=1` for the part that doesn't).

## Rules

- **No network connection of Halliday's own.** No analytics, telemetry, crash reporting or
  remote logging, ever. `tools/check-privacy.sh` (part of `make lint`) lists every place that
  may reach the network and fails on a new one; a new one needs a real reason from the user's
  own action, an entry there and a line in [PRIVACY.md](PRIVACY.md).
- **Nothing in the code names an app.** A fix found on one game or app is a general mechanism
  or a setting; what only one app needs is a setting in that app's own folder or an
  [extension](docs/extensions.md). No app's name, package or content in code, docs, commit
  messages, issues or pull requests. In a report, describe an app by its engine and what it
  does; Halliday's logs already replace app names with "Game N".
- **Nothing personal.** No names, files, rooms, serial numbers or screenshots of anyone's
  desktop, apps, history or notes. Camera frames from the headset show a person's room: never
  attach them. Screenshots are made from sample data (`--sample-home`, `--sample-games`).
- **Licences.** Code ported from another project says so in the file's header and in
  [THIRD-PARTY.md](THIRD-PARTY.md). No GPL code, and no Sony binaries or firmware.
- **The mouse's event tap.** While it is on, every input event on the Mac waits for it. The
  rules in CLAUDE.md ("Safety rules, non-negotiable") are there because a bug in it once
  forced a hard restart; read them before touching `MouseOwner.swift`.

## Where code goes

Protocol, tracking, maths and timing in Rust (`core/`); anything that uses Apple's frameworks
in Swift (`app/`). `reference/` holds other projects for reading only: nothing builds from it.

## Licence

Halliday is MIT. By contributing you agree that your contribution is too.
