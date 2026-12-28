# Landscape

What similar apps offer, what Kaleido offers today, and what it leaves out on purpose. Read from their public pages on December 27, 2026. Nobody here tested those apps: features and prices are what each page says, and they change.

## Who is there

| App | System | Price | Known for |
| --- | --- | --- | --- |
| [De-Bland](https://debland.app/) | Windows | £4.99 once | Themes, widgets and a notch with 14 tabs: music, Discord voice, volume mixer, screen recording, OBS, agents |
| [Dynamic Island for Windows (Fuwni)](https://github.com/Fuwni/dynamic-island-windows) | Windows | Free, MIT | Discord calls, lyrics, file shelf, clipboard, agent permissions, chat with models |
| [Dynamic Island for Windows (d4kw1n)](https://github.com/d4kw1n/Dynamic-Island-Windows) | Windows | Free, MIT | Focus timer, tasks, notes, calendars to read, agent approvals |
| [NotchPixel](https://notchpixel.com/) | Windows | $9.99 | Lyrics, files to a phone, performance counters, microphone shortcut, agents |
| [Windows Island (HeyyCzer)](https://github.com/heyyczer/windows-dynamic-island) | Windows | Not checked | Agents, calendar, Discord notifications |
| NotchNook, Alcove, Boring Notch, Atoll, DynamicLake and others | macOS | Free to about $25 | Music, file shelf, volume and brightness. Taken from a [comparison](https://macnotch.io/compare/best-mac-notch-apps) written by one of the vendors |

Two patterns stand out. Most of them are panels to look at and click, with one tab per feature. The common pieces are music, a file shelf, the clipboard and, on Windows, Discord calls and coding agents.

## Where Kaleido stands

"Next" is built in this repository and not released yet.

| Piece | Kaleido | Notes |
| --- | --- | --- |
| Ask in your own words, in English, Spanish, Portuguese and French | Yes | A model on the computer works out what you mean (next); without it, commands are read word for word |
| Voice in | Yes | Transcribed on the computer |
| Voice out | Next | With the voices of the system, or a natural one you download once ([Supertonic 2](https://huggingface.co/Supertone/supertonic-2), 268 MB) that runs on the computer |
| Say what you want, not its exact name | Next | "Open the calendar" opens your calendar app |
| Several things in one request | Next | Up to five, in order. Each one that needs a yes waits for it |
| Act on calendar, reminders and notes | Yes | Always after a yes |
| Habits and chores | Next | "Every day at 9", "on Mondays". They are repeating reminders or events, without streaks |
| Coding agents, with approvals | Yes | Claude Code, Codex, Cursor, Antigravity, OpenCode |
| Music, focus timer, keep awake | Yes | |
| Music by name, playlists, shuffle and repeat | Next | Spotify and Apple Music. The Spotify catalog is searched in Spotify itself |
| Your browser: open, find and close tabs, copy a link | Next | Chrome, Edge, Brave and Vivaldi. Safari allows less, and Firefox only opens addresses |
| Discord calls: who talks, mute, deafen, leave | Next, limited | See below |
| File shelf | Next | Appears only while you drag or keep files |
| Progress of browser downloads | Next | From what Chrome, Safari and others publish to macOS for the Downloads folder. No extension. Tried with Chrome |
| Clipboard history | Next | Off until you turn it on. In memory, never on disk |
| Microphone mute | Next | By asking, with a button, or with ⌃⌥⌘M from any app |
| Processor, graphics and memory | Next | By asking, or in a widget |
| Lyrics that follow the song | Next | Off until you turn it on. From [LRCLIB](https://lrclib.net), a community collection; not saved |
| Screen recording | Next | You pick a window, an app or a screen in the picker of macOS, so it needs no standing permission |
| OBS: record, go live, see that you are live | Next | Going live waits for a yes |
| Chat of your Twitch stream | Next | Appears with the stream. To read only, without an account |
| Volume of each app, and where sound comes out | Next | macOS asks you to allow the sound of other apps. Volumes return to normal when Kaleido quits |
| Quick controls: volume, Wi-Fi, microphone, dark mode, screen off, screenshot | Next | macOS has no public switch for Bluetooth, so its button opens the settings |
| Desktop widgets | Next | Clock, day, music, focus, processor with graphics and memory, week, weather. Drag them anywhere |
| Weather | Next | By asking, or in a widget. Off until you write a town. From [MET Norway](https://api.met.no), without a key; it gets rounded coordinates, never your location |
| Wallpaper | Next | Lights with the color of the theme, or your own picture or video. It stops while windows cover it and in Low Power Mode |
| Themes | Next | Six colors for the open island. Closed it is always black |
| Text and QR codes from the screen, color picker | Next | Read on the computer. The result is copied |
| Files to a phone or another Mac | Next | From the shelf, with AirDrop |
| Updates inside the app | Next | With a button, or once a day if you turn it on. Only a version with the same signature is installed |
| Windows and Linux | Planned | See [platforms.md](platforms.md) |

Kaleido shows a piece only when it has something to say. A call strip exists during a call, a recording strip while you record and a shelf while there are files. That is why there are no tabs to manage.

## Discord has a gate

Kaleido uses the [local RPC](https://docs.discord.com/developers/topics/rpc) that Discord documents, with your permission. Discord reserves its voice scopes for approved partners. Until it approves an application for Kaleido, this works only with an application of your own, for you and the testers you invite.

Reading Discord's window or its memory would avoid that gate. Kaleido does not do it: it breaks with each update and asks for more trust than the feature is worth.

## Others have it, Kaleido does not yet

Mostly from [De-Bland](https://debland.app/), the most complete of them.

| Feature | What it would take |
| --- | --- |
| Frames per second and temperatures | macOS has no public way to read either for other apps, so this suits Windows better |
| A dock with your own icons, and Steam games | macOS has a Dock. A candidate for the Windows version |
| Reviewed languages | 13 as well, but only English and Spanish were read by someone who speaks them. Nine translate the interface only. See [languages.md](languages.md) |

## Quiet during a Focus

Kaleido does not answer out loud during calls and meetings, but it cannot tell when a Focus is on. Apple's [Focus status](https://developer.apple.com/documentation/usernotifications/handling-communication-notifications-and-focus-status-updates) sample asks for a development team and the Communication Notifications capability. Developers of other apps report that without it the system answers that no Focus is on, even with permission. Kaleido is not signed by an Apple team yet, so this waits for that.

## Left out on purpose

| Feature | Why |
| --- | --- |
| Characters, and a gallery of wallpapers | Decoration. Bring your own picture or video instead |
| Writing in a stream chat | It needs an account with each streaming site |
| Volume and brightness overlay | The system already shows one. You can ask Kaleido to change the volume |
| Copies of every notification | macOS has no public way to read those of other apps. Windows does, so it is a candidate for that version |
| An unauthenticated local web server | Any page or program on the computer could reach it |

An issue with a real use can change any of these.

## Not tried with the real thing yet

These pieces pass their tests against simulated services, and nobody has used them against the real ones: Discord calls and OBS. The actions in browsers, Spotify and Apple Music were only checked against what Safari, Chrome, Spotify and Music say they accept. The volume of each app was tried with a real sound, not yet with many apps and headsets. The Wi-Fi switch and dragging widgets were not tried by hand either. Reports are welcome.
