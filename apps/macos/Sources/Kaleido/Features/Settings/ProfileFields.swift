import KaleidoCore
import SwiftUI

/// Switches for the optional pieces of the island.
struct ModulePicker: View {
    /// Pieces the user keeps.
    @Binding var selection: [Module]

    var body: some View {
        ForEach(Module.all, id: \.self) { module in
            Toggle(isOn: $selection[has: module]) {
                Label {
                    Text(module.title)
                } icon: {
                    Image(systemName: module.symbol).foregroundStyle(module.color).frame(width: 22)
                }
            }
        }
    }
}

/// The same switches on one line, as icons.
struct ModuleRow: View {
    /// Pieces the user keeps.
    @Binding var selection: [Module]

    var body: some View {
        HStack(spacing: 4) {
            ForEach(Module.all, id: \.self) { module in
                Toggle(isOn: $selection[has: module]) {
                    Image(systemName: module.symbol).foregroundStyle(selection.contains(module) ? .primary : .secondary)
                        .frame(width: 24, height: 20)
                }
                .toggleStyle(.button)
                .tint(.gray)
                .help(module.title)
                .accessibilityLabel(module.title)
            }
        }
    }
}

extension [Module] {
    /// Whether a piece is kept. Writing preserves the navigation order.
    fileprivate subscript(has module: Module) -> Bool {
        get { contains(module) }
        set { self = Module.all.filter { $0 == module ? newValue : contains($0) } }
    }
}

extension Module {
    /// Every piece, in navigation order.
    static let all: [Module] = [.today, .music, .focus, .presence, .agents]

    /// Name on screen.
    var title: LocalizedStringKey {
        switch self {
        case .today: "Today"
        case .music: "Music"
        case .focus: "Focus"
        case .presence: "Presence"
        case .agents: "Agents"
        }
    }

    /// Brand color of the piece.
    var color: Color {
        switch self {
        case .today: Palette.ember
        case .music: Palette.blush
        case .focus: Palette.sun
        case .presence: Palette.sky
        case .agents: Palette.mint
        }
    }

    /// SF Symbol of the piece.
    var symbol: String {
        switch self {
        case .today: "calendar"
        case .music: "music.note"
        case .focus: "timer"
        case .presence: "sun.max.fill"
        case .agents: "terminal.fill"
        }
    }
}
