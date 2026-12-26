import Foundation
import KaleidoCore

/// Forwards bridge notifications to the main actor.
public final class AgentLink: AgentObserver {
    private let changed: @MainActor @Sendable () -> Void

    /// Calls `changed` after every update.
    public init(changed: @escaping @MainActor @Sendable () -> Void) { self.changed = changed }

    /// Called by the bridge from its own threads.
    public func agentsChanged() { Task { @MainActor in changed() } }
}

/// Where the hook executable and its socket live.
public enum AgentFiles {
    private static let folder = URL.applicationSupportDirectory.appending(path: "Kaleido")

    /// Socket of a debug build that must not touch the user's own agents.
    private static var isolated: String? {
        #if DEBUG
            ProcessInfo.processInfo.environment["KALEIDO_SOCKET"]
        #else
            nil
        #endif
    }

    /// True when the app runs apart from the agents the user connected.
    public static var isIsolated: Bool { isolated != nil }

    /// Socket shared with hook processes.
    public static var socket: String {
        if let isolated { return isolated }
        return folder.appending(path: "agents.sock").path
    }

    /// Writes a script that opens an agent when the terminal runs it, and then erases itself.
    public static func launcher(for kind: AgentKind, asking question: String? = nil) throws -> URL {
        let script = folder.appending(path: "bin/Open Agent.command")
        try FileManager.default.createDirectory(at: script.deletingLastPathComponent(), withIntermediateDirectories: true)
        try? FileManager.default.removeItem(at: script)
        let text = Data(launchScript(for: kind, asking: question).utf8)
        guard FileManager.default.createFile(atPath: script.path, contents: text, attributes: [.posixPermissions: 0o700]) else {
            throw CocoaError(.fileWriteUnknown)
        }
        return script
    }

    /// The question is quoted, so the shell never reads it as code.
    static func launchScript(for kind: AgentKind, asking question: String?) -> String {
        let agent =
            switch kind {
            case .claudeCode: "claude"
            case .codex: "codex"
            case .cursor: "cursor-agent"
            case .antigravity: "agy"
            case .openCode: "opencode"
            }
        let flag =
            switch kind {
            case .claudeCode, .codex, .cursor: "--"
            case .antigravity: "-i"
            case .openCode: "--prompt"
            }
        let quoted = question.map { " \(flag) '" + $0.replacing("'", with: "'\\''") + "'" } ?? ""
        return "#!/bin/zsh -il\nrm -f -- \"$0\"\nexec \(agent)\(quoted)\n"
    }

    /// Copies the bundled hook to a path that survives moving or updating the app.
    public static func installHook() throws -> String {
        let source = Bundle.main.bundleURL.appending(path: "Contents/Helpers/kaleido-hook")
        let bin = folder.appending(path: "bin")
        let staged = bin.appending(path: "kaleido-hook.new"), target = bin.appending(path: "kaleido-hook")
        try FileManager.default.createDirectory(at: bin, withIntermediateDirectories: true)
        try? FileManager.default.removeItem(at: staged)
        try FileManager.default.copyItem(at: source, to: staged)
        guard rename(staged.path, target.path) == 0 else { throw CocoaError(.fileWriteUnknown) }
        return target.path
    }
}
