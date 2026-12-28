import KaleidoCore
import KaleidoPorts
import SwiftUI

/// One widget: a black card with the tint of the theme. Drag it anywhere.
struct WidgetView: View {
    /// Whole app state.
    let model: AppModel
    /// What it shows.
    let kind: WidgetKind
    /// Called when the user lets go of it.
    let drop: () -> Void
    private static let radius: CGFloat = 26

    var body: some View {
        content
            .padding(16)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .foregroundStyle(.white)
            .background {
                RoundedRectangle(cornerRadius: Self.radius, style: .continuous).fill(.black)
                    .overlay {
                        RoundedRectangle(cornerRadius: Self.radius, style: .continuous)
                            .fill(LinearGradient(colors: [.clear, model.desktop.theme.tint], startPoint: .top, endPoint: .bottom))
                    }
                    .overlay { RoundedRectangle(cornerRadius: Self.radius, style: .continuous).strokeBorder(.white.opacity(0.08)) }
            }
            .contentShape(.rect(cornerRadius: Self.radius, style: .continuous))
            .gesture(WindowDragGesture().onEnded { _ in drop() })
            .allowsWindowActivationEvents(true)
            .contextMenu { Button("Remove from the Desktop") { model.desktop.set(kind, on: false) } }
            .environment(\.colorScheme, .dark)
            .accessibilityElement(children: .contain)
            .accessibilityLabel(Text(kind.title))
    }

    @ViewBuilder private var content: some View {
        switch kind {
        case .clock: ClockWidget()
        case .day: DayWidget(day: model.day)
        case .music: MusicWidget(music: model.music)
        case .focus: FocusWidget(timer: model.timer)
        case .load: LoadWidget(load: model.desktop.load)
        case .week: WeekMosaic(days: model.week.days, tile: 36)
        case .weather: WeatherWidget(model: model.weather) { model.island.requestedSettings = .connections }
        }
    }
}

