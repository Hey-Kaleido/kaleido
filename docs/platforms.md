# Windows and Linux

macOS is the only version that exists today. This is the plan for the other two. Nothing here is released, and there is no date.

## What a native app writes

The core decides and the app obeys. An app reports what happened, reads the new state and carries out the effects that only its system can do.

| In Rust, once | In each app |
| --- | --- |
| What a sentence means, what waits for a yes, what is done next (`Assistant`) | Views, animation and words |
| When to connect, when to try again and which answers are late (`LinkKeeper`) | The dialog that asks for a password |
| News, how long it is announced and which page it leads to | Sounds and windows |
| Pages on the bar and the expression of the mark | Colors, symbols and titles |
| Which song to look up, which volume to set, which files stay on the shelf | Reading the player, moving the volume, checking the disk |

A rule written in an app is a defect: the next app would have to write it again.

## What does not change

- Rules live once, in Rust. `kaleido-domain` and `kaleido-application` are reused as they are.
- Each system gets a native interface and its own adapters. No web view and no shared interface toolkit.
- Behavior, colors, sizes and springs come from `design/tokens.json`.
- The promises are the same: nothing is saved without a yes, no agent request is approved without a click, and keys live only in the system's own secret store.

## Layout

| Path | Windows | Linux |
| --- | --- | --- |
| Interface | `apps/windows`: C#, WinUI 3 | `apps/linux`: Rust, GTK 4 |
| Reaches the core through | `kaleido-ffi`, with generated C# bindings | The crates directly |
| Package | Signed MSIX | Flatpak, if hooks and hotkeys work inside it; otherwise a distribution package |

## Ports

The core defines what it needs and each system provides it.

| Need | macOS today | Windows | Linux |
| --- | --- | --- | --- |
| Surface at the top | Borderless panel | Topmost window that does not take focus | Layer shell where the compositor has it |
| Global shortcut | Carbon hotkey | `RegisterHotKey` | GlobalShortcuts portal, X11 grab |
| Keep awake | Power assertion | `SetThreadExecutionState` | `logind` inhibitor |
| Idle time and presence | Event source, one-pixel nudge | `GetLastInputInfo`, `SendInput` | X11 only at first |
| What is playing | Now Playing, AppleScript | `GlobalSystemMediaTransportControlsSessionManager` | MPRIS over D-Bus |
| Installed apps, and the default one of each kind | Launch Services | Start menu shortcuts, packaged apps, default associations | Desktop entries, `xdg-mime` |
| Calendar and reminders | EventKit | To decide | Evolution Data Server |
| Speech to text, on the device | Speech framework | To decide | To decide |
| Desktop widgets and wallpaper | WidgetKit for widgets, a window at the level of the desktop for the wallpaper | A widget provider for the widgets of Windows; the wallpaper as a child window of the desktop, to prove | Layer shell, background and bottom layers |
| Wi-Fi switch | CoreWLAN | `Windows.Devices.Radios`, also for Bluetooth | NetworkManager |
| Natural voice | `kaleido-voice` | The same crate, unchanged | The same crate, unchanged |
| Thinking and answering without a key (`LocalModel`) | FoundationModels | Phi Silica, or a local server | A local server |
| Reading answers aloud | AVSpeechSynthesizer | `Windows.Media.SpeechSynthesis` | Speech Dispatcher |
| Clipboard changes, and marks of secrets | Pasteboard | Clipboard listener, `ExcludeClipboardContentFromMonitorProcessing` | To decide on Wayland |
| Volume and microphone | CoreAudio | Core Audio, `IAudioEndpointVolume` | PipeWire |
| Volume of each app | Core Audio process taps | Audio sessions, `ISimpleAudioVolume` | PipeWire |
| Processor and memory | Mach | `GetSystemTimes`, `GlobalMemoryStatusEx` | `/proc` |
| Screen recording | ScreenCaptureKit, with the system picker | `Windows.Graphics.Capture`, with its picker | ScreenCast portal, PipeWire |
| Text and codes in an image | Vision | `Windows.Media.Ocr`; codes to decide | To decide |
| Color from the screen | `NSColorSampler` | To decide | Screenshot portal, `PickColor` |
| Files to a nearby device | AirDrop | Nearby Sharing, through the share sheet | To decide |
| Progress of downloads | Published `Progress` of a folder | To decide: `.crdownload` and `.part` files give a size, not a total | To decide |
| New versions: find and download | `kaleido-updates` | The same crate, unchanged | The same crate, unchanged |
| New versions: check the signature and replace the app | Disk image, code signature | To decide with the installer | To decide with the package |
| Finding the town for the weather | MapKit | To decide | To decide |
| Weather, lyrics, Spotify links, OBS, stream chat | `kaleido-weather`, `kaleido-lyrics`, `kaleido-music`, `kaleido-studio`, `kaleido-chat` | The same crates, unchanged | The same crates, unchanged |
| Secrets | Keychain | Credential Manager | Secret Service |
| Discord call | Unix socket | Named pipe, already in `kaleido-discord` | Unix socket, unchanged |
| Agent hooks | Unix socket | Named pipe with a random name, and a key kept in the user's profile | Unix socket, unchanged |

## Open questions

These need a small prototype before anything is built on top.

1. **Calendar on Windows.** There is no shared system store as useful as EventKit. The options are Microsoft Graph, which needs a sign-in, or CalDAV.
2. **Speech without a cloud.** Whatever is chosen must run on the device, understand the languages of `locale/languages`, and detect which one is spoken.
3. **GNOME on Wayland.** Its compositor does not offer layer shell, so the surface may need a Shell extension.
4. **Presence on Wayland.** Simulated input needs a portal and the user's consent. If it is not honest and simple, that piece stays out.
5. **C# bindings.** The generator is a community project, so this workspace stays on the UniFFI version it supports, 0.32. The generated code has not been compiled yet.

## Milestones

The steps for Windows are in [windows-port.md](windows-port.md).

1. **Portable core.** Every crate builds and passes its tests on the three systems. The agent bridge moves behind a transport with a Unix socket and a named pipe.
2. **Windows, first light.** The closed and open surface, the shortcut, asking by keyboard and the built-in commands that need no permission.
3. **Windows, the pieces.** Music, focus, keep awake, agents, secrets, then calendar and voice.
4. **Linux, first light.** The same as milestone 2, on one Wayland compositor with layer shell and on X11.
5. **Linux, the pieces.** The same as milestone 3.

Progress on milestone 1: every crate compiles and passes the lints for Windows, and the agent bridge has its named pipe. The tests of the Discord crate and of that pipe have not run on Windows yet. The commands written into each agent's configuration have a version for Windows that has not run there either.

A milestone is done when its behavior matches macOS, its tests pass on that system and every language is complete.
