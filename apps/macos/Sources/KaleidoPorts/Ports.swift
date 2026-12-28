import Foundation
import KaleidoBoard
import KaleidoCore

/// Whether the user lets Kaleido use something.
public enum AccessState: Sendable {
    /// The system has not asked yet.
    case notAsked
    /// Allowed.
    case granted
    /// Refused, or restricted by an administrator.
    case denied
}

/// The two stores that make up the day.
public enum AgendaKind: Sendable {
    /// Calendar events.
    case calendar
    /// Reminders.
    case reminders
}

/// Why something was not saved.
public enum AgendaError: Error {
    /// The user has not allowed access.
    case accessDenied(AgendaKind)
    /// There is no default calendar or list.
    case noDestination(AgendaKind)
}

/// Reads and writes the user's calendar and reminders.
public protocol AgendaStore: Sendable {
    /// Current permission, without asking.
    func access(_ kind: AgendaKind) async -> AccessState
    /// Shows the system prompt and returns the answer.
    func requestAccess(_ kind: AgendaKind) async -> Bool
    /// Events in a range, earliest first. Empty without access.
    func meetings(from start: Date, to end: Date) async -> [Meeting]
    /// Unfinished reminders due before a date, earliest first. Empty without access.
    func openTodos(dueBefore end: Date) async -> [Todo]
    /// Adds an event to the default calendar. When it repeats, `start` is the first time.
    func createMeeting(title: String, start: Date, end: Date, repeats: Repeat?) async throws
    /// Adds a reminder to the default list. When it repeats, `due` is the first time.
    func createTodo(title: String, due: Date?, hasTime: Bool, repeats: Repeat?) async throws
    /// Marks a reminder as done, or as pending again.
    func setTodo(id: String, done: Bool) async throws
    /// Yields whenever another app or device changes the data.
    func changes() -> AsyncStream<Void>
}

/// What a player can be told to do.
public enum PlayerCommand: Sendable {
    /// Start or resume.
    case play
    /// Pause.
    case pause
    /// Skip forward.
    case next
    /// Go back.
    case previous
    /// Jump to a position in seconds.
    case seek(TimeInterval)
    /// Mix the order of the songs, or not.
    case shuffle(Bool)
    /// Start again at the end, or not.
    case repeats(Bool)
    /// Mark the song as a favorite.
    case favorite
}

/// Why a player command failed.
public enum PlayerError: Error {
    /// No supported player is open.
    case noPlayer
    /// The user has not allowed automation.
    case notAllowed
    /// The app with this name does not let others do that.
    case refused(by: String)
    /// The player did not respond.
    case failed
}

/// Follows and controls whichever player is active.
@MainActor
public protocol MusicPlayer: AnyObject {
    /// Called when the media or its state changes.
    var onChange: ((MediaReading?) -> Void)? { get set }
    /// Runs a command on the app of a service, or on the active player.
    func send(_ command: PlayerCommand, to service: MusicService?) async throws
}

/// Whether the picture of what plays can be read.
public enum ArtworkAccess: Sendable {
    /// It can.
    case granted
    /// macOS would ask the user first.
    case notAsked
    /// The user said no; only System Settings can change it.
    case denied
    /// The app that plays offers no picture.
    case unavailable
}

/// Finds the picture of what plays: the cover of a song or the thumbnail of a video.
public protocol ArtworkSource: Sendable {
    /// Whether the app that plays lets Kaleido read it. Never asks.
    func access(to app: String) async -> ArtworkAccess
    /// Asks the user. Returns true when they agree.
    func requestAccess(to app: String) async -> Bool
    /// The picture, only with permission.
    func artwork(for media: MediaReading) async -> Data?
}

/// A playlist or a song of the user's own library.
public struct MusicItem: Identifiable, Hashable, Sendable {
    /// Name that the library gives it.
    public let id: String
    /// Its title.
    public let title: String
    /// Who made it; empty for a playlist.
    public let artist: String
    /// Whether it is a list of songs.
    public let isPlaylist: Bool

    /// Describes one item.
    public init(id: String, title: String, artist: String, isPlaylist: Bool) {
        (self.id, self.title, self.artist, self.isPlaylist) = (id, title, artist, isPlaylist)
    }
}

/// Finds and plays music by name in the apps of this Mac.
public protocol MusicLibrary: Sendable {
    /// Music apps installed, the open one first.
    func services() async -> [MusicService]
    /// Whether the library of Apple Music can be read. Unavailable while the app is closed. Never asks.
    func access() async -> ArtworkAccess
    /// Opens Apple Music out of sight and asks the user. Returns true when they agree.
    func requestAccess() async -> Bool
    /// The user's playlists.
    func playlists() async -> [MusicItem]
    /// Songs of the library that fit a text, the best first.
    func songs(matching text: String) async -> [MusicItem]
    /// Picture of an item.
    func cover(of item: MusicItem) async -> Data?
    /// Plays an item of the library.
    func play(_ item: MusicItem) async throws
    /// Plays something from Spotify in its app.
    func play(uri: String) async throws
    /// Shows the results of a search inside an app.
    func search(_ text: String, in service: MusicService) async throws
}

