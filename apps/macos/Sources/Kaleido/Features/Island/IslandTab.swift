import SwiftUI

/// Pages of the open island, in navigation order.
enum IslandTab: String, CaseIterable {
    /// Requests by text or voice.
    case assistant
    /// Events and reminders.
    case day
    /// Now playing.
    case music
    /// Focus timer.
    case timer
    /// Awake sessions and chat presence.
    case presence
    /// Coding agents.
    case agents

    /// Name shown under the icon.
    var title: LocalizedStringKey {
        switch self {
        case .assistant: "Ask"
        case .day: "Today"
        case .music: "Music"
        case .timer: "Focus"
        case .presence: "Presence"
        case .agents: "Agents"
        }
    }

    /// Color of the page.
    var color: Color {
        switch self {
        case .assistant: .white
        case .day: Palette.ember
        case .music: Palette.blush
        case .timer: Palette.sun
        case .presence: Palette.sky
        case .agents: Palette.mint
        }
    }

    /// SF Symbol of the page.
    var symbol: String {
        switch self {
        case .assistant: "sparkles"
        case .day: "calendar"
        case .music: "music.note"
        case .timer: "timer"
        case .presence: "sun.max.fill"
        case .agents: "terminal.fill"
        }
    }
}
