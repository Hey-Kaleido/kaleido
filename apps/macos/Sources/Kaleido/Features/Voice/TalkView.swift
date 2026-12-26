import SwiftUI

/// A bar like the system's own: it blooms with the voice and, once sent, folds into a drop that the island swallows.
struct TalkView: View {
    /// State of the window.
    let talk: TalkModel
    /// Source of words and loudness.
    let assistant: AssistantModel
    @State private var bar = Self.height
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    private static let drop: CGFloat = 46
    private static let width: CGFloat = 520
    private static let height: CGFloat = 84
    private static let bloom: CGFloat = 56
    private static let restingHeight = 0.3

    var body: some View {
        GeometryReader { screen in
            if talk.phase != .hidden {
                KeyframeAnimator(initialValue: Flight(), trigger: talk.flights) { flight in
                    piece(flight).position(
                        x: screen.size.width / 2,
                        y: screen.size.height * Self.restingHeight * (1 - flight.travel) + Self.drop / 2 * flight.travel)
                } keyframes: { _ in
                    flightPath
                }
                .transition(reduceMotion ? .opacity : .scale(scale: 0.92).combined(with: .opacity))
            }
        }
        .animation(Motion.pick(.spring(response: 0.42, dampingFraction: 0.72), reduce: reduceMotion), value: talk.phase == .hidden)
        .environment(\.colorScheme, .dark)
        .ignoresSafeArea()
    }

    private func piece(_ flight: Flight) -> some View {
        let radius = Self.height / 2
        let shape = RoundedRectangle(cornerRadius: radius + (Self.drop / 2 - radius) * flight.fold, style: .continuous)
        let width = Self.width + (Self.drop - Self.width) * flight.fold
        let height = bar + (Self.drop - bar) * flight.fold
        return ZStack {
            // Dark glass, solid at the top like the system's own bar.
            shape.fill(.ultraThinMaterial)
            shape.fill(LinearGradient(colors: [.black, .black.opacity(0.78 + 0.22 * flight.fold)], startPoint: .top, endPoint: .bottom))
            content.opacity(1 - 2.5 * flight.fold).frame(width: width, height: height).clipShape(shape)
            Bloom(level: 0.5, echo: 0.5, isThinking: false, size: Self.drop - 8).opacity(2 * flight.fold - 1)
            shape.strokeBorder(
                LinearGradient(colors: [.white.opacity(0.22), .white.opacity(0.06), .white.opacity(0.16)], startPoint: .top, endPoint: .bottom),
                lineWidth: 1)
        }
        .frame(width: width, height: height)
        .scaleEffect(x: 1 - 0.35 * flight.stretch, y: 1 + 0.9 * flight.stretch)
        .shadow(color: .black.opacity(0.45), radius: 28, y: 14)
        .opacity(flight.presence)
        .background { content.hidden().onGeometryChange(for: CGFloat.self, of: \.size.height) { if talk.phase != .sending { bar = $0 } } }
        .animation(Motion.content, value: bar)
    }

    private var words: String { talk.phase == .sending ? talk.words : assistant.input }

    private var content: some View {
        HStack(spacing: 18) {
            Group {
                if case .problem(let reason) = talk.phase {
                    Text(verbatim: reason).foregroundStyle(.secondary)
                } else if words.isEmpty {
                    Text("Speak, and release to send").foregroundStyle(.secondary)
                } else {
                    Text(verbatim: words).foregroundStyle(.white).contentTransition(.interpolate).animation(Motion.content, value: words)
                }
            }
            .font(.system(size: 22))
            .lineLimit(4)
            .truncationMode(.head)
            .frame(maxWidth: .infinity, alignment: .leading)
            Bloom(level: level, echo: echo, isThinking: false, size: Self.bloom).opacity(isListening ? 1 : 0.4)
        }
        .padding(.leading, 34)
        .padding(.trailing, 20)
        .padding(.vertical, 14)
        .frame(width: Self.width)
        .frame(minHeight: Self.height)
        .fixedSize(horizontal: false, vertical: true)
    }

    private var isListening: Bool { talk.phase == .listening }
    private var level: Double { Double(assistant.levels.last ?? 0) }
    private var echo: Double { Double(assistant.levels.suffix(10).reduce(0, +)) / 10 }

    @KeyframesBuilder<Flight> private var flightPath: some Keyframes<Flight> {
        KeyframeTrack(\.fold) { CubicKeyframe(1, duration: reduceMotion ? 0.01 : 0.26) }
        KeyframeTrack(\.travel) {
            // Leans back before the jump.
            CubicKeyframe(reduceMotion ? 0 : -0.035, duration: 0.24)
            CubicKeyframe(reduceMotion ? 0 : 1, duration: 0.4)
        }
        KeyframeTrack(\.stretch) {
            LinearKeyframe(0, duration: 0.26)
            CubicKeyframe(reduceMotion ? 0 : 1, duration: 0.24)
            CubicKeyframe(0, duration: 0.14)
        }
        KeyframeTrack(\.presence) {
            LinearKeyframe(1, duration: 0.58)
            LinearKeyframe(0, duration: 0.08)
        }
    }

}

/// Values that change on the way to the island.
private struct Flight {
    /// From card to drop.
    var fold = 0.0
    /// From its place to the island.
    var travel = 0.0
    /// How much speed deforms the drop.
    var stretch = 0.0
    /// Opacity.
    var presence = 1.0
}