/// What a voice session reports.
public enum VoiceEvent: Sendable {
    /// Everything heard so far.
    case text(String)
    /// Loudness from 0 to 1.
    case level(Float)
}

/// Why listening could not start.
public enum VoiceError: Error {
    /// The user has not allowed the microphone.
    case notAllowed
    /// This computer cannot transcribe the language.
    case unsupported
    /// This computer cannot transcribe at all.
    case unavailable
}

/// Turns speech into text on this computer.
@MainActor
public protocol VoiceInput: AnyObject {
    /// Gets the user's languages ready before they are needed.
    func prepare() async
    /// Starts listening. The stream ends after `finish()` or `stop()`.
    func start() async throws -> AsyncThrowingStream<VoiceEvent, any Error>
    /// Turns the microphone off; the stream ends once the last words are transcribed.
    func finish()
    /// Turns the microphone off and ends the stream at once.
    func stop()
}

/// A voice installed on this computer.
public struct VoiceChoice: Sendable, Equatable, Hashable {
    /// Identifier for the system.
    public let id: String
    /// Name on screen.
    public let name: String
    /// Language and region, such as "es-MX".
    public let language: String

    /// Describes a voice.
    public init(id: String, name: String, language: String) {
        self.id = id
        self.name = name
        self.language = language
    }
}

/// Turns text into speech on this computer.
@MainActor
public protocol VoiceOutput: AnyObject {
    /// Voices for the user's languages, best first.
    var voices: [VoiceChoice] { get }
    /// Whether the speakers are off.
    var isMuted: Bool { get }
    /// Two letters, or nil when it cannot be told.
    func language(of text: String) -> String?
    /// Says a text and returns when it ends or is stopped. An empty `voice` picks one; `speed` is 1 for normal.
    /// Without a `language` it is told from the text.
    func speak(_ text: String, language: String?, voice: String, speed: Double) async
    /// Learns what will be said next, with the same words `speak` will receive.
    func prepare(_ text: String, language: String?, voice: String, speed: Double)
    /// Stops at once.
    func stop()
}

extension VoiceOutput {
    /// Voices that start at once have nothing to prepare.
    public func prepare(_ text: String, language: String?, voice: String, speed: Double) {}
}

/// A text the user copied.
public struct CopiedText: Sendable, Equatable {
    /// The text; empty when it is a secret.
    public let text: String
    /// Whether the app that copied it marked it as private.
    public let isSecret: Bool

    /// Describes a copied text.
    public init(text: String, isSecret: Bool) {
        self.text = text
        self.isSecret = isSecret
    }
}

/// Notices what the user copies.
@MainActor
public protocol ClipboardSource: AnyObject {
    /// The text copied since the last call, if any.
    func next() -> CopiedText?
    /// Skips everything copied until now.
    func skip()
    /// Copies a text.
    func copy(_ text: String)
}

/// Keeps the user's keys. Implementations must never write them anywhere else.
public protocol SecretStore: Sendable {
    /// Whether a secret exists, without reading it.
    func contains(_ name: String) -> Bool
    /// Reads a secret, or nil when there is none.
    func read(_ name: String) throws -> String?
    /// Stores a secret, replacing the previous one.
    func save(_ secret: String, for name: String) throws
    /// Erases a secret, if there is one.
    func delete(_ name: String) throws
}

/// What came out of a system request.
public enum ToolOutcome: Sendable, Equatable {
    /// It happened, with nothing to tell.
    case done
    /// Files that match a search, best first.
    case files([URL])
    /// Battery charge from 0 to 100, and whether it is charging.
    case battery(percent: Int, isCharging: Bool)
    /// This computer has no battery.
    case noBattery
    /// Free and total disk space in bytes.
    case storage(free: Int64, total: Int64)
    /// Processor and graphics use from 0 to 1, and memory in bytes. Graphics are nil when the system does not tell.
    case load(processor: Double, graphics: Double?, usedMemory: Int64, totalMemory: Int64)
    /// This text was copied.
    case copied(String)
    /// The user changed their mind.
    case cancelled
    /// Several apps fit; the user must choose one.
    case choices([AppChoice])
}

/// An installed app.
public struct AppChoice: Sendable, Equatable, Hashable {
    /// Name on screen.
    public let name: String
    /// Where it is.
    public let url: URL

