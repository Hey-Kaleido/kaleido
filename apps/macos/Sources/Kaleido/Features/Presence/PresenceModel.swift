import Foundation
import KaleidoCore
import KaleidoInfrastructure
import KaleidoPorts
import Observation

/// Keeps the Mac awake and the user available in chat apps.
@Observable
final class PresenceModel {
    @ObservationIgnored private let core: KaleidoCore
    /// Result of the last evaluation.
    private(set) var state = AwakeState(reasons: [], presenceActive: false)
    /// Whether Accessibility access is granted.
    private(set) var authorized = false
    /// The user's preferences; every change is saved and applied.
    var settings: Settings {
        didSet { if settings != oldValue { state = core.updateSettings(settings: settings) } }
    }

    /// Reads the saved preferences from the core.
    init(core: KaleidoCore) {
        self.core = core
        settings = core.settings()
    }

    /// True while any rule applies.
    var isAwake: Bool { !state.reasons.isEmpty }

    /// True while the user's own session is on.
    var isManual: Bool { state.reasons.contains { if case .manual = $0 { true } else { false } } }

    /// True while chat apps are being told the user is here.
    var isPresent: Bool { state.presenceActive && authorized }

    /// End of the manual session, if it has one.
    var deadline: Date? {
        for case .manual(let until?) in state.reasons { return until.date }
        return nil
    }

    /// One sentence that explains the current state.
    var summary: String {
        guard let first = state.reasons.first else { return String(localized: "Your Mac can sleep") }
        return switch first {
        case .manual(nil): String(localized: "Until you turn it off")
        case .manual: String(localized: "Until \(deadline?.formatted(date: .omitted, time: .shortened) ?? "")")
        case .app(let name): String(localized: "While \(name) is open")
        case .workHours: String(localized: "During your work hours")
        case .agents: String(localized: "While your agents are working")
        }
    }

    /// Re-evaluates every rule. Call about once per second.
    func tick() {
        let next = core.tick()
        if next != state { state = next }
        let trusted = MacHost.isPresenceTrusted
        if trusted != authorized { authorized = trusted }
    }

    /// Reads again what the core changed by itself.
    func refresh() {
        settings = core.settings()
        tick()
    }

    /// Starts a manual session.
    func start(_ span: AwakeSpan) {
        state = core.start(span: span)
        settings = core.settings()
    }

    /// Ends the manual session.
    func stop() { state = core.stop() }

    /// Moves the end of a timed session later.
    func extend() { state = core.extend() }

    /// Lengths offered on the island.
    var spans: [AwakeSpan] { [.indefinite] + settings.spanMinutes.sorted().map(AwakeSpan.minutes) + [.untilMinute(settings.untilMinute)] }

    /// Changes the clock time offered as "until", and the session that uses it.
    func setUntil(_ minute: UInt16) {
        settings.untilMinute = minute
        if isManual, case .untilMinute = settings.lastSpan { start(.untilMinute(minute)) }
    }

    /// Ends the manual session, or repeats the last one.
    func toggle() { isManual ? stop() : start(settings.lastSpan) }

    /// Turns presence on or off, asking for access when it is missing.
    func setPresence(_ enabled: Bool) {
        settings.presenceEnabled = enabled
        if enabled, !authorized { MacHost.requestPresenceAccess() }
    }
}
