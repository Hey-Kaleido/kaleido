import KaleidoBoard
import SwiftUI
import WidgetKit

/// The widgets of Kaleido in the gallery of macOS.
@main
struct KaleidoWidgets: WidgetBundle {
    /// In the order they are offered.
    var body: some Widget {
        DayWidget()
        MusicWidget()
        FocusWidget()
        WeatherWidget()
        WeekWidget()
        ClockWidget()
        LoadWidget()
    }
}

/// The board at a moment.
struct BoardEntry: TimelineEntry {
    /// When it is shown.
    let date: Date
    /// What the app wrote.
    let board: WidgetBoard
}

/// Reads what the app wrote. The app asks for a new timeline when something changes.
struct BoardProvider: TimelineProvider {
    /// Later moments when the same board looks different.
    var moments: @Sendable (WidgetBoard) -> [Date] = { _ in [] }
    /// Whether to ask for more moments after the last one.
    var repeats = false

    func placeholder(in context: Context) -> BoardEntry { BoardEntry(date: .now, board: .sample) }

    func getSnapshot(in context: Context, completion: @escaping (BoardEntry) -> Void) {
        completion(BoardEntry(date: .now, board: context.isPreview ? .sample : BoardFile.shared.read() ?? WidgetBoard()))
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<BoardEntry>) -> Void) {
        let board = BoardFile.shared.read() ?? WidgetBoard(), now = Date.now
        let dates = [now] + moments(board).filter { $0 > now }.sorted()
        completion(Timeline(entries: dates.map { BoardEntry(date: $0, board: board) }, policy: repeats ? .atEnd : .never))
    }
}

extension WidgetBoard {
    /// What the gallery shows, invented.
    static var sample: WidgetBoard {
        var board = WidgetBoard()
        let now = Date.now, calendar = Calendar.current
        let hour = calendar.dateInterval(of: .hour, for: now)?.end ?? now
        board.day = [
            Row(title: String(localized: "Team meeting"), starts: hour, ends: hour + 3600),
            Row(title: String(localized: "Pay the electricity bill"), starts: nil, ends: nil),
        ]
        board.song = Song(title: "Paper Boats", artist: "Marea Norte", isPlaying: true, cover: nil)
        board.load = Load(processor: 0.24, graphics: 0.12, memory: 0.58, at: now)
        let monday = calendar.dateInterval(of: .weekOfYear, for: now)?.start ?? now
        let leaves: [[BrandColor?]] = [
            [.sun, .ember, .sky, .mint], [.sun, .sky, .ember, nil], [.ember, .mint, .sun, .sky], [.sky, .sun, nil, nil], [nil, nil, nil, nil],
            [nil, nil, nil, nil], [nil, nil, nil, nil],
        ]
        board.week = leaves.enumerated().map { index, colors in
            Day(
                date: calendar.date(byAdding: .day, value: index, to: monday) ?? monday, leaves: colors, count: colors.compactMap(\.self).count,
                isAhead: index > 3, isToday: index == 3)
        }
        let sky = { (hours: Double, symbol: String, degrees: String) in
            Sky(
                at: hour + hours * 3600, symbol: symbol, colors: symbol == "sun.max.fill" ? [.sun, .sun] : [.white, .sun], name: "", degrees: degrees)
        }
        board.weather = .known(
            town: "Kioto", now: sky(0, "sun.max.fill", "21°"),
            ahead: [sky(1, "sun.max.fill", "22°"), sky(2, "sun.max.fill", "23°"), sky(3, "cloud.sun.fill", "22°"), sky(4, "cloud.sun.fill", "20°")],
            low: "14°", high: "23°")
        return board
    }
}

extension View {
    /// Black with the color of the island, or whatever the system draws when it tints the desktop.
    func board(_ board: WidgetBoard) -> some View {
        foregroundStyle(.white).environment(\.colorScheme, .dark)
            .containerBackground(for: .widget) {
                ZStack {
                    Color.black
                    if let tint = board.tint, tint.count == 3 { ThemeGradient(tint: Color(red: tint[0], green: tint[1], blue: tint[2])) }
                }
            }
    }
}
