import SwiftUI

/// Brand colors, one per piece. Text and controls stay with the system.
public enum Palette {
    /// The mark's arm, reminders, and whatever needs the user.
    public static let ember = Color(red: 0xFF / 255, green: 0x5B / 255, blue: 0x2E / 255)
    /// The mark's leg, meetings and presence.
    public static let sky = Color(red: 0x4C / 255, green: 0xB4 / 255, blue: 0xFF / 255)
    /// Focus time.
    public static let sun = Color(red: 0xFF / 255, green: 0xC2 / 255, blue: 0x1A / 255)
    /// Music.
    public static let blush = Color(red: 0xFF / 255, green: 0xA9 / 255, blue: 0xD6 / 255)
    /// Agents, and anything that went well.
    public static let mint = Color(red: 0x35 / 255, green: 0xD0 / 255, blue: 0x7F / 255)
    /// Darkens floating glass, so white symbols stay readable over a light window.
    public static let smoke = Color.black.opacity(0.55)
    /// Quiet surface for grouped content on black.
    public static let card = Color.white.opacity(0.09)
}

/// A brand color that can be written to a file.
public enum BrandColor: String, Codable, Sendable {
    case ember, sky, sun, blush, mint, white

    /// The color itself.
    public var color: Color {
        switch self {
        case .ember: Palette.ember
        case .sky: Palette.sky
        case .sun: Palette.sun
        case .blush: Palette.blush
        case .mint: Palette.mint
        case .white: .white
        }
    }
}

/// Black at the top, like the camera housing, and the color of the theme below.
public struct ThemeGradient: View {
    private let tint: Color
    // Eased by hand: two stops leave a visible band where the color starts.
    private static let steps: [(place: Double, strength: Double)] = [(0.06, 0), (0.3, 0.16), (0.55, 0.46), (0.8, 0.82), (1, 1)]

    /// Fills its space with the color.
    public init(tint: Color) { self.tint = tint }

    /// A gradient that starts just below the top edge.
    public var body: some View {
        LinearGradient(
            stops: Self.steps.map { .init(color: tint.opacity($0.strength), location: $0.place) }, startPoint: .top, endPoint: .bottom)
    }
}
