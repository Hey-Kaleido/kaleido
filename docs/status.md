# Where the work stands

Read this first in a new session, then `AGENTS.md`. Keep it short: replace what is no longer true instead of adding to it.

Last updated: 2026-12-27.

## Now

- macOS is at 0.3.2, published.
- **The next job is one app in Rust with Slint for Windows and Linux**, in `apps/desktop`. macOS stays in Swift. The steps are in [desktop-port.md](desktop-port.md).
- `apps/desktop` has every view of macOS except the wallpaper, the mirror, the widgets and the calendar: ask, day, music, lyrics, mixer, computer, agents, notices, strips, settings and welcome. Pictures: `cargo run -p kaleido-desktop -- --snapshots <folder>`.
- Its adapters for Windows and Linux (player, sound, apps, clipboard, secrets, switches, voice, towns) are written and pass clippy for both targets from a Mac. **Nobody has run them.** Linux was checked with stand-ins for the C libraries, so it has not been linked either.
- Its voice needs a download: it does not use the voices of the system. Without speech to text, its switch says every answer out loud, not only those asked by voice.
- Still different from macOS: the mark does not travel from the closed island to the open one, and the last line of the lyrics does not fade.
- Kaleido knows who it is, who made it and the user's name: `crates/kaleido-domain/src/soul`. Only a model on this computer reads the name; a remote one writes `{name}` and Kaleido fills it in. Copied text is fenced, and while a model remembers it, whatever it proposes waits for a yes.
- After touching `soul/`, take its exam and read the answers: `KALEIDO_EXAM=1 swift test --package-path apps/macos --filter soulExam`. The model of Apple sometimes refuses to answer.
- The natural voice is Supertonic 3. Supertonic 2 stays only for who has it.
- The commands that connect each agent are written for Windows too, and tested as text. Nobody has run them on Windows.

## Never run on Windows

`check-windows.ps1`, `apps/desktop`, the named pipe of the agents and the Discord crate. From a Mac only `cargo clippy --target x86_64-pc-windows-gnu` has passed.

## Rules still in Swift

The app for Windows and Linux needs these too, so move them to Rust and delete them from Swift. The core must be rebuilt and checked on a Mac afterwards.

| Where | What |
| --- | --- |
| `AssistantModel.execute` | Which outcome each command has. Those of the system tools are already in Rust |
| `IslandShape` | The outline of the island. It is drawn on every frame, so measure before moving it |

Already in Rust: how each agent is opened, where music is looked for, long counts, whose recording is stopped, the days to read, silent call failures, the apps of the mixer, the greeting and the leaves of the mark.

Not read yet with this in mind: the models of `Brain`, `Chat`, `Desktop`, `Music`, `Recording`, `Updates` and `Voice`, and `AppModel`.

## Waiting for the owner

- Windows: calendar, speech to text, and the certificate. See the decisions in [desktop-port.md](desktop-port.md).
- Issue 2: hear a spoken answer on a real Mac.
- Issue 3 and notarization: a membership in the Apple Developer Program.
- A native speaker for each draft of [languages.md](languages.md).

## Good to know

- The site and the videos live in a private repository. Accounts and payments do not exist yet and will not enter this one.
- The release certificate must never change: users would lose their macOS permissions and updates would stop.
- UniFFI is on 0.32, chosen for a C# app that was dropped; it can go up again. Its Swift does not compile in Swift 6, so `build-core-macos.sh` runs `scripts/sendable-bindings.pl`.
- `check.sh` passed only if its last line is `All checks passed`.
- `sync-languages.sh` needs bash and rsync, so run it on a Mac.
- Do not run `cargo fmt`: the Rust code does not follow its default style.
- Never use up a real user's data to test: set `KALEIDO_SOCKET` in a debug build to run apart from the installed app.
