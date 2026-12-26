import AppKit
import KaleidoCore
import KaleidoInfrastructure
import Observation

/// Coding agents, their requests and their connection to Kaleido.
@Observable
final class AgentsModel {
    @ObservationIgnored private var bridge: AgentBridge?
    @ObservationIgnored private let home = FileManager.default.homeDirectoryForCurrentUser.path
    /// Known sessions, most urgent first.
    private(set) var sessions: [AgentSession] = []
    /// Requests waiting for an answer, oldest first.
    private(set) var asks: [AgentAsk] = []
    /// Agents found on this Mac.
    private(set) var available: [AgentKind] = []
    /// Agents that report to Kaleido.
    private(set) var connected: Set<AgentKind> = []
    /// Why the last action failed.
    private(set) var problem: String?
    /// Called when a new request arrives.
    @ObservationIgnored var onAsk: () -> Void = {}
    /// Called when the last request is gone.
    @ObservationIgnored var onClear: () -> Void = {}
    /// Called when a session changes status, except when the user caused it here.
    @ObservationIgnored var onStatus: (AgentSession) -> Void = { _ in }
    /// Options chosen so far, by request and question. Kept while the island is closed.
    var choices: [UInt64: [Int: Set<String>]] = [:]
    /// True when no agent can reach Kaleido.
    private(set) var isDeaf = false
    /// True while Codex skips the hooks because the user has not reviewed them.
    private(set) var codexNeedsTrust = false
    @ObservationIgnored private var handedOver: Set<String> = []

    /// True while at least one agent runs a turn.
    var isWorking: Bool { sessions.contains { $0.status == .working } }

    /// Opens the socket agents report to. Call again to retry.
    func start() {
        refreshConnections()
        updateHook()
        do {
            bridge = try AgentBridge(socket: AgentFiles.socket, observer: AgentLink { [weak self] in self?.refresh() })
            isDeaf = false
        } catch {
            isDeaf = true
        }
    }

    /// Opens Codex in the terminal with `/hooks` ready to paste.
    func reviewCodexHooks() {
        do {
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString("/hooks", forType: .string)
            NSWorkspace.shared.open(try AgentFiles.launcher(for: .codex))
            problem = nil
        } catch {
            problem = error.localizedDescription
        }
    }

    /// Opens an agent in the terminal, with the question already asked.
    func open(_ kind: AgentKind, asking question: String) {
        do {
            NSWorkspace.shared.open(try AgentFiles.launcher(for: kind, asking: question))
            problem = nil
        } catch {
            problem = error.localizedDescription
        }
    }

    /// Reads sessions and requests again.
    func refresh() {
        if codexNeedsTrust { checkTrust() }
        guard let bridge else { return }
        let next = bridge.sessions(), requests = bridge.asks()
        if next != sessions {
            let before = Dictionary(uniqueKeysWithValues: sessions.map { ($0.id, $0.status) })
            sessions = next
            for session in next where before[session.id] != nil && before[session.id] != session.status {
                let expected = handedOver.remove(session.id) != nil && session.status == .inTerminal
                if !expected { onStatus(session) }
            }
        }
        guard requests != asks else { return }
        let known = Set(asks.map(\.id)), hadAny = !asks.isEmpty
        asks = requests
        if requests.contains(where: { !known.contains($0.id) }) { onAsk() }
        if hadAny, requests.isEmpty { onClear() }
    }

    /// Answers a request.
    func decide(_ ask: AgentAsk, _ decision: AgentDecision) {
        if decision == .askInTerminal { handedOver.insert(ask.sessionId) }
        bridge?.decide(id: ask.id, decision: decision)
        choices[ask.id] = nil
        refresh()
    }

    /// Lets every waiting agent ask in its own terminal.
    func returnToTerminal() {
        for ask in asks { bridge?.decide(id: ask.id, decision: .askInTerminal) }
    }

    /// Adds or removes Kaleido's hooks in the agent's own configuration.
    func setConnected(_ kind: AgentKind, _ enabled: Bool) {
        let integration = AgentIntegration(kind: kind, home: home)
        do {
            if enabled { try integration.install(hook: AgentFiles.installHook()) } else { try integration.uninstall() }
            problem = nil
        } catch {
            problem = String(localized: "Nothing was changed. \(error.localizedDescription)")
        }
        refreshConnections()
    }

    /// Connected agents run a copy of the hook, which must match this version of the app.
    private func updateHook() {
        guard !connected.isEmpty, !AgentFiles.isIsolated else { return }
        do {
            let hook = try AgentFiles.installHook()
            if connected.contains(.openCode) { try AgentIntegration(kind: .openCode, home: home).install(hook: hook) }
        } catch { problem = error.localizedDescription }
    }

    private func refreshConnections() {
        available = AgentKind.known.filter { AgentIntegration(kind: $0, home: home).isAvailable() }
        connected = Set(AgentKind.known.filter { AgentIntegration(kind: $0, home: home).isInstalled() })
        checkTrust()
    }

    private func checkTrust() {
        let needsTrust = connected.contains(.codex) && !AgentIntegration(kind: .codex, home: home).isTrusted()
        if needsTrust != codexNeedsTrust { codexNeedsTrust = needsTrust }
    }
}

extension AgentSession {
    /// What to call it: its own name, else its folder, else its agent.
    var name: String { [title, project].first { !$0.isEmpty } ?? kind.name }
}

extension AgentAsk {
    /// Where the request comes from: the session's name and its folder.
    var origin: String { [title, project].filter { !$0.isEmpty }.joined(separator: " · ") }
}

extension AgentKind {
    /// Every agent Kaleido can connect, in display order.
    static let known: [AgentKind] = [.claudeCode, .codex, .cursor, .antigravity, .openCode]

    /// Product name.
    var name: String {
        switch self {
        case .claudeCode: "Claude Code"
        case .codex: "Codex"
        case .cursor: "Cursor"
        case .antigravity: "Antigravity"
        case .openCode: "OpenCode"
        }
    }

    /// SF Symbol that stands for the agent.
    var symbol: String {
        switch self {
        case .claudeCode: "asterisk"
        case .codex: "chevron.left.forwardslash.chevron.right"
        case .cursor: "cursorarrow"
        case .antigravity: "atom"
        case .openCode: "curlybraces"
        }
    }
}
