import SwiftUI

/// Holds the place of a picture that is on its way: a light crosses it until the picture arrives.
struct Shimmer: View {
    /// Corners of the picture it stands for.
    let radius: CGFloat
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    private static let period = 1.4

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 30, paused: reduceMotion)) { context in
            let phase = context.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: Self.period) / Self.period
            let center = reduceMotion ? 0.5 : phase * 2.4 - 0.7
            LinearGradient(
                colors: [.clear, .white.opacity(0.16), .clear],
                startPoint: UnitPoint(x: center - 0.5, y: 0.2), endPoint: UnitPoint(x: center + 0.5, y: 0.8))
        }
        .background(Palette.card)
        .clipShape(.rect(cornerRadius: radius, style: .continuous))
        .accessibilityHidden(true)
    }
}
