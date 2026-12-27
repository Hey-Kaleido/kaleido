import SwiftUI

/// Slow light rising from the bottom edge.
struct Aurora: View {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    /// Rests when Reduce Motion is on.
    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 30, paused: reduceMotion)) { context in
            let time = Float(context.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 3600))
            let sway = sin(time * 0.5) * 0.12, lift = cos(time * 0.38) * 0.07
            MeshGradient(
                width: 3, height: 3,
                points: [
                    [0, 0], [0.5, 0], [1, 0], [0, 0.62 + lift], [0.5 + sway, 0.68 - lift], [1, 0.6 - lift], [0, 1], [0.5 - sway, 1], [1, 1],
                ],
                colors: [.black, .black, .black, .black, .black, .black, Palette.sky.opacity(0.75), Palette.ember, Palette.sun.opacity(0.8)])
        }
        .accessibilityHidden(true)
    }
}
