import KaleidoCore
import Observation

/// A connection with something outside. The core decides when to try and which answers are late; this puts it in words.
@Observable
final class Connection {
    /// State of the connection.
    enum State: Equatable {
        /// Not connected.
        case off
        /// Waiting for the other side.
        case connecting
        /// Following it.
        case on
        /// What went wrong.
        case failed(String)
    }

    @ObservationIgnored private let keeper: LinkKeeper
    /// State of the connection.
    private(set) var state = State.off

    /// Waits `pause` seconds between attempts.
    init(pause: UInt32) { keeper = LinkKeeper(pause: pause) }

    /// Whether to connect without being asked.
    var isDue: Bool { keeper.isDue() }

    /// Starts an attempt and returns its number; nil while there is one.
    func begin() -> UInt64? {
        let attempt = keeper.begin()
        sync()
        return attempt
    }

    /// Whether news from this attempt still matters.
    func takes(_ attempt: UInt64) -> Bool { keeper.takes(attempt: attempt) }

    /// The other side answered. False when it came too late.
    func opened(_ attempt: UInt64) -> Bool {
        defer { sync() }
        return keeper.opened(attempt: attempt)
    }

    /// It could not connect. Without a reason it is tried again in silence.
    func failed(_ attempt: UInt64, _ reason: String? = nil) {
        guard keeper.failed(attempt: attempt, isExpected: reason == nil) else { return }
        sync(reason)
    }

    /// It cannot even be tried until the user does something.
    func refuse(_ reason: String) {
        keeper.refuse()
        sync(reason)
    }

    /// The other side hung up. False when it came too late.
    func closed(_ attempt: UInt64) -> Bool {
        defer { sync() }
        return keeper.closed(attempt: attempt)
    }

    /// The user left.
    func leave() {
        keeper.leave()
        sync()
    }

    /// The user wants another try now.
    func retry() {
        keeper.retry()
        sync()
    }

    private func sync(_ reason: String? = nil) {
        let next: State =
            switch keeper.state() {
            case .off: .off
            case .connecting: .connecting
            case .on: .on
            case .failed: reason.map(State.failed) ?? state
            }
        if next != state { state = next }
    }
}
