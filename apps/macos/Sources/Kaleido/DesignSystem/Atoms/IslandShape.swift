import SwiftUI

/// Hangs from the screen's top edge: concave shoulders above, round corners below.
nonisolated struct IslandShape: Shape {
    /// Size of the concave top corners.
    var shoulder: CGFloat
    /// Size of the round bottom corners.
    var radius: CGFloat
    /// How far the bottom edge swells, like a drop about to fall. Negative values dent it.
    var swell: CGFloat = 0
    /// Where it swells, measured from the center.
    var lean: CGFloat = 0
    private static let reach: CGFloat = 84

    /// Lets the corners and the drop animate together.
    var animatableData: AnimatablePair<AnimatablePair<CGFloat, CGFloat>, AnimatablePair<CGFloat, CGFloat>> {
        get { .init(.init(shoulder, radius), .init(swell, lean)) }
        set {
            (shoulder, radius) = (newValue.first.first, newValue.first.second)
            (swell, lean) = (newValue.second.first, newValue.second.second)
        }
    }

    /// Outline for the given bounds.
    func path(in rect: CGRect) -> Path {
        let s = shoulder, r = min(radius, rect.height - s, (rect.width - 2 * s) / 2)
        var path = Path()
        path.move(to: CGPoint(x: rect.minX, y: rect.minY))
        path.addQuadCurve(to: CGPoint(x: rect.minX + s, y: rect.minY + s), control: CGPoint(x: rect.minX + s, y: rect.minY))
        path.addLine(to: CGPoint(x: rect.minX + s, y: rect.maxY - r))
        path.addArc(tangent1End: CGPoint(x: rect.minX + s, y: rect.maxY), tangent2End: CGPoint(x: rect.minX + s + r, y: rect.maxY), radius: r)
        if swell != 0 { addDrop(to: &path, from: rect.minX + s + r, to: rect.maxX - s - r, at: rect.maxY, center: rect.midX + lean) }
        path.addLine(to: CGPoint(x: rect.maxX - s - r, y: rect.maxY))
        path.addArc(tangent1End: CGPoint(x: rect.maxX - s, y: rect.maxY), tangent2End: CGPoint(x: rect.maxX - s, y: rect.maxY - r), radius: r)
        path.addLine(to: CGPoint(x: rect.maxX - s, y: rect.minY + s))
        path.addQuadCurve(to: CGPoint(x: rect.maxX, y: rect.minY), control: CGPoint(x: rect.maxX - s, y: rect.minY))
        path.closeSubpath()
        return path
    }

    private func addDrop(to path: inout Path, from left: CGFloat, to right: CGFloat, at y: CGFloat, center: CGFloat) {
        let half = min(Self.reach, max(0, right - left) / 2)
        let x = min(max(center, left + half), right - half), bend = half * 0.5
        path.addLine(to: CGPoint(x: x - half, y: y))
        path.addCurve(
            to: CGPoint(x: x, y: y + swell), control1: CGPoint(x: x - bend, y: y), control2: CGPoint(x: x - bend, y: y + swell))
        path.addCurve(to: CGPoint(x: x + half, y: y), control1: CGPoint(x: x + bend, y: y + swell), control2: CGPoint(x: x + bend, y: y))
    }
}
