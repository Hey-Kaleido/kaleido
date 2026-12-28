import AppKit
import KaleidoCore
import KaleidoPorts
import Observation

/// Widgets and wallpaper. The choices live in the settings; the rules, in the core.
@Observable
final class DesktopModel {
    /// Processor and graphics from 0 to 1, and memory in bytes.
    struct Load: Equatable {
        /// Processor use from 0 to 1.
        var processor: Double
        /// Graphics use from 0 to 1; nil when the system does not tell.
        var graphics: Double?
        /// Memory in use.
        var used: Int64
        /// Memory of this Mac.
        var total: Int64
    }

    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let tools: any SystemTools
    @ObservationIgnored private var ticks = 0
    private static let loadSeconds = 3
    /// The last measure; nil until the widget is on the desktop.
    private(set) var load: Load?

    /// Shares the settings with the other features.
    init(presence: PresenceModel, tools: any SystemTools) {
        self.presence = presence
        self.tools = tools
    }

    /// Widgets on the desktop and their places.
    var widgets: [Widget] { presence.settings.widgets }

    /// Colors chosen for the island, shared by the widgets.
    var theme: Theme { presence.settings.theme }

    /// What covers the desktop below its icons.
    var wallpaper: Wallpaper {
        get { presence.settings.wallpaper }
        set { presence.settings.wallpaper = newValue }
    }

    /// Whether a widget is on the desktop.
    func has(_ kind: WidgetKind) -> Bool { widgets.contains { $0.kind == kind } }

    /// Adds or removes a widget.
    func set(_ kind: WidgetKind, on: Bool) {
        presence.settings.widgets = withWidget(widgets: widgets, kind: kind, on: on, area: Self.area)
    }

    /// Leaves a widget near a point measured from the top left corner.
    func move(_ kind: WidgetKind, to point: CGPoint) {
        presence.settings.widgets = moveWidget(widgets: widgets, kind: kind, x: Int32(point.x), y: Int32(point.y), area: Self.area)
    }

    /// Uses a picture or a video of the user. Returns false when it is neither.
    func use(file: URL) -> Bool {
        guard let next = wallpaperFromFile(path: file.path) else { return false }
        wallpaper = next
        return true
    }

    /// Measures the Mac while its widget is on the desktop. Call about once per second.
    func tick() {
        guard has(.load) else { return }
        defer { ticks += 1 }
        guard ticks % Self.loadSeconds == 0 else { return }
        Task {
            guard case .load(let processor, let graphics, let used, let total) = try? await tools.run(.load) else { return }
            load = Load(processor: processor, graphics: graphics, used: used, total: total)
        }
    }

    /// The main screen without the menu bar and the Dock.
    static var frame: CGRect { NSScreen.screens.first?.visibleFrame ?? .zero }

    private static var area: DesktopSize { DesktopSize(width: Int32(frame.width), height: Int32(frame.height)) }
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
