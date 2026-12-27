import SwiftUI

/// Brand colors, one per piece. Text and controls stay with the system.
enum Palette {
    /// The mark's arm, reminders, and whatever needs the user.
    static let ember = Color(red: 0xFF / 255, green: 0x5B / 255, blue: 0x2E / 255)
    /// The mark's leg, meetings and presence.
    static let sky = Color(red: 0x4C / 255, green: 0xB4 / 255, blue: 0xFF / 255)
    /// Focus time.
    static let sun = Color(red: 0xFF / 255, green: 0xC2 / 255, blue: 0x1A / 255)
    /// Music.
    static let blush = Color(red: 0xFF / 255, green: 0xA9 / 255, blue: 0xD6 / 255)
    /// Agents, and anything that went well.
    static let mint = Color(red: 0x35 / 255, green: 0xD0 / 255, blue: 0x7F / 255)
    /// Darkens floating glass, so white symbols stay readable over a light window.
    static let smoke = Color.black.opacity(0.55)
    /// Quiet surface for grouped content on black.
    static let card = Color.white.opacity(0.09)
}

/// Shared sizes, mirrored in design/tokens.json.
enum Metrics {
    /// Width of the open island.
    static let expandedWidth: CGFloat = 560
    /// Bottom corners of the open island.
    static let expandedRadius: CGFloat = 32
    /// Bottom corners of the closed island.
    static let collapsedRadius: CGFloat = 12
    /// Corners of grouped content.
    static let cardRadius: CGFloat = 16
    /// Concave corners that join the island to the screen edge.
    static let shoulder: CGFloat = 8
    /// Room on each side of a camera housing, and the least room without one.
    static let wing: CGFloat = 100
    /// Most width of the status without a camera housing, so the closed island is never wider than the one around a real housing.
    static let statusWidth: CGFloat = 220
}

/// Shared animations, mirrored in design/tokens.json.
enum Motion {
    /// Opening carries a little overshoot.
    static let expand = Animation.spring(response: 0.42, dampingFraction: 0.78)
    /// Closing never bounces.
    static let collapse = Animation.spring(response: 0.34, dampingFraction: 1)
    /// Small reactions to the pointer.
    static let peek = Animation.spring(response: 0.28, dampingFraction: 0.7)
    /// Changes inside a view.
    static let content = Animation.smooth(duration: 0.32)
    /// The selection sliding between segments.
    static let bubble = Animation.spring(response: 0.36, dampingFraction: 0.76)
    /// The edge of the island stretching towards something.
    static let swell = Animation.spring(response: 0.2, dampingFraction: 0.85)
    /// The edge going back to its place, like the surface of a liquid.
    static let settle = Animation.spring(response: 0.5, dampingFraction: 0.42)

    /// Replaces movement with a short fade when the user asked for less motion.
    static func pick(_ animation: Animation, reduce: Bool) -> Animation { reduce ? .easeOut(duration: 0.15) : animation }
}

/// Slides new content in from the side the user is heading to; old content dissolves.
struct PageTransition: Transition {
    /// True when moving to a later page.
    let forward: Bool

    /// Offsets and blurs content while it enters or leaves.
    func body(content: Content, phase: TransitionPhase) -> some View {
        content
            .opacity(phase.isIdentity ? 1 : 0)
            .blur(radius: phase.isIdentity ? 0 : 8)
            .offset(x: phase == .willAppear ? (forward ? 44 : -44) : 0)
            .scaleEffect(phase == .didDisappear ? 0.97 : 1)
    }
}

extension View {
    /// A light tap on trackpads that support it.
    func tick(on value: some Equatable) -> some View { sensoryFeedback(.alignment, trigger: value) }
}
