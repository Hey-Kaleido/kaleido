# Porting Kaleido to Windows

The order of work, and where to look for each piece. Rules are in `apps/windows/AGENTS.md`; the systems compared are in `docs/platforms.md`.

## Prepare the PC

Windows 11, with these from `winget`:

```powershell
winget install Git.Git Microsoft.PowerShell Rustlang.Rustup Microsoft.DotNet.SDK.10
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Then, in PowerShell 7:

```powershell
git clone https://github.com/Hey-Kaleido/kaleido.git
cd kaleido
./scripts/check-windows.ps1
./scripts/build-core-windows.ps1
```

These two scripts and this list were written on a Mac and have not run on Windows yet. Correct them here if they are wrong. Commits must be signed: before the first one, set `user.name`, `user.email` and the signing key of the project's owner on that PC.

## Order

Finish each step, with its tests and a comparison with the pictures, before the next one.

1. **The core on Windows.** All Rust tests pass, including the Discord crate and the named pipe of the agents. The generated C# compiles, and a test creates `KaleidoCore`, asks for something and receives a callback from another thread.
2. **Projects.** Create `Kaleido`, `Kaleido.Ports`, `Kaleido.Infrastructure` and `Kaleido.Tests` with `dotnet new`. Read the current Microsoft guide for the WinUI 3 template and the version of .NET it asks for.
3. **The window of the island.** A prototype first, because it is the riskiest view: transparent, always on top, without focus, clicks pass outside its shape, right on displays with different scales, hidden behind full-screen apps.
4. **First light.** Closed and open island, springs, the page bar, asking by keyboard, proposals and answers, drawn answers, the global shortcut, the tray icon and settings.
5. **Welcome**, languages and themes.
6. **The pieces**, in the order of the table below.
7. **Package**, update and a release.

A `--snapshots <folder>` option, like the one of macOS (`App/DebugSnapshot.swift`), paints every view with invented data. Build it in step 4: it is how the result is compared.

## Map

Swift files are under `apps/macos/Sources/Kaleido/`, adapters under `apps/macos/Sources/KaleidoInfrastructure/`, pictures under `docs/reference/macos/`.

| Piece | Read in Swift | Pictures | On Windows |
| --- | --- | --- | --- |
| Island | `Features/Island`, `DesignSystem/**/IslandShape`, `KaleidoMark`, `ThemeLook` | `00`, `01`, `10` to `14`, `49-chat-*` | Topmost tool window that does not activate; Composition springs |
| Ask, proposals and answers | `Features/Assistant`, `Features/Brain` | `10`, `21`, `40-unanswered`, `41`, `43` | Same core; the models behind `LocalModel` are listed below |
| Settings | `Features/Settings`, `Features/Connections`, `Features/Legal` | `5-settings-*` | `NavigationView` on Mica |
| Welcome | `Features/Onboarding`, `DesignSystem/**/Handwriting`, `Aurora` | `29` to `35` | A normal window, with the greeting as its first page |
| Notices | `Features/Notices` | `01`, `14` | The island; no system notifications for their own sake |
| Focus and week | `Features/Timer`, `Features/Week` | `11`, `20` | No system API |
| Keep awake and presence | `Features/Presence`, `MacHost` | `13`, `5-settings-presence` | `SetThreadExecutionState`, `GetLastInputInfo`, `SendInput` |
| Music, lyrics and library | `Features/Music`, `SystemMusicPlayer`, `MusicApps` | `12`, `49-lyrics` | `GlobalSystemMediaTransportControlsSessionManager`, which also gives the cover |
| Mixer | `Features/Mixer`, `SystemSoundMixer` | `49-mixer` | `IAudioSessionManager2`, `ISimpleAudioVolume` |
| Quick controls | `Features/Controls`, `MacControls`, `MacTools` | `13` | `IAudioEndpointVolume`, `Windows.Devices.Radios` |
| Agents | `Features/Agents`, `AgentLink`, `crates/kaleido-agents` | `14`, `34` | Named pipe and the command of each agent, done. Try each one by hand: see below |
| Shelf, clips, downloads | `Features/Shelf`, `Clips`, `Downloads` | `43-clips`, `49-call-and-shelf`, `49-downloads` | OLE drag and drop, clipboard listener |
| Discord, OBS, Twitch, weather | `Features/Calls`, `Recording`, `Chat`, `Weather` | `43-weather`, `49-*` | Same crates |
| Recording, text on screen, mirror | `Features/Recording`, `Mirror`, `ScreenReader` | `49-on-air` | `Windows.Graphics.Capture`, `Windows.Media.Ocr`, `MediaCapture` |
| Voice in and out | `Features/Voice`, `LocalVoiceInput`, `NaturalVoiceOutput` | `10` | Output: `kaleido-voice` and `Windows.Media.SpeechSynthesis`. Input: to decide |
| Widgets and wallpaper | `KaleidoBoard`, `KaleidoWidgets`, `Features/Desktop` | `40-wallpaper` | Widgets of Windows through a widget provider, which needs a package; never fake ones on the desktop |
| Calendar and reminders | `Features/Day`, `EventKitAgenda` | `11`, `32` | To decide |
| Updates | `Features/Updates`, `BundleUpdater` | `5-settings-about` | `kaleido-updates` finds and downloads; the signature check goes with the package |

## What changes on purpose

- **Shortcuts.** `Ctrl+Alt+K` opens the island and holding it talks. The secondary shortcuts add `Shift`, because `Ctrl+Alt` is also `AltGr` on many keyboards.
- **Words.** Texts live in `locale/languages/<code>/interface.json` with the English text as the key. Where one says "Mac", add a text for Windows; do not replace the word by program.
- **Symbols.** `DesignSystem` and each view name an SF Symbol. Keep one table from those names to Segoe Fluent Icons, and draw the few that are missing.
- **Phrases.** `commands.toml` and the examples are the same. A tool Windows does not have must not be offered: the list a model sees comes from `catalog.rs`.

## Decisions

None of these stops the steps before it.

| Question | Start with | Who decides |
| --- | --- | --- |
| Model on the computer | An OpenAI-compatible local server, already in `kaleido-brain`; Phi Silica where the PC has it | Whoever ports it |
| Speech to text on the device | Compare the recognizer of Windows with a Whisper model downloaded after a click, in the languages of `locale` | The owner, with numbers |
| Calendar and reminders | Microsoft Graph needs an app registration and a sign-in; CalDAV needs a password | The owner |
| Certificate and store | An unsigned package cannot be installed with a click | The owner |

## Hooks to try by hand

`installer.rs` writes them. Only the first one comes from the agent's own documentation; the others follow reports of other projects.

| Agent | How it starts the command | Check |
| --- | --- | --- |
| Claude Code | Runs the program directly, without a shell | It still works without Git Bash |
| Codex | `cmd`, by reports. `commandWindows` replaces `command` if it ever needs its own | The hook runs after `/hooks` approves it |
| Cursor | PowerShell, by reports | The hook receives its input |
| Antigravity | `cmd`, by reports, and it may escape quotes | A user folder with spaces |
| OpenCode | The plugin starts the program | The path with backslashes |

## Done means

The view matches its picture side by side, its tests pass, every language fits, it works with the keyboard and Narrator, and it was tried by hand on a PC. What was not tried is written down.