    /// Describes an app.
    public init(name: String, url: URL) {
        self.name = name
        self.url = url
    }
}

/// Why a system request failed.
public enum ToolError: Error, Equatable {
    /// Nothing has that name.
    case notFound(String)
    /// The user has not allowed automation.
    case notAllowed
    /// This computer cannot do it.
    case unsupported
    /// The app with this name does not let others do that.
    case refused(by: String)
    /// No browser is open.
    case noBrowser
    /// The system refused.
    case failed
}

/// Uses the operating system on the user's behalf.
public protocol SystemTools: Sendable {
    /// Runs one request.
    func run(_ tool: SystemTool) async throws -> ToolOutcome
}

/// Uses a web browser on the user's behalf.
public protocol WebBrowser: Sendable {
    /// Runs one request in a browser, or in the one in use.
    func run(_ action: BrowserAction, in browser: Browser?) async throws -> ToolOutcome
}

/// Finds places by name.
public protocol TownFinder: Sendable {
    /// Towns that match, the best first; empty when there is none. Sends only the name.
    func towns(named name: String) async throws -> [Town]
}

/// Thinks requests over and answers questions with a model of this Mac. Never uses the network.
public protocol Reasoner: LocalModel {
    /// Whether this Mac has a model that can answer now.
    var isReady: Bool { get }
    /// Gets it ready before the first request.
    func prepare()
}

extension VoiceInput {
    /// Nothing to prepare by default.
    public func prepare() async {}
}

/// Records the screen to a file.
@MainActor
public protocol ScreenRecorder: AnyObject {
    /// Called when a recording ends, by itself or not, with the finished file or what went wrong.
    var onEnd: ((Result<URL, any Error>) -> Void)? { get set }
    /// Lets the user choose what to record, then starts. Returns false when they change their mind.
    func start() async throws -> Bool
    /// Finishes the file.
    func stop() async
}

/// An app that makes sound.
public struct SoundingApp: Sendable, Equatable, Identifiable {
    /// Bundle identifier.
    public let id: String
    /// Name on screen.
    public let name: String
    /// Where it is, to show its icon.
    public let url: URL?

    /// Describes an app.
    public init(id: String, name: String, url: URL?) {
        self.id = id
        self.name = name
        self.url = url
    }
}

/// Where sound comes out.
public struct SoundOutput: Sendable, Equatable, Identifiable {
    /// Identifier that survives restarts.
    public let id: String
    /// Name on screen.
    public let name: String

    /// Describes an output.
    public init(id: String, name: String) {
        self.id = id
        self.name = name
    }
}

/// Why the volume of an app did not change.
public enum MixerError: Error, Equatable {
    /// Nothing arrived from the app: it is silent, or the user has not allowed it.
    case nothingHeard
    /// The system refused.
    case failed
}

/// Sets the volume of each app and chooses where sound comes out.
@MainActor
public protocol SoundMixer: AnyObject {
    /// Apps making sound now, by name.
    var apps: [SoundingApp] { get }
    /// Places where sound can come out.
    var outputs: [SoundOutput] { get }
    /// The one in use.
    var output: String? { get }
    /// Uses another output.
    func use(output: String) throws
    /// Makes an app sound at a volume from 0 to 1. One leaves it untouched.
    func set(volume: Double, for app: String) async throws
    /// Follows apps and outputs that changed. Call about once per second.
    func refresh()
}

/// How the switches of this computer are now.
public struct ControlState: Sendable, Equatable {
    /// Volume of the speakers from 0 to 1; nil when they have no control.
    public var volume: Double?
    /// Whether the speakers are off.
    public var isMuted: Bool
    /// Whether the microphone is off; nil when it has no switch.
    public var isMicrophoneMuted: Bool?
    /// Whether Wi-Fi is on; nil without a Wi-Fi card.
    public var isWiFiOn: Bool?
    /// Whether windows are dark.
    public var isDark: Bool

    /// Describes the switches.
    public init(volume: Double? = nil, isMuted: Bool = false, isMicrophoneMuted: Bool? = nil, isWiFiOn: Bool? = nil, isDark: Bool = false) {
        self.volume = volume
        self.isMuted = isMuted
        self.isMicrophoneMuted = isMicrophoneMuted
        self.isWiFiOn = isWiFiOn
        self.isDark = isDark
    }
}

/// Reads the switches of this computer. `SystemTools` moves the ones a sentence can ask for.
@MainActor
public protocol SystemControls: AnyObject {
    /// How they are now.
    func read() -> ControlState
    /// Changes the volume of the speakers, from 0 to 1.
    func set(volume: Double) throws
}

