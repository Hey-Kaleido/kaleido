import KaleidoCore
import SwiftUI

extension Theme {
    /// Name on screen.
    var title: LocalizedStringKey {
        switch self {
        case .black: "Black"
        case .graphite: "Graphite"
        case .dusk: "Dusk"
        case .ocean: "Ocean"
        case .forest: "Forest"
        case .orchid: "Orchid"
        }
    }

    /// Color at the bottom of the open island, mirrored in design/tokens.json.
    var tint: Color {
        switch self {
        case .black: .black
        case .graphite: Color(red: 0x2A / 255, green: 0x2B / 255, blue: 0x30 / 255)
        case .dusk: Color(red: 0x4E / 255, green: 0x1E / 255, blue: 0x14 / 255)
        case .ocean: Color(red: 0x0D / 255, green: 0x36 / 255, blue: 0x5C / 255)
        case .forest: Color(red: 0x10 / 255, green: 0x3F / 255, blue: 0x2C / 255)
        case .orchid: Color(red: 0x3F / 255, green: 0x1C / 255, blue: 0x52 / 255)
        }
    }
}

/// Fills the island: black at the top, like the camera housing, and tinted below while it is open.
struct ThemeFill: View {
    /// Outline of the island.
    let shape: IslandShape
    /// Look the user chose.
    let theme: Theme
    /// The closed island is always black.
    let isOpen: Bool

    var body: some View {
        shape.fill(.black).overlay {
            shape.fill(
                LinearGradient(
                    stops: [.init(color: theme.tint.opacity(0), location: 0.08), .init(color: theme.tint, location: 1)], startPoint: .top,
                    endPoint: .bottom)
            )
            .opacity(isOpen && theme != .black ? 1 : 0)
        }
        .animation(Motion.content, value: theme)
    }
}

/// One swatch for each look.
struct ThemePicker: View {
    /// Look the user chose.
    @Binding var selection: Theme

    var body: some View {
        HStack(spacing: 8) {
            ForEach(allThemes(), id: \.self) { theme in
                Button {
                    selection = theme
                } label: {
                    Circle().fill(theme.tint)
                        .overlay { Circle().strokeBorder(.white.opacity(0.25)) }
                        .frame(width: 22, height: 22)
                        .padding(3)
                        .overlay { if theme == selection { Circle().strokeBorder(.white, lineWidth: 1.5) } }
                        .contentShape(.circle)
                }
                .buttonStyle(.plain)
                .help(theme.title)
                .accessibilityLabel(theme.title)
                .accessibilityAddTraits(theme == selection ? .isSelected : [])
            }
        }
    }
}
