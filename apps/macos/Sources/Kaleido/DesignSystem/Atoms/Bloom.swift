import SwiftUI

/// The mark's leaf repeated around a center, like a kaleidoscope. It opens with the voice and folds to think.
struct Bloom: View {
    /// Loudness from 0 to 1.
    let level: Double
    /// Loudness over the last moments, from 0 to 1.
    let echo: Double
    /// True while waiting for an answer.
    let isThinking: Bool
    /// Width and height.
    var size: CGFloat = 132
    @State private var openness = 0.0
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        TimelineView(.animation(paused: reduceMotion)) { context in
            Petals(
                level: level, echo: echo, openness: openness, spin: isThinking ? 1 : 0,
                time: reduceMotion ? 0 : context.date.timeIntervalSinceReferenceDate)
        }
        .frame(width: size, height: size)
        .animation(.smooth(duration: 0.16), value: level)
        .animation(.smooth(duration: 0.5), value: echo)
        .animation(.spring(response: 0.6, dampingFraction: 0.7), value: isThinking)
        .onAppear { withAnimation(Motion.pick(.spring(response: 0.55, dampingFraction: 0.58), reduce: reduceMotion)) { openness = 1 } }
        .accessibilityHidden(true)
    }
}

private struct Petals: View, Animatable {
    var level: Double
    var echo: Double
    var openness: Double
    var spin: Double
    let time: TimeInterval

    private static let colors = [Palette.ember, Palette.sun, Palette.mint, Palette.sky, Palette.blush, .white]
    /// The mark's upper leaf, moved so it grows upwards from the origin with length 1.
    private static let leaf: Path = {
        let whole = MarkPiece.upper.path(in: CGRect(x: 0, y: 0, width: 96, height: 96))
        let length = hypot(46.0, 38.0), angle = atan2(38.0, 46.0) - .pi / 2
        let place = CGAffineTransform(translationX: -40, y: -46).concatenating(.init(rotationAngle: angle)).concatenating(
            .init(scaleX: 1 / length, y: 1 / length))
        return whole.applying(place)
    }()

    var animatableData: AnimatablePair<AnimatablePair<Double, Double>, AnimatablePair<Double, Double>> {
        get { .init(.init(level, echo), .init(openness, spin)) }
        set { (level, echo, openness, spin) = (newValue.first.first, newValue.first.second, newValue.second.first, newValue.second.second) }
    }

    var body: some View {
        Canvas { context, size in
            let reach = min(size.width, size.height) / 2
            context.translateBy(x: size.width / 2, y: size.height / 2)
            context.blendMode = .screen
            ring(context, reach: reach, share: 1, turn: time * 14, opacity: 0.9)
            ring(context, reach: reach, share: 0.62, turn: -time * 22 + 30, opacity: 0.75)
        }
    }

    private func ring(_ base: GraphicsContext, reach: CGFloat, share: Double, turn: Double, opacity: Double) {
        for (index, color) in Self.colors.enumerated() {
            let wave = 0.5 + 0.5 * sin(time * 3.1 + Double(index) * 1.9)
            let speaking = 0.42 + 0.34 * level + 0.24 * echo * wave
            let folding = 0.4 + 0.16 * wave
            let length = openness * share * (speaking * (1 - spin) + folding * spin)
            var petal = base
            petal.rotate(by: .degrees(Double(index) * 60 + turn + spin * sin(time * 2.4) * 90))
            petal.scaleBy(x: max(0.01, length) * reach * (1 - 0.25 * spin), y: max(0.01, length) * reach)
            petal.fill(Self.leaf, with: .color(color.opacity(opacity)))
        }
    }
}

/// Brand light around a black surface while it listens or thinks. It never covers the black.
struct Glow<Outline: Shape>: View {
    /// Outline of the surface.
    let shape: Outline
    /// Loudness from 0 to 1.
    let level: Double
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 30, paused: reduceMotion)) { context in
            let turn = reduceMotion ? 0 : context.date.timeIntervalSinceReferenceDate * 40
            let light = AngularGradient(
                colors: [Palette.ember, Palette.sun, Palette.mint, Palette.sky, Palette.blush, Palette.ember], center: .center, angle: .degrees(turn))
            ZStack {
                shape.stroke(light, lineWidth: 16 + 26 * level).blur(radius: 20).opacity(0.45 + 0.4 * level)
                shape.stroke(light, lineWidth: 3).blur(radius: 2).opacity(0.9)
            }
        }
        .animation(.smooth(duration: 0.18), value: level)
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}