/// Why the natural voice was not installed.
public enum VoicePackError: Error, Equatable {
    /// The files could not be downloaded.
    case unreachable
    /// A file is not what it should be.
    case damaged
    /// The files could not be saved.
    case noRoom
    /// The user stopped it.
    case cancelled
}

/// A voice the user may download, which then works without the internet.
public struct VoicePack: Identifiable, Equatable, Sendable {
    /// Unique.
    public let id: String
    /// Its name.
    public let name: String
    /// Who made it.
    public let author: String
    /// Where its license can be read.
    public let license: URL?
    /// Languages it speaks, as two letters.
    public let languages: [String]
    /// Size of the download in bytes.
    public let size: Int64
    /// Whether it needs a lot of memory and time.
    public let isLarge: Bool
    /// Whether it can speak.
    public var isInstalled: Bool

    /// Describes a voice.
    public init(
        id: String, name: String, author: String, license: URL?, languages: [String], size: Int64, isLarge: Bool = false, isInstalled: Bool
    ) {
        (self.id, self.name, self.author, self.license) = (id, name, author, license)
        (self.languages, self.size, self.isLarge, self.isInstalled) = (languages, size, isLarge, isInstalled)
    }
}

/// The voices the user may download.
@MainActor
public protocol VoiceLibrary: AnyObject {
    /// All of them, installed or not.
    var packs: [VoicePack] { get }
    /// Downloads one. `progress` goes from 0 to 1. Cancel the task to stop.
    func install(_ id: VoicePack.ID, progress: @escaping @MainActor (Double) -> Void) async throws
    /// Erases one.
    func remove(_ id: VoicePack.ID) throws
}

/// A newer version of the app.
public struct AppUpdate: Equatable, Sendable {
    /// Its number, like "1.2.3".
    public let version: String
    /// Page that says what changed.
    public let notes: URL?
    /// Size of the download in bytes.
    public let size: Int64

    /// Describes a version.
    public init(version: String, notes: URL?, size: Int64) { (self.version, self.notes, self.size) = (version, notes, size) }
}

/// Why the app was not updated. It stays as it was.
public enum AppUpdateError: Error, Equatable {
    /// Too many questions; wait before asking again.
    case busy
    /// The published versions could not be reached.
    case unreachable
    /// The download is not what was published, or someone else signed it.
    case damaged
    /// The download could not be saved.
    case noRoom
    /// The user stopped it.
    case cancelled
    /// The app runs from a place where it cannot be replaced.
    case notMovable
    /// This copy was built from source, so no published version can take its place.
    case ownBuild
    /// macOS did not let the app be replaced.
    case notAllowed
}

/// Finds newer versions of the app and puts them in its place.
@MainActor
public protocol AppUpdater: AnyObject {
    /// The version that is running.
    var version: String { get }
    /// The newest version, or nil when this is it.
    func check() async throws -> AppUpdate?
    /// Downloads the version found last, makes sure the same person signed it, and replaces the app. `progress` goes from 0 to 1. Cancel the task to stop.
    func install(progress: @escaping @MainActor (Double) -> Void) async throws
    /// Quits and opens the app again.
    func relaunch() throws
}

/// A file another app is downloading.
public struct FileDownload: Identifiable, Equatable, Sendable {
    /// Unique while it lasts.
    public let id: UUID
    /// Name of the file, or empty while it has none.
    public let name: String
    /// How much is done, from 0 to 1. Nil when its size is unknown.
    public let fraction: Double?
    /// Seconds left, when the other app says so.
    public let secondsLeft: Double?
    /// Whether it can be stopped from here.
    public let isCancellable: Bool

    /// Describes a download.
    public init(id: UUID, name: String, fraction: Double?, secondsLeft: Double?, isCancellable: Bool) {
        (self.id, self.name, self.fraction, self.secondsLeft, self.isCancellable) = (id, name, fraction, secondsLeft, isCancellable)
    }
}

/// Follows the downloads of other apps. Never opens the files.
@MainActor
public protocol DownloadSource: AnyObject {
    /// Whether to follow them.
    var isOn: Bool { get set }
    /// The ones under way, oldest first.
    func read() -> [FileDownload]
    /// Asks the app that downloads it to stop.
    func cancel(_ id: FileDownload.ID)
}

/// The widgets of the system. Where they go, and which ones, is up to the user.
public protocol WidgetShelf: Sendable {
    /// Leaves the board where the widgets read it, and draws these again.
    func publish(_ board: WidgetBoard, drawing names: Set<WidgetName>) throws
    /// Removes the board, so nothing of the user's day stays behind.
    func clear() throws
    /// Widgets the user has on the desktop or in Notification Center; nil when the system does not say.
    func placed() async -> Set<WidgetName>?
    /// Buttons pressed on the widgets.
    func requests() -> AsyncStream<WidgetRequest>
}
