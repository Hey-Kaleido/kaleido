# Kaleido for Windows and Linux: rules for agents

These rules add to the `AGENTS.md` of the root. The order of work and the map of every piece are in `docs/desktop-port.md`.

## Goal

The same product as macOS, with the same look: one app in Rust for both systems. macOS stays in Swift.

## Architecture

| Layer | Where |
| --- | --- |
| Domain, application | `crates/`, used directly. Never through `kaleido-ffi` |
| Interface | `ui/`: Slint, by feature (`ui/features/<name>`) plus Atomic Design (`ui/design/atoms`, `ui/design/molecules`) |
| Feature models | `src/features/<name>`: turn the state of the core into what the interface shows, without types of the system |
| Infrastructure | `src/platform/windows`, `src/platform/linux`: one adapter per port |
| Composition root | `src/main.rs` |

- Slint only. No web view, no C#, no WinUI, no GTK.
- A rule belongs in `crates/`. If Swift has one that this app also needs, move it to Rust and delete it from Swift.
- Any change in `crates/` must keep macOS working.
- `#[cfg]` of a system appears only in `src/platform`. A port a system does not have yet says so; it never pretends to work.
- The app also opens on a Mac, only to look at the interface while working. It is never released there.

## Interface

- Sizes, colors and springs come from `design/tokens.json`. Compare each view with its picture in `docs/reference/macos`.
- The font of the system. Icons with an open license, kept with it. Never ship Apple or Microsoft fonts, nor SF Symbols.
- The closed island and its top edge are pure black, on the main display, at the top center.
- Slint has no springs: `src/motion.rs` works them out and the interface follows. Respect the animation setting of the system.
- A motion without end uses `Clock`, never `animation-tick()`: that one paints the whole window on every frame of the screen. Stop it when nobody can see it.
- Support keyboard, high contrast, Narrator and Orca.
- The island never takes the focus unless the user opens it to write, and it hides behind full-screen apps.

## Data

- Secrets live only in Credential Manager or the Secret Service. Everything else goes in the user's own data folder, readable only by them.
- Never ask for administrator rights.

## Before you finish

`./scripts/check.sh`, or `./scripts/check-windows.ps1` on Windows. It must pass. Say what was tried by hand on each system and what was not.
