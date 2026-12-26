import SwiftUI

/// What the island shows while the user talks and while the answer comes.
struct VoiceView: View {
    /// Shared with typed requests.
    let model: AssistantModel

    var body: some View {
        VStack(spacing: 12) {
            Bloom(level: level, echo: echo, isThinking: model.isThinking)
            Text(verbatim: model.input.isEmpty ? String(localized: "I'm listening") : model.input)
                .font(.title2.weight(.medium))
                .foregroundStyle(model.input.isEmpty || model.isThinking ? .secondary : .primary)
                .multilineTextAlignment(.center)
                .lineLimit(4)
                .truncationMode(.head)
                .contentTransition(.interpolate)
                .animation(Motion.content, value: model.input)
            Text(hint).font(.callout).foregroundStyle(.secondary).contentTransition(.interpolate)
        }
        .frame(maxWidth: .infinity)
        .accessibilityElement(children: .combine)
    }

    private var level: Double { Double(model.levels.last ?? 0) }
    private var echo: Double { Double(model.levels.suffix(10).reduce(0, +)) / 10 }

    private var hint: LocalizedStringKey {
        if model.isThinking { return "Thinking…" }
        return model.isHolding ? "Release to send, Escape to cancel" : "Pause to send, Escape to cancel"
    }
}

/// A click runs one action; holding runs another until the button is released.
struct HoldButton<Label: View>: View {
    /// Runs on a click.
    let tap: () -> Void
    /// Runs when the hold begins.
    let hold: () -> Void
    /// Runs when the hold ends.
    let release: () -> Void
    /// Content of the button.
    @ViewBuilder let label: Label
    @State private var waiting: Task<Void, Never>?
    @State private var isHeld = false
    @State private var isPressed = false

    var body: some View {
        label
            .scaleEffect(isPressed ? 0.86 : 1)
            .animation(.spring(response: 0.25, dampingFraction: 0.6), value: isPressed)
            .gesture(
                DragGesture(minimumDistance: 0)
                    .onChanged { _ in
                        guard !isPressed else { return }
                        isPressed = true
                        waiting = Task {
                            try? await Task.sleep(for: TalkKey.patience)
                            guard !Task.isCancelled else { return }
                            isHeld = true
                            hold()
                        }
                    }
                    .onEnded { _ in end() }
            )
            .onDisappear { if isPressed { end(cancelled: true) } }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isButton)
            .accessibilityAction { tap() }
    }

    private func end(cancelled: Bool = false) {
        waiting?.cancel()
        if isHeld { release() } else if !cancelled { tap() }
        (isHeld, isPressed) = (false, false)
    }
}

/// Tells a press from a hold.
final class TalkKey {
    /// How long a press lasts before it means "listen".
    static let patience = Duration.milliseconds(280)
    private let hold: () -> Void
    private let release: (_ held: Bool) -> Void
    private var waiting: Task<Void, Never>?
    private var isHeld = false

    /// `release` learns whether the key was held long enough.
    init(hold: @escaping () -> Void, release: @escaping (_ held: Bool) -> Void) {
        self.hold = hold
        self.release = release
    }

    /// The key went down.
    func down() {
        waiting?.cancel()
        isHeld = false
        waiting = Task { [weak self] in
            try? await Task.sleep(for: Self.patience)
            guard !Task.isCancelled, let self else { return }
            isHeld = true
            hold()
        }
    }

    /// The key went up.
    func up() {
        guard let waiting else { return }
        waiting.cancel()
        self.waiting = nil
        release(isHeld)
    }

    /// The key turned out to be part of something else, such as typing a symbol.
    func abandon() {
        guard !isHeld else { return }
        waiting?.cancel()
        waiting = nil
    }
}
