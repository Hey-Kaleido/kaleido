# Kaleido

[![Stars](https://img.shields.io/github/stars/Hey-Kaleido/kaleido?style=flat&color=ff6b3d)](https://github.com/Hey-Kaleido/kaleido/stargazers)
[![Contributors](https://img.shields.io/github/contributors/Hey-Kaleido/kaleido?style=flat)](https://github.com/Hey-Kaleido/kaleido/graphs/contributors)
[![Downloads](https://img.shields.io/github/downloads/Hey-Kaleido/kaleido/total?style=flat)](https://github.com/Hey-Kaleido/kaleido/releases)
[![Latest release](https://img.shields.io/github/v/release/Hey-Kaleido/kaleido?style=flat)](https://github.com/Hey-Kaleido/kaleido/releases/latest)
[![License](https://img.shields.io/github/license/Hey-Kaleido/kaleido?style=flat)](https://github.com/Hey-Kaleido/kaleido/blob/main/LICENSE)

All your little tools in one piece, at the top of your screen. Ask in English, Spanish, Portuguese or French and it gets done.

![Holding the shortcut, saying "Schedule a meeting with Ana on Monday at 4" and confirming the proposal](docs/media/voice.gif)

- **Ask** by voice or keyboard. Say what you want, not its exact name: "open the calendar". Events, reminders and notes wait for your yes.
- **Your day**, your music, a focus timer and a mosaic of your week.
- **What you need now**: spoken answers, a shelf for files, an optional clipboard history, lyrics and your Discord call.
- **Your screen**: record it, copy its text or a QR code, pick a color, or run OBS with your Twitch chat in view.
- **Your sound**: a volume for each app, and where it plays.
- **Your desktop**: quick controls, widgets, the weather and a wallpaper that moves.
- **Your coding agents** report here: Claude Code, Codex, Cursor, Antigravity and OpenCode.
- **No account, no servers, no analytics.** Keys stay in your Keychain.

Download the early preview for [Apple silicon](https://github.com/Hey-Kaleido/kaleido/releases/latest/download/Kaleido-macos-arm64.dmg) or [Intel](https://github.com/Hey-Kaleido/kaleido/releases/latest/download/Kaleido-macos-x86_64.dmg), or see all [releases](https://github.com/Hey-Kaleido/kaleido/releases). It needs macOS 26, and it is not notarized by Apple yet: the release notes explain how to open it. [Windows and Linux](docs/platforms.md) are planned.

| Your day | Your agents ask first |
| --- | --- |
| ![Calendar, reminders and the week's mosaic](docs/media/day.webp) | ![Claude Code asks before running a command](docs/media/agents.webp) |

## Layout

The root is a [Cargo virtual workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html). Core business rules live in `crates/core`, provider adapters in `crates/adapters`, and the Swift bridge in `crates/entrypoints`. Native applications are in `apps`. Each package keeps its own source, tests and manifest, while internal dependencies are defined once in the root.

| Path | What it is |
| --- | --- |
| `crates/core/kaleido-domain` | Pure rules: commands in every language of `locale/`, agenda, media, agents, timer, awake sessions, weekly journal, pill priority |
| `crates/core/kaleido-application` | Use cases and ports |
| `crates/adapters/kaleido-agents` | Local bridge with the hooks of Claude Code, Codex, Cursor and Antigravity, and a plugin for OpenCode |
| `crates/adapters/kaleido-brain` | Optional answers: the user's Claude Code, the Claude API or any compatible server |
| `crates/adapters/kaleido-discord` | Your Discord call, through the Discord app on the same computer |
| `crates/adapters/kaleido-lyrics` | Optional lyrics from LRCLIB |
| `crates/adapters/kaleido-weather` | Optional weather from MET Norway |
| `crates/adapters/kaleido-music` | Titles and covers of public Spotify links |
| `crates/adapters/kaleido-studio` | OBS on the same computer: record, go live and their state |
| `crates/adapters/kaleido-chat` | The chat of a Twitch channel, to read without an account |
| `crates/adapters/kaleido-voice` | The optional natural voice, on the computer |
| `crates/adapters/kaleido-updates` | New versions, from the public releases |
| `crates/entrypoints/kaleido-ffi` | UniFFI bridge for the native apps |
| `apps/macos` | SwiftUI app (macOS 26+, Apple silicon and Intel) |
| `apps/desktop` | Rust and Slint app for Windows and Linux, in progress |
| `design/tokens.json` | Shared colors, sizes and motion |
| `docs/notch.md` | How big the closed island may be, measured on real Macs |
| `docs/status.md` | Where the work stands and what is next |
| `docs/platforms.md` | The plan for Windows and Linux |
| `docs/desktop-port.md` | The steps to bring Kaleido to Windows and Linux |
| `docs/landscape.md` | What similar apps offer and what Kaleido leaves out |
| `brand` | Logo generator, its open font and rendered assets |

## Build for macOS

Requires Rust and Xcode 27 or later. The compiler in Xcode 26 crashes on this project.

```bash
./scripts/build-core-macos.sh        # Rust core + Swift bindings
./scripts/check.sh                   # lints and tests
./scripts/bundle-macos.sh            # dist/Kaleido.app
```

After changing Rust code, run `build-core-macos.sh` again. Set `ARCH=x86_64` in the first and last script to build for Intel. Without `SIGN_IDENTITY` the app is ad-hoc signed and macOS may ask for permissions again after each build.

## Checks and releases

They run on the maintainer's computer, not on GitHub: `./scripts/check.sh` before each push, and `./scripts/release-macos.sh` to build, sign and pack both versions. With `publish`, the last one also tags the commit and publishes it. The Check workflow is started by hand, to try the core on Linux and Windows.

## Updates

Settings, About looks for a newer release when you ask, or once a day if you turn it on. Kaleido downloads it, compares its SHA-256, and replaces itself only when the same certificate signed it. A copy you built yourself is never replaced.

## Now playing

macOS has no public API for what other apps play. Kaleido reads the system's private "Now Playing" service through `osascript`, so web videos appear too. It has no pictures, so covers come from the app that plays, once you allow it. If a macOS update removes it, Music and Spotify still work through AppleScript. The Mac App Store does not accept private APIs, so Kaleido is distributed outside it.

## Answers and keys

Kaleido thinks before it acts, and it does so on your Mac:

```mermaid
flowchart LR
  request[Your words] --> reason[Model on your Mac:<br>what result do you expect?]
  reason -->|an answer is enough| answer[Whoever you chose answers]
  reason -->|a tool gives it| values[Same model:<br>what does the tool need?]
  values --> check{Kaleido checks<br>every value}
  check -->|valid| act[Do it, or ask for a yes]
  check -->|not valid| answer
```

The model is the one that comes with Apple Intelligence: free, without a key, and nothing leaves the computer. It never runs anything: it names a tool from a fixed list and fills in a form, and Kaleido works out the dates, checks each value and does the rest. There are no keywords in between.

On a Mac without Apple Intelligence, the provider you choose does the thinking. With no model at all, or with "Only built-in commands" in Settings, Kaleido understands a fixed set of phrases word for word.

For questions, Settings, Assistant offers four ways:

- **Apple Intelligence, on this Mac**: the default. Free, without a key, and it works offline. It is a small model: good for explaining, writing and summarizing, weaker on hard facts.
- **Claude Code on this Mac**: runs the copy you installed, with its own session or a `CLAUDE_CODE_OAUTH_TOKEN` made with `claude setup-token`. Kaleido never sees that token.
- **Claude, with an API key**, kept in the Keychain and sent only to `api.anthropic.com`.
- **OpenAI or another server**, including Ollama and LM Studio.

Answers are drawn, not only written: steps, lists, tables, bars, and buttons to go on. The model says what to show and Kaleido paints it with controls of the system; no code from a model ever runs.

Short answers can be read aloud with the voices of your Mac: Settings, Assistant.

Models only propose; saving anything waits for a yes. See `legal/` for privacy, security and terms.

## Discord calls

Discord reserves voice access for applications it approves, and Kaleido has none yet. Until then you can use your own:

1. Create an application in the [Discord developer portal](https://discord.com/developers/applications).
2. In OAuth2, turn on Public Client and add the redirect `http://127.0.0.1`.
3. Paste its application ID in Settings, Connections, Discord, and accept in Discord.

It works for you and for the testers you invite. The permit stays in your Keychain. This piece is tested against a simulated Discord only: reports are welcome.

## OBS

In OBS open Tools, WebSocket Server Settings, and turn it on. Copy its password into Settings, Connections, OBS. Kaleido connects only to the OBS on your own Mac. Like Discord, this piece is tested against a simulated OBS only.

## Community

Kaleido is built in the open, and there is room for you:

- **Ask or share an idea** in [Discussions](https://github.com/Hey-Kaleido/kaleido/discussions).
- **Report a bug** or look for something to do in [Issues](https://github.com/Hey-Kaleido/kaleido/issues).
- **Write code or review a translation**: start with [CONTRIBUTING.md](CONTRIBUTING.md). Every draft in [languages.md](docs/languages.md) needs a native speaker.
- **Found a vulnerability?** Report it in private, as [SECURITY.md](SECURITY.md) explains.

### Contributors

[![People who contribute to Kaleido](https://contrib.rocks/image?repo=Hey-Kaleido/kaleido)](https://github.com/Hey-Kaleido/kaleido/graphs/contributors)

### Stars

<a href="https://star-history.com/#Hey-Kaleido/kaleido&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Hey-Kaleido/kaleido&type=Date&theme=dark">
    <img alt="Stars of Kaleido over time" src="https://api.star-history.com/svg?repos=Hey-Kaleido/kaleido&type=Date" width="600">
  </picture>
</a>

## Support

Kaleido is free. If it helps you, you can [support its development](https://buy.stripe.com/fZucN66v69rX6ohf5Hg3600) with a one-time payment, or through [Buy Me a Coffee](https://buymeacoffee.com/edggdev). It unlocks nothing: everyone gets the same app.

## License

The code is [GPL-3.0](LICENSE). The name Kaleido and its logo are not covered by it: a modified version needs its own name and icon. Host Grotesk is under the [Open Font License](brand/fonts/OFL.txt).
