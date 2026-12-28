import KaleidoBoard
import SwiftUI
import WidgetKit

/// What plays, with its controls.
struct MusicWidget: Widget {
    /// The system remembers the kind.
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: WidgetName.music.rawValue, provider: BoardProvider()) { entry in
            SongView(song: entry.board.song).board(entry.board)
        }
        .configurationDisplayName("Music").description("What plays on this Mac, in any app.").supportedFamilies([.systemSmall, .systemMedium])
    }
}

private struct SongView: View {
    let song: WidgetBoard.Song?
    @Environment(\.widgetFamily) private var family

    var body: some View {
        if family == .systemSmall {
            VStack(alignment: .leading, spacing: 8) {
                cover(side: 56)
                words
                Spacer(minLength: 0)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        } else {
            HStack(spacing: 16) {
                cover(side: 124)
                VStack(alignment: .leading, spacing: 2) {
                    words
                    Spacer(minLength: 0)
                    HStack(spacing: 4) {
                        button("backward.fill", "Previous", .previous)
                        button(song?.isPlaying == true ? "pause.fill" : "play.fill", song?.isPlaying == true ? "Pause" : "Play", .playPause)
                        button("forward.fill", "Next", .next)
                    }
                    .padding(.leading, -8)
                }
                Spacer(minLength: 0)
            }
        }
    }

    @ViewBuilder private var words: some View {
        if let song {
            Text(verbatim: song.title).font(.body.weight(.semibold)).lineLimit(2)
            Text(verbatim: song.artist).font(.callout).foregroundStyle(.secondary).lineLimit(1)
        } else {
            Text("Nothing playing").font(.body.weight(.semibold))
        }
    }

    private func cover(side: CGFloat) -> some View {
        Group {
            if let image = song?.cover.flatMap(NSImage.init(data:)) {
                Image(nsImage: image).resizable().widgetAccentedRenderingMode(.fullColor).scaledToFill()
            } else {
                Image(systemName: "music.note").font(.system(size: side * 0.27, weight: .medium)).foregroundStyle(Palette.blush)
                    .frame(maxWidth: .infinity, maxHeight: .infinity).background(Palette.card)
            }
        }
        .frame(width: side, height: side).clipShape(.rect(cornerRadius: side * 0.11, style: .continuous))
    }

    private func button(_ symbol: String, _ name: LocalizedStringKey, _ request: WidgetRequest) -> some View {
        Button(intent: AskKaleido(request)) {
            Image(systemName: symbol).font(.system(size: 17, weight: .semibold)).frame(width: 36, height: 32).contentShape(.rect)
        }
        .buttonStyle(.plain).disabled(song == nil).accessibilityLabel(name)
    }
}

/// The focus timer.
struct FocusWidget: Widget {
    /// The system remembers the kind.
    var body: some WidgetConfiguration {
        StaticConfiguration(
            kind: WidgetName.focus.rawValue,
            provider: BoardProvider(moments: { if case .running(let end) = $0.countdown { [end] } else { [] } })
        ) { entry in
            FocusView(countdown: entry.countdown).board(entry.board)
        }
        .configurationDisplayName("Focus timer").description("Start and pause 25 minutes of focus.").supportedFamilies([.systemSmall])
    }
}

extension BoardEntry {
    /// A countdown that already ended is off, even if the app is closed.
    fileprivate var countdown: WidgetBoard.Countdown {
        if case .running(let end) = board.countdown, end <= date { .off } else { board.countdown }
    }
}

private struct FocusView: View {
    let countdown: WidgetBoard.Countdown

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text("Focus").font(.callout.weight(.semibold)).foregroundStyle(Palette.sun).widgetAccentable()
            Spacer(minLength: 0)
            time.font(.system(size: 36, weight: .semibold)).monospacedDigit().lineLimit(1).minimumScaleFactor(0.6)
            Spacer(minLength: 0)
            Button(intent: AskKaleido(.timer)) {
                Image(systemName: isRunning ? "pause.fill" : "play.fill").font(.system(size: 14, weight: .semibold)).foregroundStyle(.black)
                    .frame(maxWidth: .infinity).frame(height: 30).background(Palette.sun, in: .capsule)
            }
            .buttonStyle(.plain).accessibilityLabel(isRunning ? "Pause" : "Start")
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var isRunning: Bool { if case .running = countdown { true } else { false } }

    @ViewBuilder private var time: some View {
        switch countdown {
        case .off: Text(Duration.seconds(25 * 60), format: .time(pattern: .minuteSecond))
        case .running(let end): Text(timerInterval: .now...max(.now, end), countsDown: true)
        case .paused(let seconds): Text(Duration.seconds(seconds), format: .time(pattern: .minuteSecond))
        }
    }
}

/// Processor, graphics and memory. macOS limits how often a widget changes, so it says when it was measured.
struct LoadWidget: Widget {
    /// The system remembers the kind.
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: WidgetName.load.rawValue, provider: BoardProvider()) { entry in
            LoadView(load: entry.board.load).board(entry.board)
        }
        .configurationDisplayName("Processor and memory").description("How busy this Mac is. Press it to measure again.")
        .supportedFamilies([.systemSmall])
    }
}

