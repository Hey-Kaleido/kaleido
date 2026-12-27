import AppKit
import KaleidoPorts
import SwiftUI

/// Where sound comes out, and one row for each app that makes it.
struct MixerPanel: View {
    /// Feature state.
    let model: MixerModel
    private static let row: CGFloat = 42
    private static let mostRows = 5

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if model.outputs.count > 1 { outputs }
            if model.apps.isEmpty {
                Text("No app is making sound.").font(.callout).foregroundStyle(.secondary).frame(maxWidth: .infinity).padding(.vertical, 14)
            } else {
                ScrollView {
                    VStack(spacing: 0) { ForEach(model.apps) { AppRow(model: model, app: $0).frame(height: Self.row) } }.padding(.horizontal, 12)
                }
                .scrollIndicators(.never)
                .frame(height: Self.row * CGFloat(min(model.apps.count, Self.mostRows)))
                .background(Palette.card, in: .rect(cornerRadius: Metrics.cardRadius, style: .continuous))
            }
            if let problem = model.problem {
                Text(verbatim: problem).font(.callout).foregroundStyle(Palette.ember).fixedSize(horizontal: false, vertical: true)
            }
        }
        .animation(Motion.content, value: model.apps)
        .animation(Motion.content, value: model.problem)
    }

    private var outputs: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                ForEach(model.outputs) { output in
                    let isUsed = output.id == model.output
                    Button {
                        model.use(output)
                    } label: {
                        Text(verbatim: output.name).font(.callout.weight(.medium)).foregroundStyle(isUsed ? .black : .white).lineLimit(1)
                            .padding(.horizontal, 12).frame(height: 28)
                            .background(isUsed ? AnyShapeStyle(Palette.blush) : AnyShapeStyle(Palette.card), in: .capsule).contentShape(.capsule)
                    }
                    .buttonStyle(PressStyle())
                    .accessibilityAddTraits(isUsed ? .isSelected : [])
                }
            }
        }
        .scrollIndicators(.never)
        .accessibilityLabel("Play through")
    }
}

private struct AppRow: View {
    let model: MixerModel
    let app: SoundingApp

    var body: some View {
        let volume = model.volume(of: app), isMuted = volume == 0
        HStack(spacing: 10) {
            if let url = app.url { Image(nsImage: NSWorkspace.shared.icon(forFile: url.path)).resizable().frame(width: 24, height: 24) }
            Text(verbatim: app.name).font(.body).lineLimit(1).frame(width: 130, alignment: .leading)
            Scrubber(name: "Volume", fraction: Double(volume) / 100, color: isMuted ? .secondary : Palette.blush) { set(UInt8(($0 * 100).rounded())) }
            Group { isMuted ? Text("Muted") : Text(verbatim: "\(volume)%") }.font(.callout.monospacedDigit()).foregroundStyle(.secondary)
                .lineLimit(1).fixedSize().frame(width: 58, alignment: .trailing)
            Button {
                set(isMuted ? 100 : 0)
            } label: {
                Image(systemName: isMuted ? "speaker.slash.fill" : "speaker.wave.2.fill").font(.callout.weight(.semibold))
                    .foregroundStyle(isMuted ? Palette.ember : .white).contentTransition(.symbolEffect(.replace)).frame(width: 28, height: 28)
                    .background(Palette.card, in: .circle).contentShape(.circle)
            }
            .buttonStyle(PressStyle())
            .accessibilityLabel(isMuted ? "Unmute" : "Mute")
            .help(isMuted ? "Unmute" : "Mute")
        }
    }

    private func set(_ percent: UInt8) { Task { await model.set(percent, for: app) } }
}
