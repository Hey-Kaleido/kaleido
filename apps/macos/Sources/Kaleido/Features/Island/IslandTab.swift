import KaleidoCore
import SwiftUI

/// Pages of the open island.
typealias IslandTab = Page

extension IslandTab {
    /// Name shown under the icon.
    var title: LocalizedStringKey {
        switch self {
        case .assistant: "Ask"
        case .day: "Today"
        case .music: "Music"
        case .mac: "Mac"
        case .agents: "Agents"
        }
    }

    /// Color of the page.
    var color: Color {
        switch self {
        case .assistant: .white
        case .day: Palette.ember
        case .music: Palette.blush
        case .mac: Palette.sky
        case .agents: Palette.mint
        }
    }

    /// SF Symbol of the page.
    var symbol: String {
        switch self {
        case .assistant: "sparkles"
        case .day: "calendar"
        case .music: "music.note"
        case .mac: "switch.2"
        case .agents: "terminal.fill"
        }
    }
}
