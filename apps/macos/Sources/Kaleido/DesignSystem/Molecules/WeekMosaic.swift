import KaleidoBoard
import KaleidoCore
import SwiftUI

/// Seven days made of the pieces the user earned.
struct WeekMosaic: View {
    /// Days, Monday first.
    let days: [DayMosaic]
    /// Side of one tile.
    var tile: CGFloat = 40

    var body: some View {
        HStack(spacing: 0) {
            ForEach(days, id: \.startsAt) { day in
                VStack(spacing: 6) {
                    MosaicTile(leaves: day.leaves, isAhead: day.isAhead).frame(width: tile, height: tile)
                        .animation(.spring(response: 0.5, dampingFraction: 0.6), value: day.pieces)
                    Text(day.startsAt.date, format: .dateTime.weekday(.narrow))
                        .font(.system(size: tile * 0.28, weight: day.isToday ? .bold : .medium))
                        .foregroundStyle(day.isToday ? AnyShapeStyle(.primary) : AnyShapeStyle(.secondary))
                }
                .frame(maxWidth: .infinity)
                .accessibilityElement()
                .accessibilityLabel(Text(day.startsAt.date, format: .dateTime.weekday(.wide)))
                .accessibilityValue(Text("\(day.pieces.count) pieces"))
            }
        }
    }
}

extension DayMosaic {
    /// Color of each leaf. Later pieces repaint them, so a busy day keeps changing.
    var leaves: [Color?] { (0..<4).map { index in pieces.indices.last { $0 % 4 == index }.map { pieces[$0].brand.color } } }
}

extension PieceKind {
    /// Color of the piece, the same as its page.
    var brand: BrandColor {
        switch self {
        case .focus: .sun
        case .todo: .ember
        case .agent: .mint
        case .meeting: .sky
        }
    }
}
