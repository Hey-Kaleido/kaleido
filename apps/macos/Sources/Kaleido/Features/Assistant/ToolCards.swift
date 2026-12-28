import AppKit
import KaleidoCore
import KaleidoPorts
import SwiftUI

/// Files that match a search. A click opens one.
struct FilesCard: View {
    /// Best match first.
    let files: [URL]

    var body: some View {
        Card {
            ForEach(files, id: \.self) { file in
                HStack(spacing: 12) {
                    Button {
                        NSWorkspace.shared.open(file)
                    } label: {
                        HStack(spacing: 12) {
                            Image(nsImage: NSWorkspace.shared.icon(forFile: file.path)).resizable().frame(width: 28, height: 28)
                            VStack(alignment: .leading, spacing: 1) {
                                Text(verbatim: file.lastPathComponent).font(.body).lineLimit(1).truncationMode(.middle)
                                Text(verbatim: (file.deletingLastPathComponent().path as NSString).abbreviatingWithTildeInPath).font(.callout)
                                    .foregroundStyle(.secondary).lineLimit(1).truncationMode(.head)
                            }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    Button("Show in Finder", systemImage: "folder") { NSWorkspace.shared.activateFileViewerSelecting([file]) }
                        .labelStyle(.iconOnly).buttonStyle(.plain).foregroundStyle(.secondary)
                }
            }
        }
    }
}

/// Apps that fit what the user said. A click opens one.
struct ChoicesCard: View {
    /// Best match first.
    let apps: [AppChoice]
    /// Receives the chosen app.
    let choose: (AppChoice) -> Void

    var body: some View {
        Card {
            Text("Which one?").font(.callout).foregroundStyle(.secondary).frame(maxWidth: .infinity, alignment: .leading)
            ForEach(apps, id: \.self) { app in
                Button {
                    choose(app)
                } label: {
                    HStack(spacing: 12) {
                        Image(nsImage: NSWorkspace.shared.icon(forFile: app.url.path)).resizable().frame(width: 28, height: 28)
                        Text(verbatim: app.name).font(.body).lineLimit(1)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .contentShape(.rect)
                }
                .buttonStyle(.plain)
            }
        }
    }
}

/// Everything the assistant can do, with an example of each. A click writes the example.
struct HelpCard: View {
    /// Receives the chosen example.
    let choose: (String) -> Void
    private static let tallest: CGFloat = 330

    var body: some View {
        ScrollView {
            Card {
                ForEach(Ability.all, id: \.symbol) { ability in
                    Button {
                        choose(ability.example)
                    } label: {
                        HStack(spacing: 12) {
                            Image(systemName: ability.symbol).font(.body.weight(.semibold)).foregroundStyle(ability.color).frame(width: 28)
                            VStack(alignment: .leading, spacing: 1) {
                                Text(verbatim: ability.name).font(.body)
                                Text(verbatim: "“\(ability.example)”").font(.callout).foregroundStyle(.secondary)
                            }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                }
            }
        }
        .scrollIndicators(.never)
        .frame(height: Self.tallest)
        .clipShape(.rect(cornerRadius: Metrics.cardRadius, style: .continuous))
    }
}

/// One thing the assistant can do.
struct Ability {
    /// SF Symbol.
    let symbol: String
    /// Color of the piece it belongs to.
    let color: Color
    /// What it does.
    let name: String
    /// A sentence that works as written.
    let example: String

    /// The one a command belongs to.
    static func of(_ command: Command) -> Ability {
        let symbol =
            switch command {
            case .createReminder: "checklist"
            case .createEvent, .showDay: "calendar"
            case .startTimer, .stopTimer: "timer"
            case .showWeather: "cloud.sun"
            case .startAwake, .stopAwake: "sun.max"
            case .playMusic: "shuffle"
            case .browser: "safari"
            case .call, .system(.muteMicrophone): "mic.slash"
            case .studio, .system(.recordScreen): "record.circle"
            case .showLyrics: "quote.bubble"
            case .setAppVolume, .showMixer: "slider.vertical.3"
            case .showChat: "bubble.left.and.text.bubble.right"
            case .setTheme: "paintpalette"
            case .setWidget, .showDesktop: "macwindow.on.rectangle"
            case .showControls, .system(.setWifi), .system(.openBluetooth): "switch.2"
            case .showClips: "list.clipboard"
            case .system(.openApp), .system(.quitApp): "macwindow"
            case .system(.search), .system(.openSite): "magnifyingglass"
            case .system(.setAppearance), .system(.sleepDisplay), .system(.screenshot): "circle.lefthalf.filled"
            case .system(.readScreen), .system(.pickColor): "text.viewfinder"
            case .system(.runShortcut): "square.2.layers.3d"
            case .system(.createNote): "note.text"
            case .system(.draftMail): "envelope"
            case .system(.battery), .system(.storage), .system(.load): "internaldrive"
            default: "speaker.wave.2"
            }
        return all.first { $0.symbol == symbol } ?? all[0]
    }

    /// Every ability, the most useful first.
    static let all = [
        Ability(
            symbol: "checklist", color: Palette.ember, name: String(localized: "Reminders"),
            example: String(localized: "Remind me tomorrow at 9 to pay the bill")),
        Ability(
            symbol: "calendar", color: Palette.sky, name: String(localized: "Events"),
            example: String(localized: "Schedule a meeting with Ana on Monday at 4")),
        Ability(
            symbol: "timer", color: Palette.sun, name: String(localized: "Focus timer"), example: String(localized: "Set a timer for 25 minutes")),
        Ability(
            symbol: "note.text", color: Palette.sun, name: String(localized: "Notes"),
            example: String(localized: "Note ideas for the new logo")),
        Ability(symbol: "cloud.sun", color: Palette.sky, name: String(localized: "Weather"), example: String(localized: "Will it rain tomorrow?")),
        Ability(symbol: "macwindow", color: Palette.sky, name: String(localized: "Open and close apps"), example: String(localized: "Open Calendar")),
        Ability(
            symbol: "magnifyingglass", color: Palette.sky, name: String(localized: "Search the web, YouTube or Maps"),
            example: String(localized: "Search for focus music on YouTube")),
        Ability(
            symbol: "arrow.triangle.branch", color: Palette.mint, name: String(localized: "Several things at once"),
            example: String(localized: "Open Calendar and set a timer for 25 minutes")),
        Ability(
            symbol: "safari", color: Palette.sky, name: String(localized: "Tabs of your browser"),
            example: String(localized: "Open a new tab in Chrome")),
        Ability(
            symbol: "shuffle", color: Palette.blush, name: String(localized: "Spotify and Apple Music"),
            example: String(localized: "Shuffle the music on Spotify")),
        Ability(
            symbol: "doc.text.magnifyingglass", color: Palette.ember, name: String(localized: "Find files"),
            example: String(localized: "Find the file budget")),
        Ability(
            symbol: "doc.on.clipboard", color: Palette.mint, name: String(localized: "Work with copied text"),
            example: String(localized: "Summarize what I copied")),
        Ability(
            symbol: "list.clipboard", color: Palette.mint, name: String(localized: "What you copied lately"),
            example: String(localized: "What did I copy?")),
        Ability(
            symbol: "mic.slash", color: Palette.blush, name: String(localized: "Microphone and Discord calls"),
            example: String(localized: "Mute my microphone")),
        Ability(
            symbol: "square.2.layers.3d", color: Palette.blush, name: String(localized: "Run your Shortcuts"),
            example: String(localized: "Run the shortcut Good Night")),
        Ability(
            symbol: "percent", color: Palette.mint, name: String(localized: "Calculate and convert"), example: String(localized: "What is 15% of 340")
        ),
        Ability(
            symbol: "speaker.wave.2", color: Palette.blush, name: String(localized: "Volume and music"),
            example: String(localized: "Set the volume to 30")),
        Ability(
            symbol: "circle.lefthalf.filled", color: .white, name: String(localized: "Dark mode, screen and screenshots"),
            example: String(localized: "Turn on dark mode")),
        Ability(
            symbol: "record.circle", color: Palette.ember, name: String(localized: "Record the screen, or use OBS"),
            example: String(localized: "Record the screen")),
        Ability(
            symbol: "text.viewfinder", color: Palette.sky, name: String(localized: "Copy text, QR codes and colors from the screen"),
            example: String(localized: "Copy the text on my screen")),
        Ability(
            symbol: "quote.bubble", color: Palette.blush, name: String(localized: "Words of the song"),
            example: String(localized: "Show the lyrics")),
        Ability(
            symbol: "slider.vertical.3", color: Palette.blush, name: String(localized: "Volume of each app"),
            example: String(localized: "Open the volume mixer")),
        Ability(
            symbol: "bubble.left.and.text.bubble.right", color: Palette.ember, name: String(localized: "Chat of your Twitch stream"),
            example: String(localized: "Show the Twitch chat")),
        Ability(
            symbol: "switch.2", color: Palette.sky, name: String(localized: "Quick controls and Wi-Fi"),
            example: String(localized: "Turn off the Wi-Fi")),
        Ability(
            symbol: "macwindow.on.rectangle", color: Palette.blush, name: String(localized: "Widgets and wallpaper"),
            example: String(localized: "Add the clock widget")),
        Ability(
            symbol: "paintpalette", color: Palette.sky, name: String(localized: "Color of the island"),
            example: String(localized: "Use the ocean theme")),
        Ability(
            symbol: "envelope", color: Palette.sky, name: String(localized: "Mail drafts"),
            example: String(localized: "Write an email saying I am running late")),
        Ability(
            symbol: "sun.max", color: Palette.sun, name: String(localized: "Keep the Mac awake"),
            example: String(localized: "Keep my Mac awake for 2 hours")),
        Ability(
            symbol: "internaldrive", color: .white, name: String(localized: "Battery, storage, processor and memory"),
            example: String(localized: "How much free space do I have")),
    ]
}
