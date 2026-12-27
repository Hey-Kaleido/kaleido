import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// The user's Discord call and the connection that follows it.
@Observable
final class CallModel {
    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let secrets: any SecretStore
    @ObservationIgnored private var discord: DiscordCall?
    @ObservationIgnored private let connection = Connection(pause: 20)
    /// The call the user is in.
    private(set) var call: Call?
    /// State of the connection.
    var link: Connection.State { connection.state }
    /// Whether the user allowed the connection before.
    private(set) var isAllowed = false
    private static let secret = "discord.com"

    /// Looks for an earlier permission without reading it.
    init(core: KaleidoCore, presence: PresenceModel, secrets: any SecretStore) {
        self.core = core
        self.presence = presence
        self.secrets = secrets
        isAllowed = secrets.contains(Self.secret)
    }

    /// Identifier of the user's Discord application.
    var appID: String {
        get { presence.settings.discordAppId }
        set { presence.settings.discordAppId = newValue.filter(\.isNumber) }
    }

    /// Reconnects by itself once Discord opens. Call about once per second.
    func tick() {
        guard isAllowed, !appID.isEmpty, connection.isDue else { return }
        Task { await connect(asking: false) }
    }

    /// Connects. Only when `asking` may Discord show its question.
    func connect(asking: Bool) async {
        guard let attempt = connection.begin() else { return }
        do {
            let permit = asking ? nil : try secrets.read(Self.secret)
            guard asking || permit != nil else { return connection.failed(attempt) }
            let made = try await connectDiscord(appId: appID, permit: permit, listener: Relay(model: self, attempt: attempt))
            if connection.opened(attempt) { discord = made }
        } catch {
            guard connection.takes(attempt) else { return }
            if case CallFailure.NotAllowed = error { forgetPermit() }
            connection.failed(attempt, !asking && Self.isPassing(error) ? nil : Self.explain(error))
        }
    }

    /// Closes the connection and erases the permission.
    func disconnect() {
        connection.leave()
        discord = nil
        forgetPermit()
        update(nil)
    }

    /// Does something in the call. Returns what went wrong, if anything.
    func act(_ action: CallAction) async -> String? {
        guard let discord else { return String(localized: "Discord is not connected. Set it up in Settings, Connections.") }
        guard call != nil || action != .leave else { return String(localized: "You are not in a call.") }
        do {
            try await discord.act(action: action)
            return nil
        } catch { return Self.explain(error) }
    }

    fileprivate func received(_ next: Call?, from attempt: UInt64) { if connection.takes(attempt) { update(next) } }

    fileprivate func renewed(_ permit: String, from attempt: UInt64) {
        guard connection.takes(attempt) else { return }
        try? secrets.save(permit, for: Self.secret)
        isAllowed = secrets.contains(Self.secret)
    }

    fileprivate func closed(_ attempt: UInt64) {
        guard connection.closed(attempt) else { return }
        discord = nil
        update(nil)
    }

    #if DEBUG
        /// Shows an invented call in snapshots.
        func pretend(_ call: Call?) { update(call) }
    #endif

    private func update(_ next: Call?) {
        call = next
        core.recordCall(call: next)
    }

    private func forgetPermit() {
        try? secrets.delete(Self.secret)
        isAllowed = secrets.contains(Self.secret)
    }

    /// A closed Discord is normal; anything else needs the user.
    private static func isPassing(_ error: any Error) -> Bool {
        switch error as? CallFailure {
        case .NotRunning, .Unreachable: true
        default: false
        }
    }

    private static func explain(_ error: any Error) -> String {
        guard let failure = error as? CallFailure else { return error.localizedDescription }
        return switch failure {
        case .NotRunning: String(localized: "Open Discord first.")
        case .NotAllowed: String(localized: "Discord did not allow the connection.")
        case .UnknownApp: String(localized: "Discord does not know that application ID.")
        case .Unreachable: String(localized: "Discord did not answer in time.")
        case .Failed(let detail): String(localized: "Discord answered: \(detail)")
        }
    }
}

/// Brings Discord's news to the main thread, in order.
private final class Relay: CallListener {
    private enum News: Sendable {
        case call(Call?)
        case permit(String)
        case closed
    }

    private let news: AsyncStream<News>.Continuation

    @MainActor init(model: CallModel, attempt: UInt64) {
        let (stream, news) = AsyncStream.makeStream(of: News.self)
        self.news = news
        Task { @MainActor [weak model] in
            for await item in stream {
                switch item {
                case .call(let call): model?.received(call, from: attempt)
                case .permit(let permit): model?.renewed(permit, from: attempt)
                case .closed: model?.closed(attempt)
                }
            }
        }
    }

    nonisolated func callChanged(call: Call?) { news.yield(.call(call)) }
    nonisolated func permitChanged(permit: String) { news.yield(.permit(permit)) }
    nonisolated func callLinkClosed() {
        news.yield(.closed)
        news.finish()
    }
}
