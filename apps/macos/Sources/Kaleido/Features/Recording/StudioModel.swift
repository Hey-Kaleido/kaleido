import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// OBS on this Mac: what it is doing, and the connection that follows it.
@Observable
final class StudioModel {
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let secrets: any SecretStore
    @ObservationIgnored private var obs: ObsStudio?
    @ObservationIgnored private let connection = Connection(pause: 20)
    /// What OBS is doing.
    private(set) var state = Studio(isRecording: false, isLive: false)
    /// State of the connection.
    var link: Connection.State { connection.state }
    private static let secret = "obs.localhost"

    /// Connects by itself later, if the user asked for it before.
    init(presence: PresenceModel, secrets: any SecretStore) {
        self.presence = presence
        self.secrets = secrets
    }

    /// Whether OBS is recording or live.
    var isOnAir: Bool { state.isRecording || state.isLive }

    /// Local port of OBS.
    var port: Int {
        get { Int(presence.settings.studioPort) }
        set { presence.settings.studioPort = UInt16(exactly: newValue) ?? presence.settings.studioPort }
    }

    /// Reconnects once OBS opens. Call about once per second.
    func tick() {
        guard presence.settings.followsStudio, connection.isDue else { return }
        Task { await connect(asking: false) }
    }

    /// Connects with a new password and remembers it.
    func connect(password: String) async {
        do {
            if !password.isEmpty {
                try secrets.save(password, for: Self.secret)
            } else if !presence.settings.followsStudio {
                try secrets.delete(Self.secret)
            }
        } catch {
            connection.refuse(error.localizedDescription)
            return
        }
        presence.settings.followsStudio = true
        await connect(asking: true)
    }

    /// Closes the connection and forgets the password.
    func disconnect() {
        connection.leave()
        presence.settings.followsStudio = false
        try? secrets.delete(Self.secret)
        obs = nil
        state = Studio(isRecording: false, isLive: false)
    }

    /// Starts or ends something in OBS. Returns what went wrong, if anything.
    func act(_ action: StudioAction) async -> String? {
        guard let obs else { return String(localized: "OBS is not connected. Set it up in Settings, Connections.") }
        do {
            try await obs.act(action: action)
            return nil
        } catch { return Self.explain(error) }
    }

    private func connect(asking: Bool) async {
        guard let attempt = connection.begin() else { return }
        do {
            let made = try await connectObs(
                port: presence.settings.studioPort, password: try secrets.read(Self.secret), listener: Relay(model: self, attempt: attempt))
            if connection.opened(attempt) { obs = made }
        } catch {
            // A closed OBS is normal; anything else needs the user.
            if case StudioFailure.NotRunning = error, !asking { connection.failed(attempt) } else { connection.failed(attempt, Self.explain(error)) }
        }
    }

    fileprivate func received(_ next: Studio, from attempt: UInt64) { if connection.takes(attempt) { state = next } }

    fileprivate func closed(_ attempt: UInt64) {
        guard connection.closed(attempt) else { return }
        obs = nil
        state = Studio(isRecording: false, isLive: false)
    }

    #if DEBUG
        /// Shows an invented state in snapshots.
        func pretend(_ state: Studio) { self.state = state }
    #endif

    private static func explain(_ error: any Error) -> String {
        guard let failure = error as? StudioFailure else { return error.localizedDescription }
        return switch failure {
        case .NotRunning: String(localized: "Open OBS and turn on its WebSocket server.")
        case .WrongPassword: String(localized: "OBS did not accept that password.")
        case .Unreachable: String(localized: "OBS did not answer in time.")
        case .Failed(let detail): String(localized: "OBS answered: \(detail)")
        }
    }
}

/// Brings the news from OBS to the main thread, in order.
private final class Relay: StudioListener {
    private let news: AsyncStream<Studio?>.Continuation

    @MainActor init(model: StudioModel, attempt: UInt64) {
        let (stream, news) = AsyncStream.makeStream(of: Studio?.self)
        self.news = news
        Task { @MainActor [weak model] in
            for await state in stream { if let state { model?.received(state, from: attempt) } else { model?.closed(attempt) } }
        }
    }

    nonisolated func studioChanged(studio: Studio) { news.yield(studio) }
    nonisolated func studioLinkClosed() {
        news.yield(nil)
        news.finish()
    }
}
