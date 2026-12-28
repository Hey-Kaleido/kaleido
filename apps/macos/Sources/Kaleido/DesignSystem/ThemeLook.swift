import KaleidoBoard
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

    /// Red, green and blue at the bottom of the open island, mirrored in design/tokens.json; nil for black.
    var parts: [Double]? {
        let hex: Int? =
            switch self {
            case .black: nil
            case .graphite: 0x3F424B
            case .dusk: 0x7A2B1B
            case .ocean: 0x0D4D86
            case .forest: 0x11583E
            case .orchid: 0x5F2984
            }
        return hex.map { [Double($0 >> 16 & 0xFF) / 255, Double($0 >> 8 & 0xFF) / 255, Double($0 & 0xFF) / 255] }
    }

    /// The same as a color.
    var tint: Color { parts.map { Color(red: $0[0], green: $0[1], blue: $0[2]) } ?? .black }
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
            ThemeGradient(tint: theme.tint).clipShape(shape).opacity(isOpen && theme != .black ? 1 : 0)
        }
        .animation(Motion.content, value: theme)
    }
}

/// One small open island for each look, painted like the real one.
struct ThemePicker: View {
    /// Look the user chose.
    @Binding var selection: Theme
    private static let island = UnevenRoundedRectangle(bottomLeadingRadius: 9, bottomTrailingRadius: 9, style: .continuous)

    var body: some View {
        HStack(spacing: 6) {
            ForEach(allThemes(), id: \.self) { theme in
                Button {
                    selection = theme
                } label: {
                    Self.island.fill(.black).overlay { ThemeGradient(tint: theme.tint).clipShape(Self.island) }
                        .overlay { Self.island.strokeBorder(.white.opacity(0.2)) }
                        .frame(height: 34)
                        .padding(4).frame(maxWidth: .infinity)
                        .overlay {
                            if theme == selection { RoundedRectangle(cornerRadius: 11, style: .continuous).strokeBorder(.tint, lineWidth: 2) }
                        }
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .help(theme.title)
                .accessibilityLabel(theme.title)
                .accessibilityAddTraits(theme == selection ? .isSelected : [])
            }
        }
    }
}
