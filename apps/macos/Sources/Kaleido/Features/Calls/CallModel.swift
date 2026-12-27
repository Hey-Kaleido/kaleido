import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// The user's Discord call and the connection that follows it.
@Observable
final class CallModel {
    /// State of the connection.
    enum Link: Equatable {
        /// Not connected.
        case off
        /// Waiting for Discord, or for the user to allow it there.
        case connecting
        /// Following calls.
        case on
        /// What went wrong.
        case failed(String)
    }

    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let secrets: any SecretStore
    @ObservationIgnored private var discord: DiscordCall?
    @ObservationIgnored private var nextTry = Date.distantPast
    @ObservationIgnored private var generation = 0
    /// The call the user is in.
    private(set) var call: Call?
    /// State of the connection.
    private(set) var link = Link.off
    /// Whether the user allowed the connection before.
    private(set) var isAllowed = false
    private static let secret = "discord.com"
    private static let pause: TimeInterval = 20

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
        guard isAllowed, !appID.isEmpty, link == .off, .now >= nextTry else { return }
        Task { await connect(asking: false) }
    }

    /// Connects. Only when `asking` may Discord show its question.
    func connect(asking: Bool) async {
        guard link != .connecting, discord == nil else { return }
        nextTry = .now + Self.pause
        generation += 1
        let current = generation
        link = .connecting
        do {
            let permit = asking ? nil : try secrets.read(Self.secret)
            guard asking || permit != nil else {
                link = .off
                return
            }
            let made = try await connectDiscord(appId: appID, permit: permit, listener: Relay(model: self, generation: current))
            guard current == generation else { return }
            discord = made
            link = .on
        } catch {
            guard current == generation else { return }
            // A closed Discord is normal; anything else needs the user.
            if case CallFailure.NotRunning = error, !asking {
                link = .off
                return
            }
            if case CallFailure.Unreachable = error, !asking {
                link = .off
                return
            }
            if case CallFailure.NotAllowed = error { forgetPermit() }
            link = .failed(Self.explain(error))
        }
    }

    /// Closes the connection and erases the permission.
    func disconnect() {
        generation += 1
        discord = nil
        link = .off
        forgetPermit()
        update(nil)
    }

    /// Does something in the call. Returns what went wrong, if anything.
    func act(_ action: CallAction) async -> String? {
        guard let discord else { return String(localized: "Discord is not connected. Set it up in Settings, Calls.") }
        guard call != nil || action != .leave else { return String(localized: "You are not in a call.") }
        do {
            try await discord.act(action: action)
            return nil
        } catch { return Self.explain(error) }
    }

    fileprivate func received(_ next: Call?, from generation: Int) { if generation == self.generation { update(next) } }

    fileprivate func renewed(_ permit: String, from generation: Int) {
        guard generation == self.generation else { return }
        try? secrets.save(permit, for: Self.secret)
        isAllowed = secrets.contains(Self.secret)
    }

    fileprivate func closed(_ generation: Int) {
        guard generation == self.generation else { return }
        // It may close before `connect` learns that it opened.
        self.generation += 1
        discord = nil
        link = .off
        nextTry = .now + Self.pause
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

    @MainActor init(model: CallModel, generation: Int) {
        let (stream, news) = AsyncStream.makeStream(of: News.self)
        self.news = news
        Task { @MainActor [weak model] in
            for await item in stream {
                switch item {
                case .call(let call): model?.received(call, from: generation)
                case .permit(let permit): model?.renewed(permit, from: generation)
                case .closed: model?.closed(generation)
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
