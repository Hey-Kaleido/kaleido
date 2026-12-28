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

/// The same switches as a small navigation bar: what is lit is on the island.
struct ModuleRow: View {
    /// Pieces the user keeps.
    @Binding var selection: [Module]

    var body: some View {
        HStack(spacing: 6) {
            ForEach(Module.all, id: \.self) { module in
                Toggle(isOn: $selection[has: module]) { Text(module.title) }.toggleStyle(PieceStyle(module: module))
            }
        }
        .animation(Motion.content, value: selection)
    }
}

private struct PieceStyle: ToggleStyle {
    let module: Module

    func makeBody(configuration: Configuration) -> some View {
        let isOn = configuration.isOn, shape = RoundedRectangle(cornerRadius: 10, style: .continuous)
        Button {
            configuration.isOn.toggle()
        } label: {
            VStack(spacing: 4) {
                Image(systemName: module.symbol).font(.system(size: 15, weight: .medium)).frame(height: 18)
                    .foregroundStyle(isOn ? AnyShapeStyle(module.color) : AnyShapeStyle(.tertiary))
                configuration.label.font(.caption.weight(.medium)).lineLimit(1).minimumScaleFactor(0.8)
                    .foregroundStyle(isOn ? AnyShapeStyle(.white) : AnyShapeStyle(.secondary))
            }
            .frame(maxWidth: .infinity).frame(height: 48).padding(.horizontal, 4)
            .background(.black.opacity(isOn ? 1 : 0), in: shape)
            .overlay { shape.strokeBorder(.secondary.opacity(isOn ? 0 : 0.5), style: StrokeStyle(lineWidth: 1, dash: [4, 3])) }
            .contentShape(shape)
        }
        .buttonStyle(.plain)
        .accessibilityRepresentation { Toggle(isOn: configuration.$isOn) { configuration.label } }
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
        case .presence: "Mac"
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
        case .presence: "switch.2"
        case .agents: "terminal.fill"
        }
    }
}
