import SwiftUI

/// Hugs its content up to a width; anything longer is cut by the content itself, as text does with an ellipsis.
nonisolated struct Capped: Layout {
    /// The most it takes.
    let width: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let limit = min(width, proposal.width ?? width)
        let sizes = subviews.map { view in
            let ideal = view.sizeThatFits(.init(width: nil, height: proposal.height))
            return ideal.width <= limit ? ideal : view.sizeThatFits(.init(width: limit, height: proposal.height))
        }
        return CGSize(width: min(limit, sizes.map(\.width).max() ?? 0), height: sizes.map(\.height).max() ?? 0)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for view in subviews { view.place(at: CGPoint(x: bounds.maxX, y: bounds.midY), anchor: .trailing, proposal: .init(bounds.size)) }
    }
}
