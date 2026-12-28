# Kaleido: rules for agents

Start with `docs/status.md`: what is done, what is next and what waits for the owner. Update it before you finish.

These rules apply to every file in this repository. A nested `AGENTS.md` may add rules, never relax them.

## Product

- An assistant at the top of the screen. macOS first; Windows and Linux follow its behavior and design. See `docs/platforms.md`.
- Built from scratch. Do not copy code from other apps.
- Nothing is written to the user's data without confirming a visible proposal, by click or Return.
- No agent request is approved without a click.
- The user's name, choices and weekly journal never leave the computer. The journal stores what kind of thing got done, never its content.
- Bringing the user back is earned by being useful: one brief a day and a weekly mosaic. No streaks, no guilt, no push for its own sake.
- News never disappears by itself: it stays in the inbox until dismissed. The island never closes because of a system dialog.

## Architecture

Hexagonal with Clean Architecture. Dependencies point inward only.

| Layer | Rust | macOS | May depend on |
| --- | --- | --- | --- |
| Domain | `crates/core/kaleido-domain` | Shared from Rust through `KaleidoCore` | Nothing in this repo |
| Application | `crates/core/kaleido-application` | `KaleidoPorts`, `KaleidoBoard` (what the widgets show), feature models | Domain |
| Infrastructure | `crates/adapters/kaleido-agents`, `crates/adapters/kaleido-brain`, `crates/adapters/kaleido-chat`, `crates/adapters/kaleido-discord`, `crates/adapters/kaleido-lyrics`, `crates/adapters/kaleido-music`, `crates/adapters/kaleido-studio`, `crates/adapters/kaleido-updates`, `crates/adapters/kaleido-voice`, `crates/adapters/kaleido-weather` | `KaleidoInfrastructure` | Domain, application ports |
| Entry points | `crates/entrypoints/kaleido-ffi`, `apps/desktop` for Windows and Linux | `Kaleido/App`, `KaleidoWidgets` (only `KaleidoBoard`) | Everything |

- Rules and entities shared by all platforms live in Rust, never twice. Native apps hold UI, operating system ports and their adapters.
- The domain has no I/O, no clock and no framework types. Pass time in.
- Every external system sits behind a port. Wire adapters only in the composition root.
- macOS is Swift. Windows and Linux are one app in Rust with Slint: `apps/desktop`, with its own `AGENTS.md`.
- UI is feature-based (`Features/<Name>`) plus Atomic Design (`DesignSystem/Atoms`, `Molecules`).
- Accounts and payments never enter this repository. The app works in full without them.

## Code

- English only: names, comments, documentation, commits and files.
- User-facing text is written in English in code and translated in `locale/languages/<code>/interface.json`. What people say lives in `commands.toml` next to it, never in Rust: `parser/` holds one grammar for every language.
- A new command needs a phrase in every language and an entry in every `examples.toml`. Mark a language as a draft until someone who speaks it has read it all.
- Languages and voices belong to the `kaleido-languages` repository; `locale/` is its copy. Change it there and run `scripts/sync-languages.sh`. Legal texts are never translated by a machine.
- Fix the root cause. No workaround without an issue that explains it.
- Inline comments: one line at most, and only for a reason the code cannot show.

## Documentation

Document every declaration that is not private, with the language's own tool:

| Language | Tool | Syntax |
| --- | --- | --- |
| Rust | rustdoc | `///`, `//!` |
| Swift | DocC | `///` |
| JavaScript, TypeScript | JSDoc, TSDoc | `/** */` |

Say what it guarantees, not what its name already says. One sentence is usually enough.

## Generators

Never hand-write a file that a tool can generate.

