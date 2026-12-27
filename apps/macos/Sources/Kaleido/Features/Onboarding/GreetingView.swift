import SwiftUI

/// Fills the screen like a new Mac: writes the greeting by hand, then the mark unfolds.
struct GreetingView: View {
    /// Called when the user goes on, at any moment.
    let finish: () -> Void
    @State private var isWriting = false
    @State private var written: CGFloat = 0
    @State private var awake = false
    @State private var explained = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        ZStack {
            Color.black
            Aurora()
            words
            Button("Continue", action: finish)
                .buttonStyle(.borderedProminent)
                .buttonBorderShape(.capsule)
                .controlSize(.extraLarge)
                .keyboardShortcut(.defaultAction)
                .opacity(explained ? 1 : 0)
                .frame(maxHeight: .infinity, alignment: .bottom)
                .padding(.bottom, 90)
        }
        .contentShape(.rect)
        .onTapGesture { finish() }
        .onExitCommand { finish() }
        .foregroundStyle(.white)
        .ignoresSafeArea()
        .environment(\.colorScheme, .dark)
        .task { await perform() }
    }

    private var words: some View {
        VStack(spacing: 40) {
            greeting
            KaleidoMark(mood: awake ? .awake : .asleep, size: 52)
                .shadow(color: Palette.ember.opacity(awake ? 0.5 : 0), radius: 24)
                .opacity(explained ? 1 : 0)
            Text("I'm Kaleido. All your little tools, in one piece, at the top of your screen.")
                .font(.title2)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: 520)
                .opacity(explained ? 1 : 0)
                .offset(y: explained ? 0 : 8)
        }
    }

    @ViewBuilder private var greeting: some View {
        let word = String(localized: "Hello")
        if let writing = Handwriting(word) {
            writing
                .trim(from: 0, to: written)
                .stroke(.white, style: StrokeStyle(lineWidth: word.count > 5 ? 15 : 20, lineCap: .round, lineJoin: .round))
                // A round cap would leave a dot before the pen moves.
                .opacity(isWriting ? 1 : 0)
                .frame(width: 680, height: 292)
                .accessibilityElement()
                .accessibilityLabel(Text(verbatim: word))
        } else {
            Text(verbatim: word).font(.system(size: 130, weight: .bold)).opacity(written)
        }
    }

    private func perform() async {
        guard !reduceMotion else {
            (isWriting, written, awake, explained) = (true, 1, true, true)
            return
        }
        try? await Task.sleep(for: .seconds(0.8))
        isWriting = true
        withAnimation(.timingCurve(0.45, 0.05, 0.35, 1, duration: 3)) { written = 1 }
        try? await Task.sleep(for: .seconds(3))
        withAnimation(.smooth(duration: 0.9)) { explained = true }
        try? await Task.sleep(for: .seconds(0.7))
        withAnimation(.spring(response: 0.6, dampingFraction: 0.55)) { awake = true }
    }
}
