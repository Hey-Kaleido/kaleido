import AppKit
import KaleidoBoard
import KaleidoCore
import KaleidoPorts
import Observation

/// Keeps the widgets of macOS up to date. The user adds them from the gallery of the system.
@Observable
final class WidgetsModel {
    @ObservationIgnored private let shelf: any WidgetShelf
    @ObservationIgnored private let day: DayModel
    @ObservationIgnored private let music: MusicModel
    @ObservationIgnored private let timer: TimerModel
    @ObservationIgnored private let week: WeekModel
    @ObservationIgnored private let weather: WeatherModel
    @ObservationIgnored private let desktop: DesktopModel
    @ObservationIgnored private var published: WidgetBoard?
    @ObservationIgnored private var cover: (image: NSImage, data: Data?)?
    @ObservationIgnored private var ticks = 0
    private static let placedSeconds = 20
    private static let focusMinutes: UInt32 = 25
    /// Widgets the user has.
    private(set) var placed: Set<WidgetName> = []

    /// Draws what the other features know.
    init(
        shelf: any WidgetShelf, day: DayModel, music: MusicModel, timer: TimerModel, week: WeekModel, weather: WeatherModel, desktop: DesktopModel
    ) {
        (self.shelf, self.day, self.music, self.timer) = (shelf, day, music, timer)
        (self.week, self.weather, self.desktop) = (week, weather, desktop)
    }

    /// Answers the buttons of the widgets until cancelled.
    func watch() async { for await request in shelf.requests() { await answer(request) } }

    /// Writes the board when something changed. Call about once per second.
    func tick() {
        if ticks % Self.placedSeconds == 0 { Task { await look() } }
        ticks += 1
        desktop.tick(isWanted: placed.contains(.load))
        weather.tick(isWanted: placed.contains(.weather))
        publish()
    }

    /// Learns which widgets the user has. Without any, what they showed is removed from the disk.
    func look() async {
        guard let names = await shelf.placed() else { return }
        placed = names
        guard names.isEmpty else { return }
        try? shelf.clear()
        published = nil
    }

    /// Does what a button asks. Anything on this Mac could send the message, so none of them can do harm.
    func answer(_ request: WidgetRequest) async {
        switch request {
        case .previous: await music.send(.previous)
        case .playPause: await music.send(music.isPlaying ? .pause : .play)
        case .next: await music.send(.next)
        case .timer: timer.isOn ? timer.toggle() : timer.start(minutes: Self.focusMinutes)
        case .measure: await desktop.measure()
        }
        publish()
    }

    private func publish() {
        let next = board, changes = next.changes(from: published)
        // Without widgets nothing is written: what the user has today stays in memory.
        guard !changes.isEmpty, !placed.isEmpty, (try? shelf.publish(next, drawing: changes.intersection(placed))) != nil else { return }
        published = next
    }

    /// What the widgets would show now.
    var board: WidgetBoard {
        var board = WidgetBoard()
        board.tint = desktop.theme.parts
        board.day =
            day.meetings.filter { Calendar.current.isDateInToday($0.start.date) }
            .map { .init(title: $0.title, starts: $0.isAllDay ? nil : $0.start.date, ends: $0.end.date) }
            + day.todos.map { .init(title: $0.title, starts: $0.hasTime ? $0.due?.date : nil, ends: nil) }
        board.song = music.media.map {
            .init(title: $0.reading.title, artist: $0.reading.artist, isPlaying: $0.reading.isPlaying, cover: smallCover())
        }
        board.countdown =
            switch timer.state {
            case .off: .off
            case .running(let end, _): .running(until: end.date)
            case .paused(let left, _): .paused(seconds: Int(left))
            }
        board.load = desktop.load
        board.week = week.days.map(\.board)
        board.weather = weather.board
        return board
    }

    private func smallCover() -> Data? {
        guard let image = music.cover else { return nil }
        if let cover, cover.image === image { return cover.data }
        let data = image.thumbnail(side: 256)
        cover = (image, data)
        return data
    }
}

extension NSImage {
    /// A square JPEG, small enough for a widget.
    fileprivate func thumbnail(side: Int) -> Data? {
        guard
            let canvas = NSBitmapImageRep(
                bitmapDataPlanes: nil, pixelsWide: side, pixelsHigh: side, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0), size.width > 0, size.height > 0
        else { return nil }
        let scale = CGFloat(side) / min(size.width, size.height), whole = CGSize(width: size.width * scale, height: size.height * scale)
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: canvas)
        draw(in: CGRect(x: (CGFloat(side) - whole.width) / 2, y: (CGFloat(side) - whole.height) / 2, width: whole.width, height: whole.height))
        NSGraphicsContext.restoreGraphicsState()
        return canvas.representation(using: .jpeg, properties: [.compressionFactor: 0.8])
    }
}

extension DayMosaic {
    /// The day as the widget draws it.
    fileprivate var board: WidgetBoard.Day {
        .init(
            date: startsAt.date, leaves: (0..<4).map { index in pieces.indices.last { $0 % 4 == index }.map { pieces[$0].brand } },
            count: pieces.count, isAhead: isAhead, isToday: isToday)
    }
}

extension WeatherModel {
    /// The weather as the widget draws it.
    fileprivate var board: WidgetBoard.Weather {
        guard let town else { return .off }
        guard let report else { return hasFailed ? .failed(town: town.name) : .waiting(town: town.name) }
        return .known(
            town: town.name, now: report.now.board, ahead: report.ahead.map(\.board), low: report.day.low.degrees, high: report.day.high.degrees)
    }
}

extension WeatherStep {
    fileprivate var board: WidgetBoard.Sky {
        let colors = sky.brands(isNight: isNight)
        return .init(at: at.date, symbol: sky.symbol(isNight: isNight), colors: [colors.0, colors.1], name: sky.name, degrees: celsius.degrees)
    }
}
