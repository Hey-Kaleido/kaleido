import KaleidoCore
import SwiftUI

/// A word in cursive, drawn as one stroke, then its dots and accents, so it can be written with `trim`.
nonisolated struct Handwriting: Shape {
    private let writing: Path

    /// Creates the shape, or nothing when a letter has no drawing.
    init?(_ word: String) {
        guard let strokes = handwriting(word: word) else { return nil }
        writing = Path(strokes)
    }

    /// Fits the word inside the bounds, keeping its proportions.
    func path(in rect: CGRect) -> Path {
        let box = writing.boundingRect
        let scale = min(rect.width / box.width, rect.height / box.height)
        return writing.applying(
            CGAffineTransform(translationX: rect.midX, y: rect.midY).scaledBy(x: scale, y: scale).translatedBy(x: -box.midX, y: -box.midY))
    }
}

nonisolated extension Path {
    /// Follows the strokes that the core draws.
    init(_ strokes: [Stroke]) {
        self.init()
        for stroke in strokes {
            switch stroke {
            case .move(let x, let y): move(to: CGPoint(x: x, y: y))
            case .line(let x, let y): addLine(to: CGPoint(x: x, y: y))
            case .curve(let x1, let y1, let x2, let y2, let x, let y):
                addCurve(to: CGPoint(x: x, y: y), control1: CGPoint(x: x1, y: y1), control2: CGPoint(x: x2, y: y2))
            }
        }
    }
}