private struct LoadView: View {
    let load: WidgetBoard.Load?

    var body: some View {
        Button(intent: AskKaleido(.measure)) {
            VStack(alignment: .leading, spacing: 7) {
                meter("Processor", load?.processor, Palette.mint)
                if let graphics = load?.graphics { meter("Graphics", graphics, Palette.sun) }
                meter("Memory", load?.memory, Palette.sky)
                if let at = load?.at { Text(at, style: .time).font(.caption).foregroundStyle(.secondary) }
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
    }

    private func meter(_ name: LocalizedStringKey, _ fraction: Double?, _ color: Color) -> some View {
        VStack(spacing: 4) {
            HStack(alignment: .firstTextBaseline) {
                Text(name).font(.caption.weight(.semibold)).foregroundStyle(color).lineLimit(1)
                Spacer(minLength: 4)
                Text((fraction ?? 0).formatted(.percent.precision(.fractionLength(0)))).font(.callout.weight(.semibold)).monospacedDigit()
                    .opacity(fraction == nil ? 0.3 : 1)
            }
            GeometryReader { space in
                Capsule().fill(.white.opacity(0.15)).overlay(alignment: .leading) {
                    Capsule().fill(color).frame(width: space.size.width * min(1, fraction ?? 0)).widgetAccentable()
                }
            }
            .frame(height: 5)
        }
        .accessibilityElement(children: .combine)
    }
}

/// The weather of the user's town.
struct WeatherWidget: Widget {
    /// The system remembers the kind.
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: WidgetName.weather.rawValue, provider: BoardProvider()) { entry in
            SkyView(weather: entry.board.weather).board(entry.board)
        }
        .configurationDisplayName("Weather").description("The town you write in Settings, Connections.")
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}

private struct SkyView: View {
    let weather: WidgetBoard.Weather
    @Environment(\.widgetFamily) private var family

    var body: some View {
        switch weather {
        case .off: note(String(localized: "Weather")) { Text("Write your town in Kaleido: Settings, Connections.") }
        case .waiting(let town): note(town) { Text("Asking…") }
        case .failed(let town): note(town) { Text("The weather did not arrive. It will be asked for again in a while.") }
        case .known(let town, let now, let ahead, let low, let high):
            VStack(alignment: .leading, spacing: 0) {
                HStack(alignment: .top) {
                    VStack(alignment: .leading, spacing: 0) {
                        Text(verbatim: town).font(.callout.weight(.semibold))
                        Text(verbatim: now.degrees).font(.system(size: 36, weight: .medium))
                    }
                    if family != .systemSmall {
                        Spacer(minLength: 12)
                        details(now, low, high, alignment: .trailing)
                    }
                }
                Spacer(minLength: 8)
                if family == .systemSmall { details(now, low, high, alignment: .leading) } else { hours(ahead) }
            }
            .lineLimit(1).frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private func details(_ now: WidgetBoard.Sky, _ low: String, _ high: String, alignment: HorizontalAlignment) -> some View {
        VStack(alignment: alignment, spacing: 2) {
            symbol(now).font(.title3)
            Text(verbatim: now.name).font(.callout.weight(.medium))
            Text("H:\(high) L:\(low)").font(.callout.monospacedDigit()).foregroundStyle(.secondary)
        }
    }

    private func hours(_ ahead: [WidgetBoard.Sky]) -> some View {
        HStack(spacing: 0) {
            ForEach(ahead, id: \.self) { step in
                VStack(spacing: 4) {
                    Text(step.at, format: .dateTime.hour()).font(.caption).foregroundStyle(.secondary)
                    symbol(step).font(.body).frame(height: 16)
                    Text(verbatim: step.degrees).font(.callout.weight(.medium)).monospacedDigit()
                }
                .frame(maxWidth: .infinity).accessibilityElement(children: .combine)
            }
        }
    }

    private func symbol(_ sky: WidgetBoard.Sky) -> some View {
        Image(systemName: sky.symbol).symbolRenderingMode(.palette)
            .foregroundStyle(sky.colors.first?.color ?? .white, sky.colors.last?.color ?? .white).accessibilityLabel(Text(verbatim: sky.name))
    }

    private func note(_ title: String, @ViewBuilder _ content: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(verbatim: title).font(.callout.weight(.semibold)).foregroundStyle(Palette.sky).widgetAccentable()
            content().font(.body).foregroundStyle(.secondary)
            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
