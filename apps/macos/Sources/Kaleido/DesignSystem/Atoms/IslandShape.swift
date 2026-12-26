import SwiftUI

/// Hangs from the screen's top edge: concave shoulders above, round corners below.
nonisolated struct IslandShape: Shape {
    /// Size of the concave top corners.
    var shoulder: CGFloat
    /// Size of the round bottom corners.
    var radius: CGFloat

    /// Lets both corner sizes animate together.
    var animatableData: AnimatablePair<CGFloat, CGFloat> {
        get { .init(shoulder, radius) }
        set { (shoulder, radius) = (newValue.first, newValue.second) }
    }

    /// Outline for the given bounds.
    func path(in rect: CGRect) -> Path {
        let s = shoulder, r = min(radius, rect.height - s, (rect.width - 2 * s) / 2)
        var path = Path()
        path.move(to: CGPoint(x: rect.minX, y: rect.minY))
        path.addQuadCurve(to: CGPoint(x: rect.minX + s, y: rect.minY + s), control: CGPoint(x: rect.minX + s, y: rect.minY))
        path.addLine(to: CGPoint(x: rect.minX + s, y: rect.maxY - r))
        path.addArc(tangent1End: CGPoint(x: rect.minX + s, y: rect.maxY), tangent2End: CGPoint(x: rect.minX + s + r, y: rect.maxY), radius: r)
        path.addLine(to: CGPoint(x: rect.maxX - s - r, y: rect.maxY))
        path.addArc(tangent1End: CGPoint(x: rect.maxX - s, y: rect.maxY), tangent2End: CGPoint(x: rect.maxX - s, y: rect.maxY - r), radius: r)
        path.addLine(to: CGPoint(x: rect.maxX - s, y: rect.minY + s))
        path.addQuadCurve(to: CGPoint(x: rect.maxX, y: rect.minY), control: CGPoint(x: rect.maxX - s, y: rect.minY))
        path.closeSubpath()
        return path
    }
}
