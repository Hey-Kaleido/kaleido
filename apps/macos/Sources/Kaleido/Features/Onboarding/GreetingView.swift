import SwiftUI

/// First page of the welcome: writes the greeting by hand, then the mark unfolds.
struct GreetingView: View {
    @State private var isWriting = false
    @State private var written: CGFloat = 0
    @State private var awake = false
    @State private var explained = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        VStack(spacing: 24) {
            greeting
            KaleidoMark(mood: awake ? .awake : .asleep, size: 44)
                .shadow(color: Palette.ember.opacity(awake ? 0.5 : 0), radius: 20)
                .opacity(explained ? 1 : 0)
            Text("I'm Kaleido. All your little tools, in one piece, at the top of your screen.")
                .font(.title3)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: 380)
                .opacity(explained ? 1 : 0)
                .offset(y: explained ? 0 : 8)
        }
        .task { await perform() }
    }

    @ViewBuilder private var greeting: some View {
        let word = String(localized: "Hello")
        if let writing = Handwriting(word) {
            writing
                .trim(from: 0, to: written)
                .stroke(.white, style: StrokeStyle(lineWidth: word.count > 5 ? 10 : 13, lineCap: .round, lineJoin: .round))
                // A round cap would leave a dot before the pen moves.
                .opacity(isWriting ? 1 : 0)
                .frame(width: 440, height: 189)
                .accessibilityElement()
                .accessibilityLabel(Text(verbatim: word))
        } else {
            Text(verbatim: word).font(.system(size: 84, weight: .bold)).opacity(written)
        }
    }

    private func perform() async {
        guard !reduceMotion else {
            (isWriting, written, awake, explained) = (true, 1, true, true)
            return
        }
        try? await Task.sleep(for: .seconds(0.5))
        isWriting = true
        withAnimation(.timingCurve(0.45, 0.05, 0.35, 1, duration: 3)) { written = 1 }
        try? await Task.sleep(for: .seconds(3))
        withAnimation(.smooth(duration: 0.9)) { explained = true }
        try? await Task.sleep(for: .seconds(0.7))
        withAnimation(.spring(response: 0.6, dampingFraction: 0.55)) { awake = true }
    }
}
