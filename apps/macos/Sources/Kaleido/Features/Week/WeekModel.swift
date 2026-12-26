import KaleidoCore
import Observation

/// What the user got done this week. Lives only on this Mac.
@Observable
final class WeekModel {
    @ObservationIgnored private let core: KaleidoCore
    /// Days, Monday first.
    private(set) var days: [DayMosaic] = []

    /// Shares the core with the other features.
    init(core: KaleidoCore) {
        self.core = core
        refresh()
    }

    /// Pieces earned this week.
    var total: Int { days.reduce(0) { $0 + $1.pieces.count } }

    /// Reads the week again. Call about once per second.
    func refresh() {
        let next = core.week()
        if next != days { days = next }
    }

    /// Remembers that something got done.
    func record(_ kind: PieceKind) {
        core.recordPiece(kind: kind)
        refresh()
    }
}
