import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// OBS on this Mac: what it is doing, and the connection that follows it.
@Observable
final class StudioModel {
    /// State of the connection.
    enum Link: Equatable {
        /// Not connected.
        case off
        /// Waiting for OBS.
        case connecting
        /// Following it.
        case on
        /// What went wrong.
        case failed(String)
    }

    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let secrets: any SecretStore
    @ObservationIgnored private var obs: ObsStudio?
    @ObservationIgnored private var nextTry = Date.distantPast
    @ObservationIgnored private var generation = 0
    /// What OBS is doing.
    private(set) var state = Studio(isRecording: false, isLive: false)
    /// State of the connection.
    private(set) var link = Link.off
    private static let secret = "obs.localhost"
    private static let pause: TimeInterval = 20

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
        guard presence.settings.followsStudio, link == .off, .now >= nextTry else { return }
        Task { await connect(asking: false) }
    }

    /// Connects with a new password and remembers it.
    func connect(password: String) async {
        do { if password.isEmpty { try secrets.delete(Self.secret) } else { try secrets.save(password, for: Self.secret) } } catch {
            link = .failed(error.localizedDescription)
            return
        }
        presence.settings.followsStudio = true
        await connect(asking: true)
    }

    /// Closes the connection and forgets the password.
    func disconnect() {
        generation += 1
        presence.settings.followsStudio = false
        try? secrets.delete(Self.secret)
        (obs, link) = (nil, .off)
        state = Studio(isRecording: false, isLive: false)
    }

    /// Starts or ends something in OBS. Returns what went wrong, if anything.
    func act(_ action: StudioAction) async -> String? {
        guard let obs else { return String(localized: "OBS is not connected. Set it up in Settings, Recording.") }
        do {
            try await obs.act(action: action)
            return nil
        } catch { return Self.explain(error) }
    }

    private func connect(asking: Bool) async {
        guard link != .connecting, obs == nil else { return }
        nextTry = .now + Self.pause
        generation += 1
        let current = generation
        link = .connecting
        do {
            let made = try await connectObs(
                port: presence.settings.studioPort, password: try secrets.read(Self.secret), listener: Relay(model: self, generation: current))
            guard current == generation else { return }
            (obs, link) = (made, .on)
        } catch {
            guard current == generation else { return }
            // A closed OBS is normal; anything else needs the user.
            if case StudioFailure.NotRunning = error, !asking { link = .off } else { link = .failed(Self.explain(error)) }
        }
    }

    fileprivate func received(_ next: Studio, from generation: Int) { if generation == self.generation { state = next } }

    fileprivate func closed(_ generation: Int) {
        guard generation == self.generation else { return }
        // It may close before `connect` learns that it opened.
        self.generation += 1
        (obs, link) = (nil, .off)
        state = Studio(isRecording: false, isLive: false)
        nextTry = .now + Self.pause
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

    @MainActor init(model: StudioModel, generation: Int) {
        let (stream, news) = AsyncStream.makeStream(of: Studio?.self)
        self.news = news
        Task { @MainActor [weak model] in
            for await state in stream { if let state { model?.received(state, from: generation) } else { model?.closed(generation) } }
        }
    }

    nonisolated func studioChanged(studio: Studio) { news.yield(studio) }
    nonisolated func studioLinkClosed() {
        news.yield(nil)
        news.finish()
    }
}
