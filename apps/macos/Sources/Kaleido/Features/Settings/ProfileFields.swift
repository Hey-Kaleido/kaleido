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
                    Text(module.tab.title)
                } icon: {
                    Image(systemName: module.tab.symbol).foregroundStyle(module.tab.color).frame(width: 22)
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
                    Image(systemName: module.tab.symbol).foregroundStyle(selection.contains(module) ? module.tab.color : .secondary)
                        .frame(width: 24, height: 20)
                }
                .toggleStyle(.button)
                .help(module.tab.title)
                .accessibilityLabel(module.tab.title)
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

    /// Page that shows the piece.
    var tab: IslandTab {
        switch self {
        case .today: .day
        case .music: .music
        case .focus: .timer
        case .presence: .presence
        case .agents: .agents
        }
    }
}
