import Foundation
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
    /// Adds an event to the default calendar.
    func createMeeting(title: String, start: Date, end: Date) async throws
    /// Adds a reminder to the default list.
    func createTodo(title: String, due: Date?, hasTime: Bool) async throws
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
}

/// Why a player command failed.
public enum PlayerError: Error {
    /// No supported player is open.
    case noPlayer
    /// The user has not allowed automation.
    case notAllowed
    /// The player did not respond.
    case failed
}

/// Follows and controls whichever player is active.
@MainActor
public protocol MusicPlayer: AnyObject {
    /// Called when the media or its state changes.
    var onChange: ((MediaReading?) -> Void)? { get set }
    /// Runs a command on the active player.
    func send(_ command: PlayerCommand) async throws
    /// Cover of the given media, when the player offers one without a prompt.
    func artwork(for media: MediaReading) async -> Data?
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
}

/// Why a system request failed.
public enum ToolError: Error, Equatable {
    /// Nothing has that name.
    case notFound(String)
    /// The user has not allowed automation.
    case notAllowed
    /// The system refused.
    case failed
}

/// Uses the operating system on the user's behalf.
public protocol SystemTools: Sendable {
    /// Runs one request.
    func run(_ tool: SystemTool) async throws -> ToolOutcome
}

extension VoiceInput {
    /// Nothing to prepare by default.
    public func prepare() async {}
}