| Need | Use |
| --- | --- |
| Rust crate, dependency | `cargo new`, `cargo add` |
| Swift package | `swift package init` |
| Swift bindings, XCFramework | `scripts/build-core-macos.sh` |
| Interface keys | `scripts/sync-strings.sh`, then `scripts/sync-languages.sh back` |
| Languages and voices | `scripts/sync-languages.sh` |
| Entries of `examples.toml` | `cargo run -p kaleido-domain --example understand -- "<sentence>"` |
| Third-party licenses, after a dependency changes | `scripts/licenses.sh` |
| Helper of the large voices | `scripts/build-voice-macos.sh` |
| Packages for Windows and Linux | `cargo packager`, as `docs/desktop-port.md` says |
| Images to publish, and the release | `scripts/release-macos.sh` |
| Logos, icons, favicons | `swift brand/scripts/render.swift` |
| Web or Node project | The framework's official CLI |

Never edit generated output: `apps/macos/Generated`, `brand/out`, `dist`, lockfiles.

## Interface

- Follow the Human Interface Guidelines. Use system fonts, colors, controls and SF Symbols.
- Each piece owns one brand color (`design/tokens.json`): ember today, blush music, sun focus, sky presence, mint agents.
- The closed island and the top edge are always pure black. A theme tints only the bottom of the open island, and black is the default. The settings window is one sheet of Liquid Glass (`GlassSheet`); elsewhere glass is only for floating navigation.
- Animate with native SwiftUI APIs, use the values in `design/tokens.json`, and respect Reduce Motion.
- Ask for a permission when its feature is used, and say why.

## Before you finish

```bash
./scripts/check.sh
```

On Windows, `./scripts/check-windows.ps1`.

It must pass. Never weaken a test or a lint to get there.

## Git

- Sign every commit. Never bypass hooks. Never credit tools or AI.
- Commit or push only when the owner asks.

## Ways of working

- Study real references before designing a view, and name them. Never copy their code, assets or text.
- Never wait in a loop or block on a long command. Run it in the background and be told when it ends.
- Try models with short batches, of about a minute.

## Models and credentials

- A model never executes anything. It returns text or a proposal; `kaleido-domain` parses it.
- A new tool goes in `catalog.rs`: what a model may propose and how it is validated come from that single list. Name it by its result and give it a purpose of a few words: small models follow names more than explanations.
- The model reasons first, always. It says what result the user expects and which tool gives it, then what the tool needs; Kaleido checks the values and does it. Never put keywords, phrase lists or similarity to examples before or after that decision.
- The phrases of `commands.toml` are read only when no model is chosen or available. A model that fails is reported or replaced by the chosen provider, never by the phrases.
- When a request is misread, improve the instructions, the names, the purposes or the forms. The examples in `reason/rules.txt` are few, general and the same for every request.
- The model says which day and hour the user meant; the calendar is worked out in `reason/moment.rs`. A small model fills every field, so an optional value counts only with the user's words behind it.
- A model draws only with the pieces of `drawing.rs`: text, lists, tables, bars and choices. Each app paints them with its own controls, what is not understood stays as text, and a choice only sends its words when the user clicks it. An answer about copied text offers no choices.
- After touching `reason/`, take the exam: `KALEIDO_EXAM=1 swift test --package-path apps/macos --filter reasoningExam`. Report its number as it is, and never copy its phrases into the rules.
- Questions go to the one the user chose: the model of the computer by default, which sends nothing. Never fall back from it to a remote one.
- A remote model never receives the list of installed apps.
- Copied text is data: an answer about it is only text.
- The Discord permit lives only in the Keychain and goes only to `discord.com` and the local Discord app.
- The OBS password lives only in the Keychain and never leaves this computer. Going live always waits for a yes.
- Lyrics are off by default. A lookup sends the title, artist and length of a song, and nothing else. Never commit real lyrics.
- The weather is off until the user writes a town. A question sends coordinates rounded to two decimals, and nothing else. Never read the location, and never ask again before the service says so.
- What to record or read from the screen is picked by the user each time, in the system picker.
- Clipboard history is off by default, lives in memory and never reads what a password manager marks.
- An update is installed only after a click, and only with the signature of the running app. Looking for one is off by default and says nothing about the user.
- API keys live only in the Keychain and go only to the host the user chose. Never follow redirects with a key.
- Never read, store or ask for a Claude session or `setup-token`. Run the user's own unmodified `claude` instead.
- Text for `claude -p` must not contain a bare at sign: it would attach files.
