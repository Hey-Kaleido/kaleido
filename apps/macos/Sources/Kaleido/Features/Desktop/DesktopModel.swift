import Foundation
import KaleidoBoard
import KaleidoCore
import KaleidoPorts
import Observation

/// The wallpaper, and how busy the Mac is. The choices live in the settings; the rules, in the core.
@Observable
final class DesktopModel {
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let tools: any SystemTools
    @ObservationIgnored private var ticks = 0
    // macOS draws a widget again a few dozen times a day, so measuring more often would be wasted.
    private static let loadSeconds = 15 * 60
    /// The last measure; nil until the widget is on the desktop.
    private(set) var load: WidgetBoard.Load?

    /// Shares the settings with the other features.
    init(presence: PresenceModel, tools: any SystemTools) {
        self.presence = presence
        self.tools = tools
    }

    /// Colors chosen for the island, shared by the widgets.
    var theme: Theme { presence.settings.theme }

    /// What covers the desktop below its icons.
    var wallpaper: Wallpaper {
        get { presence.settings.wallpaper }
        set { presence.settings.wallpaper = newValue }
    }

    /// Uses a picture or a video of the user. Returns false when it is neither.
    func use(file: URL) -> Bool {
        guard let next = wallpaperFromFile(path: file.path) else { return false }
        wallpaper = next
        return true
    }

    /// Measures the Mac now and then while its widget is on the desktop. Call about once per second.
    func tick(isWanted: Bool) {
        guard isWanted else {
            ticks = 0
            return
        }
        defer { ticks += 1 }
        if ticks % Self.loadSeconds == 0 { Task { await measure() } }
    }

    /// Measures the Mac now.
    func measure() async {
        guard case .load(let processor, let graphics, let used, let total) = try? await tools.run(.load) else { return }
        load = .init(processor: processor, graphics: graphics, memory: Double(used) / Double(max(1, total)), at: .now)
    }
}

extension WidgetKind {
    /// Name on screen.
    var title: LocalizedStringResource {
        switch self {
        case .clock: "Clock"
        case .day: "Today"
        case .music: "Music"
        case .focus: "Focus timer"
        case .load: "Processor and memory"
        case .week: "Your week"
        case .weather: "Weather"
        }
    }
}
