import Foundation

/// The widgets macOS offers in its gallery. The raw value is what the system remembers, so it never changes.
public enum WidgetName: String, Codable, CaseIterable, Sendable {
    /// Time and date.
    case clock
    /// Events and reminders of today.
    case day
    /// What is playing.
    case music
    /// The focus timer.
    case focus
    /// Processor, graphics and memory.
    case load
    /// What got done this week.
    case week
    /// The weather of the user's town.
    case weather
}

/// What a button of a widget asks the app to do.
public enum WidgetRequest: String, CaseIterable, Sendable {
    /// Go back a song.
    case previous
    /// Play or pause.
    case playPause
    /// Skip a song.
    case next
    /// Start, pause or resume the focus timer.
    case timer
    /// Measure the Mac again.
    case measure

    /// Name of the message between the widget and the app. It carries nothing else.
    public var message: String { "com.heykaleido.mac.widget.\(rawValue)" }
}

/// Everything the widgets show. The app writes it and the widgets only read it; it never leaves this Mac.
public struct WidgetBoard: Codable, Equatable, Sendable {
    /// Something to do or to attend today.
    public struct Row: Codable, Equatable, Hashable, Sendable {
        /// What it is.
        public var title: String
        /// When it starts; nil when it has no hour.
        public var starts: Date?
        /// When it stops being news; nil for a reminder.
        public var ends: Date?

        /// A meeting has an end, a reminder does not.
        public init(title: String, starts: Date?, ends: Date?) { (self.title, self.starts, self.ends) = (title, starts, ends) }
    }

    /// What plays.
    public struct Song: Codable, Equatable, Sendable {
        /// Title of the song or video.
        public var title: String
        /// Who plays it.
        public var artist: String
        /// Whether it is playing now.
        public var isPlaying: Bool
        /// Small picture; nil when there is none.
        public var cover: Data?

        /// Describes what plays.
        public init(title: String, artist: String, isPlaying: Bool, cover: Data?) {
            (self.title, self.artist, self.isPlaying, self.cover) = (title, artist, isPlaying, cover)
        }
    }

    /// The focus timer.
    public enum Countdown: Codable, Equatable, Sendable {
        /// Nothing counts.
        case off
        /// Counts until a moment.
        case running(until: Date)
        /// Waits with these seconds left.
        case paused(seconds: Int)
    }

    /// How busy the Mac was at a moment.
    public struct Load: Codable, Equatable, Sendable {
        /// Processor use from 0 to 1.
        public var processor: Double
        /// Graphics use from 0 to 1; nil when the system does not tell.
        public var graphics: Double?
        /// Memory in use from 0 to 1.
        public var memory: Double
        /// When it was measured.
        public var at: Date

        /// Describes a measure.
        public init(processor: Double, graphics: Double?, memory: Double, at: Date) {
            (self.processor, self.graphics, self.memory, self.at) = (processor, graphics, memory, at)
        }
    }

    /// One day of the weekly mosaic.
    public struct Day: Codable, Equatable, Hashable, Sendable {
        /// Midnight of that day.
        public var date: Date
        /// Color of each of the four leaves; nil while it is off.
        public var leaves: [BrandColor?]
        /// How many pieces it has.
        public var count: Int
        /// Whether it has not come yet.
        public var isAhead: Bool
        /// Whether it is today.
        public var isToday: Bool

        /// Describes a day.
        public init(date: Date, leaves: [BrandColor?], count: Int, isAhead: Bool, isToday: Bool) {
            (self.date, self.leaves, self.count, self.isAhead, self.isToday) = (date, leaves, count, isAhead, isToday)
        }
    }

    /// The sky at a moment, ready to draw.
    public struct Sky: Codable, Equatable, Hashable, Sendable {
        /// When.
        public var at: Date
        /// SF Symbol.
        public var symbol: String
        /// Colors of its two layers.
        public var colors: [BrandColor]
        /// Name for people who listen to the screen.
        public var name: String
        /// Temperature in the unit of the user.
        public var degrees: String

        /// Describes the sky.
        public init(at: Date, symbol: String, colors: [BrandColor], name: String, degrees: String) {
            (self.at, self.symbol, self.colors, self.name, self.degrees) = (at, symbol, colors, name, degrees)
        }
    }

    /// The weather of the user's town.
    public enum Weather: Codable, Equatable, Sendable {
        /// The user has not written a town.
        case off
        /// The service has not answered yet.
        case waiting(town: String)
        /// The service did not answer.
        case failed(town: String)
        /// What is known.
        case known(town: String, now: Sky, ahead: [Sky], low: String, high: String)
    }

    /// Color at the bottom, as red, green and blue from 0 to 1; nil for black.
    public var tint: [Double]?
    /// Events and reminders of today, in order.
    public var day: [Row] = []
    /// What plays; nil when nothing does.
    public var song: Song?
    /// The focus timer.
    public var countdown = Countdown.off
    /// The last measure; nil before the first.
    public var load: Load?
    /// Seven days, Monday first.
    public var week: [Day] = []
    /// The weather.
    public var weather = Weather.off

    /// An empty board.
    public init() {}

    /// Widgets that must be drawn again when this board replaces another.
    public func changes(from old: WidgetBoard?) -> Set<WidgetName> {
        guard let old, old.tint == tint else { return Set(WidgetName.allCases) }
        var names: Set<WidgetName> = []
        if old.day != day { names.insert(.day) }
        if old.song != song { names.insert(.music) }
        if old.countdown != countdown { names.insert(.focus) }
        if old.load != load { names.insert(.load) }
        if old.week != week { names.insert(.week) }
        if old.weather != weather { names.insert(.weather) }
        return names
    }
}

/// Where the board is kept.
public struct BoardFile: Sendable {
    /// Place of the file.
    public let url: URL

    /// Uses another place, for tests.
    public init(url: URL) { self.url = url }

    /// The one shared by the app and its widgets. A widget lives in a sandbox, so its own home is not the user's.
    public static var shared: BoardFile {
        let home = getpwuid(getuid()).flatMap { $0.pointee.pw_dir }.map { String(cString: $0) } ?? NSHomeDirectory()
        return BoardFile(url: URL(filePath: home).appending(path: "Library/Application Support/Kaleido/Widgets/board.json"))
    }

    /// The last board; nil when there is none or it cannot be read.
    public func read() -> WidgetBoard? { (try? Data(contentsOf: url)).flatMap { try? JSONDecoder().decode(WidgetBoard.self, from: $0) } }

    /// Replaces the board. Only the user can read the file.
    public func write(_ board: WidgetBoard) throws {
        let files = FileManager.default
        try files.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
        try JSONEncoder().encode(board).write(to: url, options: .atomic)
        try files.setAttributes([.posixPermissions: 0o600], ofItemAtPath: url.path)
    }

    /// Deletes the board, if there is one.
    public func remove() throws {
        guard FileManager.default.fileExists(atPath: url.path) else { return }
        try FileManager.default.removeItem(at: url)
    }
}
