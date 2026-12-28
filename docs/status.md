# Where the work stands

Read this first in a new session, then `AGENTS.md`. Keep it short: replace what is no longer true instead of adding to it.

Last updated: 2026-12-27.

## Now

- macOS is at 0.3.2, published.
- **The next job is Windows**, in this same repository and on a real PC, not a fork. Start at step 1 of [windows-port.md](windows-port.md). There is no C# yet.
- The commands that connect each agent are written for Windows too, and tested as text. Nobody has run them on Windows.

## Never run on Windows

`build-core-windows.ps1`, `check-windows.ps1`, the generated C#, the named pipe of the agents and the Discord crate. From a Mac only `cargo clippy --target x86_64-pc-windows-gnu` has passed.

## Rules still in Swift

Windows needs these too, so move them to Rust before writing them in C#. The core must be rebuilt and checked on a Mac afterwards.

| Where | What |
| --- | --- |
| `AgentLink.launchScript` | Program and option of each agent to open it with a question |
| `LibraryModel.find`, `keep`, `items` | Where music is looked for first, and no repeated links |
| `AssistantModel.execute`, `record`, `taste` | Which outcome each action has, whose recording is stopped, how a long count is announced |
| `MixerModel.reload` | An app with a changed volume stays on the list |
| `DayModel.reload` | How many days are read |
| `CallModel.isPassing`, `appID` | Which failures stay silent, and that an ID has only digits |
| `Handwriting`, `IslandShape`, `KaleidoMark` | Shapes both apps must draw the same |

Not read yet with this in mind: the models of `Brain`, `Chat`, `Desktop`, `Music`, `Recording`, `Updates` and `Voice`, and `AppModel`.

## Waiting for the owner

- Windows: calendar, speech to text, and the certificate. See the decisions in [windows-port.md](windows-port.md).
- Issue 2: hear a spoken answer on a real Mac.
- Issue 3 and notarization: a membership in the Apple Developer Program.
- A native speaker for each draft of [languages.md](languages.md).

## Good to know

- The site and the videos live in a private repository. Accounts and payments do not exist yet and will not enter this one.
- The release certificate must never change: users would lose their macOS permissions and updates would stop.
- UniFFI stays on 0.32 for C#. Its Swift does not compile in Swift 6, so `build-core-macos.sh` runs `scripts/sendable-bindings.pl`.
- `check.sh` passed only if its last line is `All checks passed`.
- `sync-languages.sh` needs bash and rsync, so run it on a Mac.
- Do not run `cargo fmt`: the Rust code does not follow its default style.
- Never use up a real user's data to test: set `KALEIDO_SOCKET` in a debug build to run apart from the installed app.
