import Foundation
import KaleidoCore
import KaleidoPorts
import Observation

/// The model that answers what the commands do not cover, and the key it needs.
@Observable
final class BrainModel {
    /// Result of the last connection check.
    enum Check: Equatable {
        /// Nothing checked yet.
        case none
        /// Waiting for the server.
        case running
        /// The server accepted the key.
        case works
        /// What went wrong.
        case failed(String)
    }

    @ObservationIgnored private let core: KaleidoCore
    @ObservationIgnored private let presence: PresenceModel
    @ObservationIgnored private let secrets: any SecretStore
    @ObservationIgnored private let local: any Reasoner
    /// Whether the current host has a key in the Keychain.
    private(set) var hasKey = false
    /// Models the key can use, once checked.
    private(set) var models: [String] = []
    /// Result of the last connection check.
    private(set) var check = Check.none

    /// Looks for a saved key without reading it.
    init(core: KaleidoCore, presence: PresenceModel, secrets: any SecretStore, local: any Reasoner) {
        self.core = core
        self.presence = presence
        self.secrets = secrets
        self.local = local
        lookForKey()
    }

    /// Where questions go. Never holds a key.
    var settings: BrainSettings {
        get { presence.settings.brain }
        set {
            let before = (host, settings.provider)
            presence.settings.brain = newValue
            guard (host, newValue.provider) != before else { return }
            models = []
            check = .none
            lookForKey()
        }
    }

    /// The only host that may receive questions and the key.
    var host: String? { brainHost(settings: settings) }

    /// Whether the server runs on this Mac.
    var isLocal: Bool { brainIsLocal(settings: settings) }

    /// Whether Apple Intelligence can answer now.
    var canAnswerLocally: Bool { local.isReady }

    /// Whether a question can be sent.
    var isReady: Bool {
        switch settings.provider {
        case .off: return false
        case .onDevice: return canAnswerLocally
        case .claudeCode: return true
        case .claude, .compatible: break
        }
        let model = settings.provider == .claude ? settings.claudeModel : settings.compatibleModel
        return host != nil && !model.isEmpty && (hasKey || isLocal)
    }

    /// Whether the connection can be tested now.
    var canCheck: Bool { hasKey || isLocal || settings.provider == .claudeCode }

    /// Sends a question to the chosen host.
    /// `copied` is the text the user copied, only when the question is about it.
    /// `byVoice` tells whether the user said it instead of typing it.
    func ask(_ question: String, about copied: String? = nil, byVoice: Bool = false) async throws -> Reply {
        try await core.ask(question: question, copied: copied, byVoice: byVoice, key: key(), model: local)
    }

    /// Forgets the conversation.
    func forget() { core.forgetConversation() }

    /// Checks a new key with its own server and keeps it unless it was refused.
    func save(key text: String) async {
        let key = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let host, !key.isEmpty else { return }
        do {
            guard try await verify(key) else { return }
            try secrets.save(key, for: host)
        } catch { check = .failed(Self.explain(error)) }
        lookForKey()
    }

    /// Erases the key from the Keychain.
    func removeKey() {
        guard let host else { return }
        do {
            try secrets.delete(host)
            check = .none
        } catch { check = .failed(Self.explain(error)) }
        lookForKey()
    }

    /// Checks the saved key, or a local server that needs none.
    func verify() async {
        do { _ = try await verify(key()) } catch { check = .failed(Self.explain(error)) }
    }

    /// One sentence for the user.
    static func explain(_ error: any Error) -> String {
        guard let failure = error as? BrainFailure else { return error.localizedDescription }
        return switch failure {
        case .NotReady: String(localized: "Finish the setup in Settings, Assistant.")
        case .BadKey: String(localized: "The provider did not accept the key.")
        case .NoAgent: String(localized: "Claude Code is not installed on this Mac.")
        case .SignedOut: String(localized: "Claude Code has no session. Run “claude auth login” in your terminal.")
        case .LimitReached: String(localized: "Your account has no credit left or reached its limit.")
        case .NotFound: String(localized: "The provider does not know that model or address.")
        case .Unreachable: String(localized: "Could not reach the provider. Check your connection.")
        case .Declined: String(localized: "The model did not answer that.")
        case .TooLong: String(localized: "That is too long for this model. Try with less text.")
        case .Failed(let detail): String(localized: "The provider answered: \(detail)")
        }
    }

    /// Returns false when the key was refused.
    private func verify(_ key: String) async throws -> Bool {
        check = .running
        do {
            models = try await brainModels(settings: settings, key: key).sorted()
            check = .works
        } catch BrainFailure.BadKey {
            check = .failed(Self.explain(BrainFailure.BadKey))
            return false
        }
        return true
    }

    private func key() throws -> String {
        guard let host, hasKey else { return "" }
        return try secrets.read(host) ?? ""
    }

    private func lookForKey() { hasKey = host.map(secrets.contains) ?? false }
}
