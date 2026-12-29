import AppKit
import KaleidoCore
import KaleidoPorts
import SwiftUI

/// Now playing, laid out like the system player.
struct MusicView: View {
    /// Feature state.
    let model: MusicModel
    /// Playlists, favorites and search.
    @Bindable var library: LibraryModel
    /// Words of what plays.
    let lyrics: LyricsModel
    /// Volume of each app.
    @Bindable var mixer: MixerModel
    @State private var scrub: Double?

    var body: some View {
        VStack(spacing: 12) {
            HStack(spacing: 14) {
                CoverArt(model: model, size: 64)
                    .scaleEffect(model.isPlaying ? 1 : 0.9)
                    .animation(.spring(response: 0.45, dampingFraction: 0.6), value: model.isPlaying)
                VStack(alignment: .leading, spacing: 2) {
                    if let media = model.media?.reading {
                        Text(verbatim: media.title).font(.title3.weight(.semibold))
                        Text(verbatim: [media.artist, model.appName].filter { !$0.isEmpty }.joined(separator: " · ")).font(.callout).foregroundStyle(
                            .secondary)
                        if model.cover == nil, model.coverAccess == .notAsked || model.coverAccess == .denied {
                            Button("Show the cover") { Task { await model.allowCover() } }
                                .buttonStyle(.plain).font(.callout.weight(.medium)).foregroundStyle(Palette.blush)
                                .help("macOS asks whether Kaleido may read it from the app that plays.")
                        }
                    } else {
                        Text("Nothing playing").font(.title3.weight(.semibold))
                        Text("Play a song or a video in any app").font(.callout).foregroundStyle(.secondary)
                    }
                }
                .lineLimit(1)
                .id(model.media?.reading.title)
                .transition(.blurReplace)
                Spacer(minLength: 8)
                if model.isPlaying { Equalizer(height: 20).transition(.blurReplace) }
            }
            if let media = model.media, media.reading.duration > 0 { progress(media) }
            HStack(spacing: 14) {
                if let length { skip("Back 10 seconds", "gobackward.10", by: -10, in: length) }
                transport("Previous", "backward.fill", size: 20, .previous)
                transport(
                    model.isPlaying ? "Pause" : "Play", model.isPlaying ? "pause.fill" : "play.fill", size: 30, model.isPlaying ? .pause : .play)
                transport("Next", "forward.fill", size: 20, .next)
                if let length { skip("Forward 10 seconds", "goforward.10", by: 10, in: length) }
            }
            .frame(maxWidth: .infinity)
            .overlay(alignment: .leading) {
                HStack(spacing: 0) {
                    libraryButton
                    mixerButton
                }
            }
            .overlay(alignment: .trailing) { if lyrics.canSearch { lyricsButton.transition(.blurReplace) } }
            if library.isOpen || model.media == nil { LibraryPanel(model: library).transition(.blurReplace) }
            if lyrics.isOpen, lyrics.canSearch { LyricsPanel(model: lyrics, music: model).transition(.blurReplace) }
            if mixer.isOpen { MixerPanel(model: mixer).transition(.blurReplace) }
            if let problem = model.problem {
                Text(problem).font(.callout).foregroundStyle(Palette.ember).multilineTextAlignment(.center).transition(.blurReplace)
            }
        }
        .background(alignment: .topLeading) { glow }
        .animation(Motion.content, value: model.media?.reading.title)
        .animation(Motion.content, value: model.isPlaying)
        .animation(Motion.content, value: model.coverAccess)
        .animation(Motion.content, value: model.problem)
        .animation(Motion.expand, value: library.isOpen)
        .animation(Motion.expand, value: lyrics.isOpen)
        .animation(Motion.expand, value: mixer.isOpen)
        .animation(Motion.content, value: lyrics.canSearch)
    }

    /// Seconds of what plays. Nothing without an end, such as a live stream, can be skipped through.
    private var length: TimeInterval? { model.media.map(\.reading.duration).flatMap { $0 > 0 ? $0 : nil } }

    /// The cover's own colors, blurred behind it.
    @ViewBuilder private var glow: some View {
        if let cover = model.cover {
            Image(nsImage: cover)
                .resizable()
                .frame(width: 150, height: 110)
                .blur(radius: 46)
                .opacity(model.isPlaying ? 0.55 : 0.2)
                .offset(x: -24, y: -20)
                .allowsHitTesting(false)
                .accessibilityHidden(true)
                .transition(.opacity)
        }
    }

    private var libraryButton: some View {
        panelButton("Search and playlists", "magnifyingglass", isOn: library.isOpen) {
            library.isOpen.toggle()
            if library.isOpen { (mixer.isOpen, lyrics.isOpen) = (false, false) }
        }
    }

