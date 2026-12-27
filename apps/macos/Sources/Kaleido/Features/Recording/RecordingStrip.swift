import KaleidoCore
import SwiftUI

/// Says that the screen is being recorded or shown live, and ends it. Exists only meanwhile.
struct RecordingStrip: View {
    /// Kaleido's own recording.
    let recording: RecordingModel
    /// OBS.
    let studio: StudioModel
    @State private var problem: String?

    var body: some View {
        VStack(spacing: 8) {
            if let start = recording.startedAt {
                row("record.circle.fill", Text("Recording your screen"), Text(timerInterval: start...Date.distantFuture, countsDown: false)) {
                    await recording.stop()
                }
            }
            if studio.state.isRecording {
                row("record.circle.fill", Text("OBS is recording"), studioNote) { problem = await studio.act(.stopRecording) }
            }
            if studio.state.isLive {
                row("dot.radiowaves.left.and.right", Text("You are live"), studioNote) { problem = await studio.act(.stopStream) }
            }
        }
        .animation(Motion.content, value: studio.state)
        .animation(Motion.content, value: problem)
    }

    private var studioNote: Text { problem.map { Text(verbatim: $0).foregroundStyle(Palette.ember) } ?? Text(verbatim: "OBS") }

    private func row(_ symbol: String, _ title: Text, _ note: Text, stop: @escaping () async -> Void) -> some View {
        HStack(spacing: 10) {
            Image(systemName: symbol).font(.title3).foregroundStyle(Palette.ember).symbolEffect(.pulse).frame(width: 24)
            VStack(alignment: .leading, spacing: 1) {
                title.font(.body.weight(.medium))
                note.font(.callout.monospacedDigit()).foregroundStyle(.secondary)
            }
            .lineLimit(1)
            Spacer(minLength: 8)
            Button {
                Task { await stop() }
            } label: {
                Image(systemName: "stop.fill").font(.body.weight(.semibold)).foregroundStyle(Palette.ember).frame(width: 34, height: 34)
                    .background(Palette.card, in: .circle).contentShape(.circle)
            }
            .buttonStyle(PressStyle())
            .accessibilityLabel("Stop")
            .help("Stop")
        }
        .padding(.leading, 12)
        .padding(.trailing, 8)
        .frame(minHeight: 48)
        .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
    }
}
