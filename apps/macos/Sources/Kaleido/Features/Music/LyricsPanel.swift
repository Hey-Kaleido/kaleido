import KaleidoCore
import SwiftUI

/// Words that move with the music: the line being sung is bright and the rest waits in the dark.
struct LyricsPanel: View {
    /// Feature state.
    let model: LyricsModel
    /// Tells the position.
    let music: MusicModel
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    private static let height: CGFloat = 156

    var body: some View {
        Group {
            if !model.isAllowed {
                invitation
            } else {
                switch model.state {
                case .idle, .searching: ProgressView().controlSize(.small)
                case .missing: Text("Nobody has written these words down yet.").foregroundStyle(.secondary)
                case .failed:
                    VStack(spacing: 8) {
                        Text("The lyrics did not arrive.").foregroundStyle(.secondary)
                        Button("Try again", action: model.retry).buttonStyle(.plain).foregroundStyle(Palette.blush)
                    }
                case .found(let lyrics): words(lyrics)
                }
            }
        }
        .font(.callout)
        .frame(maxWidth: .infinity)
        .frame(height: Self.height)
        .animation(Motion.content, value: model.state)
        .animation(Motion.content, value: model.isAllowed)
    }

    private var invitation: some View {
        VStack(spacing: 10) {
            Text("See the words of your songs?").font(.body.weight(.semibold))
            Text(
                "Kaleido asks lrclib.net, a free database. It sends the title, the artist and the length of the songs whose words you open, and nothing else."
            )
            .foregroundStyle(.secondary).multilineTextAlignment(.center)
            Button("Look them up") { model.isAllowed = true }.buttonStyle(.plain).font(.body.weight(.medium)).foregroundStyle(Palette.blush)
        }
        .padding(.horizontal, 24)
    }

    private func words(_ lyrics: Lyrics) -> some View {
        TimelineView(.periodic(from: .now, by: music.isPlaying && lyrics.isTimed ? 0.25 : 60)) { context in
            let current = model.line(at: music.position(at: context.date))
            ScrollViewReader { reader in
                ScrollView {
                    VStack(alignment: .leading, spacing: 10) {
                        ForEach(lyrics.lines.indices, id: \.self) { index in line(lyrics, index, current: current) }
                    }
                    .padding(.vertical, lyrics.isTimed ? Self.height / 2 - 14 : 12)
                }
                .scrollIndicators(.never)
                .onChange(of: current, initial: true) { _, next in
                    withAnimation(reduceMotion ? nil : Motion.expand) { reader.scrollTo(next ?? 0, anchor: lyrics.isTimed ? .center : .top) }
                }
            }
        }
        .mask {
            LinearGradient(
                stops: [
                    .init(color: .clear, location: 0), .init(color: .black, location: 0.22), .init(color: .black, location: 0.78),
                    .init(color: .clear, location: 1),
                ],
                startPoint: .top, endPoint: .bottom)
        }
    }

    private func line(_ lyrics: Lyrics, _ index: Int, current: Int?) -> some View {
        let line = lyrics.lines[index], isNow = index == current || !lyrics.isTimed
        return Button {
            Task { await music.send(.seek(line.at)) }
        } label: {
            Text(verbatim: line.text.isEmpty ? "♪" : line.text)
                .font(lyrics.isTimed ? .title3.weight(.semibold) : .body)
                .foregroundStyle(.white.opacity(isNow ? 1 : 0.35))
                .frame(maxWidth: .infinity, alignment: .leading)
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .allowsHitTesting(lyrics.isTimed)
        .animation(Motion.content, value: isNow)
        .accessibilityAddTraits(isNow && lyrics.isTimed ? .isSelected : [])
        .id(index)
    }
}
