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
                    DayTile(pieces: day.pieces, isAhead: day.isAhead).frame(width: tile, height: tile)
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

/// Four mirrored leaves that light up one by one.
private struct DayTile: View {
    let pieces: [PieceKind]
    let isAhead: Bool

    var body: some View {
        Grid(horizontalSpacing: 2, verticalSpacing: 2) {
            GridRow {
                leaf(0, mirrored: true)
                leaf(1, mirrored: false)
            }
            GridRow {
                leaf(3, mirrored: false)
                leaf(2, mirrored: true)
            }
        }
        .animation(.spring(response: 0.5, dampingFraction: 0.6), value: pieces)
    }

    private func leaf(_ index: Int, mirrored: Bool) -> some View {
        // Later pieces repaint the leaves, so a busy day keeps changing.
        let last = pieces.indices.last { $0 % 4 == index }
        return Leaf(mirrored: mirrored)
            .fill(last.map { pieces[$0].color } ?? .white.opacity(isAhead ? 0.06 : 0.13))
            .scaleEffect(last == nil ? 0.86 : 1)
    }
}

/// A square with two opposite corners rounded all the way.
nonisolated private struct Leaf: Shape {
    let mirrored: Bool

    func path(in rect: CGRect) -> Path {
        let round = rect.width * 0.86, sharp = rect.width * 0.06
        let corners =
            mirrored
            ? RectangleCornerRadii(topLeading: sharp, bottomLeading: round, bottomTrailing: sharp, topTrailing: round)
            : RectangleCornerRadii(topLeading: round, bottomLeading: sharp, bottomTrailing: round, topTrailing: sharp)
        return UnevenRoundedRectangle(cornerRadii: corners, style: .circular).path(in: rect)
    }
}

extension PieceKind {
    /// Color of the piece, the same as its page.
    var color: Color {
        switch self {
        case .focus: Palette.sun
        case .todo: Palette.ember
        case .agent: Palette.mint
        case .meeting: Palette.sky
        }
    }
}