private struct ClockWidget: View {
    var body: some View {
        TimelineView(.everyMinute) { context in
            VStack(alignment: .leading, spacing: 0) {
                Text(context.date, format: .dateTime.weekday(.wide)).font(.callout.weight(.semibold)).foregroundStyle(Palette.ember)
                Text(context.date, format: .dateTime.day().month(.wide)).font(.callout).foregroundStyle(.secondary)
                Spacer(minLength: 0)
                Text(context.date, format: .dateTime.hour(.defaultDigits(amPM: .omitted)).minute())
                    .font(.system(size: 46, weight: .semibold)).monospacedDigit().minimumScaleFactor(0.6)
            }
            .lineLimit(1)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}

private struct DayWidget: View {
    let day: DayModel
    private static let most = 4

    private var rows: [(id: String, title: String, time: Date?, color: Color)] {
        let now = Date.now
        let meetings = day.meetings.filter { $0.end.date > now && Calendar.current.isDateInToday($0.start.date) }
            .map { ("m" + $0.id, $0.title, $0.isAllDay ? nil : Optional($0.start.date), Palette.sky) }
        return meetings + day.todos.map { ("t" + $0.id, $0.title, $0.hasTime ? $0.due?.date : nil, Palette.ember) }
    }

    var body: some View {
        let shown = rows.prefix(Self.most)
        VStack(alignment: .leading, spacing: 9) {
            Text("Today").font(.callout.weight(.semibold)).foregroundStyle(Palette.ember)
            if shown.isEmpty { Text("Nothing left for today.").font(.body).foregroundStyle(.secondary) }
            ForEach(shown, id: \.id) { row in
                HStack(spacing: 9) {
                    Capsule().fill(row.color).frame(width: 3, height: 15)
                    Text(verbatim: row.title).font(.body).lineLimit(1)
                    Spacer(minLength: 6)
                    if let time = row.time { Text(time, style: .time).font(.callout.monospacedDigit()).foregroundStyle(.secondary) }
                }
            }
            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct MusicWidget: View {
    let music: MusicModel

    var body: some View {
        HStack(spacing: 16) {
            Group {
                if let cover = music.cover {
                    Image(nsImage: cover).resizable().scaledToFill()
                } else {
                    Image(systemName: "music.note").font(.system(size: 34, weight: .medium)).foregroundStyle(Palette.blush)
                        .frame(maxWidth: .infinity, maxHeight: .infinity).background(Palette.card)
                }
            }
            .frame(width: 128, height: 128)
            .clipShape(.rect(cornerRadius: 14, style: .continuous))
            VStack(alignment: .leading, spacing: 2) {
                if let media = music.media {
                    Text(verbatim: media.reading.title).font(.body.weight(.semibold)).lineLimit(2)
                    Text(verbatim: media.reading.artist).font(.callout).foregroundStyle(.secondary).lineLimit(1)
                } else {
                    Text("Nothing playing").font(.body.weight(.semibold))
                }
                Spacer(minLength: 0)
                HStack(spacing: 4) {
                    button("backward.fill", "Previous", .previous)
                    button(music.isPlaying ? "pause.fill" : "play.fill", music.isPlaying ? "Pause" : "Play", music.isPlaying ? .pause : .play)
                    button("forward.fill", "Next", .next)
                }
                .padding(.leading, -8)
            }
            Spacer(minLength: 0)
        }
    }

    private func button(_ symbol: String, _ name: LocalizedStringKey, _ command: PlayerCommand) -> some View {
        Button {
            Task { await music.send(command) }
        } label: {
            Image(systemName: symbol).font(.system(size: 17, weight: .semibold)).contentTransition(.symbolEffect(.replace)).frame(
                width: 36, height: 32
            )
            .contentShape(.rect)
        }
        .buttonStyle(PressStyle()).accessibilityLabel(name)
    }
}

private struct FocusWidget: View {
    let timer: TimerModel
    private static let minutes: UInt32 = 25

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text("Focus").font(.callout.weight(.semibold)).foregroundStyle(Palette.sun)
            Spacer(minLength: 0)
            time.font(.system(size: 36, weight: .semibold)).monospacedDigit().lineLimit(1).minimumScaleFactor(0.6)
            Spacer(minLength: 0)
            Button {
                timer.isOn ? timer.toggle() : timer.start(minutes: Self.minutes)
            } label: {
                Image(systemName: isRunning ? "pause.fill" : "play.fill").font(.system(size: 14, weight: .semibold)).foregroundStyle(.black)
                    .contentTransition(.symbolEffect(.replace)).frame(maxWidth: .infinity).frame(height: 30).background(Palette.sun, in: .capsule)
            }
            .buttonStyle(PressStyle())
            .accessibilityLabel(isRunning ? "Pause" : "Start")
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var isRunning: Bool { if case .running = timer.state { true } else { false } }

    @ViewBuilder private var time: some View {
        switch timer.state {
        case .off: Text(Duration.seconds(Int(Self.minutes) * 60), format: .time(pattern: .minuteSecond))
        case .running(let end, _): Text(timerInterval: .now...max(.now, end.date), countsDown: true)
        case .paused(let left, _): Text(Duration.seconds(Int(left)), format: .time(pattern: .minuteSecond))
        }
    }
}

private struct LoadWidget: View {
    let load: DesktopModel.Load?

    var body: some View {
        let memory = load.map { Double($0.used) / Double(max(1, $0.total)) }
        VStack(spacing: 10) {
            meter("Processor", load?.processor, Palette.mint)
            if let graphics = load?.graphics { meter("Graphics", graphics, Palette.sun) }
            meter("Memory", memory, Palette.sky)
        }
        .animation(Motion.content, value: load)
    }

    private func meter(_ name: LocalizedStringKey, _ fraction: Double?, _ color: Color) -> some View {
        VStack(alignment: .leading, spacing: 5) {
            HStack(alignment: .firstTextBaseline) {
                Text(name).font(.callout.weight(.semibold)).foregroundStyle(color).lineLimit(1)
                Spacer(minLength: 4)
                Text((fraction ?? 0).formatted(.percent.precision(.fractionLength(0)))).font(.title3.weight(.semibold)).monospacedDigit()
                    .contentTransition(.numericText()).opacity(fraction == nil ? 0.3 : 1)
            }
            GeometryReader { space in
                Capsule().fill(.white.opacity(0.15))
                    .overlay(alignment: .leading) { Capsule().fill(color).frame(width: space.size.width * min(1, fraction ?? 0)) }
            }
            .frame(height: 5)
        }
        .accessibilityElement(children: .combine)
    }
}
