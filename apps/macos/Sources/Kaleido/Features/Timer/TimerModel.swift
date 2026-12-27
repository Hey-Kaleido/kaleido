import KaleidoCore
import Observation

/// The countdown kept by the core.
@Observable
final class TimerModel {
    @ObservationIgnored private let core: KaleidoCore
    /// Current countdown.
    private(set) var state = TimerState.off
    /// Called once when the countdown reaches zero.
    @ObservationIgnored var onFinish: () -> Void = {}

    /// Shares the core with the other features.
    init(core: KaleidoCore) { self.core = core }

    /// True while running or paused.
    var isOn: Bool { state != .off }

    /// Starts a countdown, replacing any other.
    func start(minutes: UInt32) {
        core.startTimer(minutes: minutes)
        state = core.timer()
    }

    /// Pauses or resumes.
    func toggle() {
        core.toggleTimer()
        state = core.timer()
    }

    /// Cancels the countdown.
    func stop() {
        core.stopTimer()
        state = .off
    }

    /// Reads again what the core changed by itself.
    func refresh() { state = core.timer() }

    /// Checks for the end. Call about once per second.
    func tick() {
        guard core.takeFinishedTimer() else { return }
        state = .off
        onFinish()
    }
}