    private var mixerButton: some View {
        panelButton("Volume of each app", "slider.vertical.3", isOn: mixer.isOpen) {
            mixer.isOpen.toggle()
            if mixer.isOpen { (lyrics.isOpen, library.isOpen) = (false, false) }
        }
    }

    private var lyricsButton: some View {
        panelButton("Lyrics", lyrics.isOpen ? "quote.bubble.fill" : "quote.bubble", isOn: lyrics.isOpen) {
            lyrics.isOpen.toggle()
            if lyrics.isOpen { (mixer.isOpen, library.isOpen) = (false, false) }
        }
    }

    private func panelButton(_ name: LocalizedStringKey, _ symbol: String, isOn: Bool, _ action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: symbol).font(.system(size: 17)).foregroundStyle(isOn ? Palette.blush : .secondary)
                .contentTransition(.symbolEffect(.replace)).frame(width: 40, height: 40).contentShape(.rect)
        }
        .buttonStyle(PressStyle())
        .accessibilityLabel(name)
        .help(name)
    }

    /// Smaller and quieter than the change of song.
    private func skip(_ title: LocalizedStringKey, _ symbol: String, by seconds: TimeInterval, in length: TimeInterval) -> some View {
        transport(title, symbol, size: 15, width: 36, .seek(min(length, max(0, model.position(at: .now) + seconds))))
            .foregroundStyle(.secondary)
            .help(title)
    }

    private func transport(
        _ title: LocalizedStringKey, _ symbol: String, size: CGFloat, width: CGFloat = 44, _ command: @autoclosure @escaping () -> PlayerCommand
    ) -> some View {
        Button {
            Task { await model.send(command()) }
        } label: {
            Image(systemName: symbol)
                .font(.system(size: size))
                .contentTransition(.symbolEffect(.replace.downUp))
                .frame(width: width, height: 40)
                .contentShape(.rect)
        }
        .buttonStyle(PressStyle())
        .accessibilityLabel(title)
    }

    private func progress(_ media: NowPlaying) -> some View {
        TimelineView(.periodic(from: .now, by: media.reading.isPlaying ? 1 : 60)) { context in
            let position = scrub ?? model.position(at: context.date)
            HStack(spacing: 10) {
                Text(clock(position)).frame(width: 40, alignment: .leading)
                Scrubber(name: "Position", fraction: position / media.reading.duration) {
                    scrub = $0 * media.reading.duration
                } commit: {
                    guard let target = scrub else { return }
                    Task {
                        await model.send(.seek(target))
                        scrub = nil
                    }
                }
                Text(verbatim: "-" + clock(media.reading.duration - position)).frame(width: 40, alignment: .trailing)
            }
            .font(.caption.monospacedDigit())
            .foregroundStyle(.secondary)
            .contentTransition(.numericText())
            .animation(.linear(duration: 1), value: scrub == nil ? position : 0)
        }
    }

    private func clock(_ seconds: TimeInterval) -> String {
        Duration.seconds(Int(max(0, seconds))).formatted(.time(pattern: .minuteSecond))
    }
}

/// Song cover, or the app's icon when there is none.
struct CoverArt: View {
    /// Source of the cover.
    let model: MusicModel
    /// Side length.
    let size: CGFloat

    var body: some View {
        Group {
            if let cover = model.cover {
                Image(nsImage: cover).resizable().aspectRatio(contentMode: .fill).frame(width: size, height: size).clipShape(
                    .rect(cornerRadius: size * 0.18, style: .continuous))
            } else if model.isFindingCover {
                Shimmer(radius: size * 0.18)
            } else if let url = NSWorkspace.shared.urlForApplication(withBundleIdentifier: model.media?.reading.appId ?? "com.apple.Music") {
                Image(nsImage: NSWorkspace.shared.icon(forFile: url.path)).resizable()
            } else {
                Image(systemName: "music.note")
            }
        }
        .frame(width: size, height: size)
        .id(model.cover)
        .transition(.blurReplace)
        .animation(Motion.content, value: model.cover)
        .animation(Motion.content, value: model.isFindingCover)
        .accessibilityHidden(true)
    }
}

/// Bars that dance while music plays. Decorative: it does not read the audio.
struct Equalizer: View {
    /// Height of the tallest bar.
    let height: CGFloat
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 20, paused: reduceMotion)) { context in
            let time = context.date.timeIntervalSinceReferenceDate
            HStack(spacing: height * 0.14) {
                ForEach(0..<4, id: \.self) { bar in
                    let wave = sin(time * (4.1 + Double(bar) * 1.3) + Double(bar) * 1.7) * 0.5 + 0.5
                    Capsule().frame(width: height * 0.16, height: height * (0.25 + 0.75 * wave))
                }
            }
            .frame(height: height)
        }
        .accessibilityHidden(true)
    }
}
