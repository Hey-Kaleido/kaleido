import KaleidoCore
import Observation
import SwiftUI

/// News that waits until the user dismisses it.
@Observable
final class NoticesModel {
    @ObservationIgnored private let core: KaleidoCore
    /// Not dismissed yet, newest first.
    private(set) var all: [Notice] = []
    /// The latest one, for the few seconds the closed island spells it out.
    private(set) var flash: Notice?
    @ObservationIgnored private var expiry: Task<Void, Never>?

    /// Shares the core with the other features.
    init(core: KaleidoCore) { self.core = core }

    /// True while something arrived since the island was last open.
    var hasUnseen: Bool { all.contains { !$0.isSeen } }

    /// Keeps a notice and announces it.
    func post(_ kind: NoticeKind, source: String, subject: String = "", detail: String = "") {
        core.postNotice(kind: kind, source: source, subject: subject, detail: detail)
        refresh()
        flash = all.first
        expiry?.cancel()
        expiry = Task {
            try? await Task.sleep(for: .seconds(6))
            if !Task.isCancelled { flash = nil }
        }
    }

    /// Call when the island closes: everything on it has been seen, but stays.
    func markSeen() {
        core.markNoticesSeen()
        flash = nil
        refresh()
    }

    /// Removes one notice.
    func dismiss(_ notice: Notice) {
        core.dismissNotice(id: notice.id)
        refresh()
    }

    /// Removes a "waits in the terminal" notice once its agent moves on.
    func resolve(source: String) {
        core.resolveNotice(source: source)
        refresh()
    }

    /// Removes everything.
    func clear() {
        core.clearNotices()
        refresh()
    }

    private func refresh() {
        let next = core.notices()
        if next != all { all = next }
        if let shown = flash, !next.contains(where: { $0.id == shown.id }) { flash = nil }
    }
}

extension Notice {
    /// Sentence for the user.
    var text: String {
        switch kind {
        case .timerFinished: String(localized: "Time is up")
        case .agentFinished: String(localized: "\(subject) finished")
        case .agentFailed: String(localized: "\(subject) stopped")
        case .agentWaitsInTerminal: String(localized: "\(subject) waits for you in the terminal")
        }
    }

    /// What the closed island says. Its symbol already tells what happened.
    var brief: String { kind == .timerFinished ? text : subject }

    /// SF Symbol that stands for the news.
    var symbol: String {
        switch kind {
        case .timerFinished: "timer"
        case .agentFinished: "checkmark.circle.fill"
        case .agentFailed: "xmark.octagon.fill"
        case .agentWaitsInTerminal: "terminal.fill"
        }
    }

    /// Color of the symbol.
    var color: Color {
        switch kind {
        case .timerFinished, .agentWaitsInTerminal: Palette.ember
        case .agentFinished: Palette.mint
        case .agentFailed: .red
        }
    }

    /// Page with more about it.
    var tab: IslandTab { kind == .timerFinished ? .timer : .agents }
}
