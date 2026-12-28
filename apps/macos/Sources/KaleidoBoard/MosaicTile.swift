import SwiftUI

/// One day of the weekly mosaic: four mirrored leaves that light up one by one.
public struct MosaicTile: View {
    private let leaves: [Color?]
    private let isAhead: Bool

    /// Takes four colors, clockwise from the top left corner; nil is a leaf that is off.
    public init(leaves: [Color?], isAhead: Bool) { (self.leaves, self.isAhead) = (leaves, isAhead) }

    /// Two rows of two leaves.
    public var body: some View {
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
    }

    private func leaf(_ index: Int, mirrored: Bool) -> some View {
        let color = leaves.indices.contains(index) ? leaves[index] : nil
        return Leaf(mirrored: mirrored).fill(color ?? .white.opacity(isAhead ? 0.06 : 0.13)).scaleEffect(color == nil ? 0.86 : 1)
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
