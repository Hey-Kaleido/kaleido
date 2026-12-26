import SwiftUI

/// What the mark expresses.
enum MarkMood: Equatable {
    /// Dimmed, with the leaves drawn in.
    case asleep
    /// The whole letter.
    case awake
    /// The leaves turn like a kaleidoscope.
    case thinking
    /// The upper leaf beats until the user answers.
    case needsYou
    /// The leaves pop open once.
    case happy
}

/// The letter K built from three pieces: a stem and two mirrored leaves.
struct KaleidoMark: View {
    /// Current expression.
    var mood: MarkMood = .awake
    /// Height of the mark.
    var size: CGFloat = 16
    /// Direction to lean towards, from -1 to 1 on each axis.
    var gaze: CGSize = .zero

    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var turns = 0.0

    var body: some View {
        ZStack {
            MarkPiece.stem.fill(.white)
            leaf(.upper, Palette.ember, anchor: UnitPoint(x: 0.42, y: 0.48), direction: 1)
                .phaseAnimator(mood == .needsYou && !reduceMotion ? [1, 1.22, 1] : [1]) { leaf, scale in
                    leaf.scaleEffect(scale, anchor: UnitPoint(x: 0.42, y: 0.48))
                } animation: { _ in
                    .easeInOut(duration: 0.55)
                }
            leaf(.lower, Palette.sky, anchor: UnitPoint(x: 0.42, y: 0.52), direction: -1)
        }
        .frame(width: size, height: size)
        .opacity(mood == .asleep ? 0.5 : 1)
        .keyframeAnimator(initialValue: CGFloat(1), trigger: mood == .happy && !reduceMotion) { mark, scale in
            mark.scaleEffect(scale)
        } keyframes: { _ in
            CubicKeyframe(mood == .happy ? 0.78 : 1, duration: 0.14)
            SpringKeyframe(1, duration: 0.5, spring: .bouncy(extraBounce: 0.2))
        }
        .animation(Motion.pick(.spring(response: 0.42, dampingFraction: 0.6), reduce: reduceMotion), value: mood)
        .animation(.smooth(duration: 0.2), value: gaze)
        .task(id: mood) { await turn() }
        .accessibilityHidden(true)
    }

    private func leaf(_ piece: MarkPiece, _ color: Color, anchor: UnitPoint, direction: Double) -> some View {
        piece.fill(color)
            // A quarter turn about its own center makes each leaf the mirror of the other.
            .rotationEffect(.degrees(turns * 90 * direction), anchor: piece.center)
            .rotationEffect(.degrees((gaze.height - gaze.width * 0.4) * 7), anchor: anchor)
            .scaleEffect(mood == .asleep ? 0.86 : 1, anchor: anchor)
    }

    private func turn() async {
        guard mood == .thinking, !reduceMotion else {
            // Finish on a whole turn so the letter reads again.
            withAnimation(.smooth(duration: 0.3)) { turns = (turns / 2).rounded(.up) * 2 }
            return
        }
        while !Task.isCancelled {
            withAnimation(.spring(response: 0.5, dampingFraction: 0.72)) { turns += 1 }
            try? await Task.sleep(for: .seconds(0.55))
        }
    }
}

/// One piece of the mark on its 96-unit grid.
nonisolated enum MarkPiece: Shape {
    /// The capsule on the left.
    case stem
    /// The arm of the letter.
    case upper
    /// The leg of the letter.
    case lower

    /// Middle of the piece.
    var center: UnitPoint {
        switch self {
        case .stem: UnitPoint(x: 22 / 96, y: 0.5)
        case .upper: UnitPoint(x: 63 / 96, y: 27 / 96)
        case .lower: UnitPoint(x: 63 / 96, y: 69 / 96)
        }
    }

    /// Draws the piece scaled to `rect`.
    func path(in rect: CGRect) -> Path {
        var path = Path()
        switch self {
        case .stem: path.addRoundedRect(in: CGRect(x: 10, y: 8, width: 24, height: 80), cornerSize: CGSize(width: 12, height: 12))
        case .upper, .lower:
            let flipped = self == .lower
            func at(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: flipped ? 96 - y : y) }
            path.move(to: at(86, 8))
            path.addCurve(to: at(48, 46), control1: at(86, 29), control2: at(69, 46))
            path.addLine(to: at(40, 46))
            path.addCurve(to: at(78, 8), control1: at(40, 25), control2: at(57, 8))
            path.closeSubpath()
        }
        let scale = min(rect.width, rect.height) / 96
        return path.applying(CGAffineTransform(translationX: rect.minX, y: rect.minY).scaledBy(x: scale, y: scale))
    }
}
