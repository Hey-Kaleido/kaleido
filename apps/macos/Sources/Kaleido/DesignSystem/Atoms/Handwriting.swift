import SwiftUI

/// A word in cursive, drawn as one continuous stroke so it can be written with `trim`.
nonisolated struct Handwriting: Shape {
    /// Letters with a drawing. Heights are relative to a baseline at zero and small letters of 100.
    private enum Letter: Character {
        case h = "h"
        case e = "e"
        case l = "l"
        case o = "o"
        case a = "a"
    }

    private let letters: [Letter]

    /// Creates the shape, or nothing when a letter has no drawing.
    init?(_ word: String) {
        let known = word.lowercased().compactMap(Letter.init(rawValue:))
        guard !known.isEmpty, known.count == word.count else { return nil }
        letters = known
    }

    /// Fits the word inside the bounds, keeping its proportions.
    func path(in rect: CGRect) -> Path {
        var pen = Pen()
        pen.path.move(to: CGPoint(x: -46, y: 4))
        pen.curve(-28, 4, -14, 16, 0, 30)
        for letter in letters { Self.draw(letter, with: &pen) }
        // Handwriting leans forward, and screens grow downward.
        let slanted = pen.path.applying(CGAffineTransform(a: 1, b: 0, c: 0.2, d: -1, tx: 0, ty: 0))
        let box = slanted.boundingRect
        let scale = min(rect.width / box.width, rect.height / box.height)
        return slanted.applying(
            CGAffineTransform(translationX: rect.midX, y: rect.midY).scaledBy(x: scale, y: scale).translatedBy(x: -box.midX, y: -box.midY))
    }

    private static func draw(_ letter: Letter, with pen: inout Pen) {
        switch letter {
        case .l:
            loop(with: &pen)
            pen.curve(30, 130, 28, 90, 28, 54)
            pen.curve(28, 18, 40, 0, 60, 0)
            pen.curve(78, 0, 90, 16, 104, 30)
            pen.advance(104)
        case .h:
            loop(with: &pen)
            pen.curve(30, 130, 26, 60, 22, 0)
            pen.curve(28, 56, 52, 100, 80, 100)
            pen.curve(104, 100, 108, 80, 106, 54)
            pen.curve(103, 18, 112, 0, 132, 0)
            pen.curve(150, 0, 162, 16, 176, 30)
            pen.advance(176)
        case .e:
            pen.curve(18, 44, 92, 40, 92, 72)
            pen.curve(92, 90, 78, 100, 60, 100)
            pen.curve(32, 100, 16, 76, 16, 48)
            pen.curve(16, 18, 34, 0, 60, 0)
            pen.curve(82, 0, 98, 14, 114, 30)
            pen.advance(114)
        case .o:
            pen.curve(16, 46, 30, 100, 70, 100)
            pen.curve(36, 100, 16, 78, 16, 48)
            pen.curve(16, 18, 34, 0, 60, 0)
            pen.curve(90, 0, 108, 22, 108, 52)
            pen.curve(108, 82, 92, 100, 70, 100)
            pen.curve(52, 100, 54, 74, 80, 72)
            pen.curve(104, 70, 124, 74, 142, 88)
            pen.advance(142, height: 88)
        case .a:
            pen.curve(16, 46, 30, 100, 68, 100)
            pen.curve(86, 100, 100, 92, 108, 78)
            pen.curve(100, 92, 86, 100, 68, 100)
            pen.curve(36, 100, 16, 78, 16, 48)
            pen.curve(16, 18, 32, 0, 54, 0)
            pen.curve(82, 0, 102, 36, 110, 96)
            pen.curve(106, 72, 104, 58, 104, 46)
            pen.curve(104, 16, 114, 0, 134, 0)
            pen.curve(154, 0, 170, 14, 188, 34)
            pen.advance(188, height: 34)
        }
    }

    /// The tall ascender that `h` and `l` share.
    private static func loop(with pen: inout Pen) {
        pen.curve(34, 34 + pen.height * 0.9, 84, 140, 84, 200)
        pen.curve(84, 222, 76, 236, 62, 236)
        pen.curve(42, 236, 32, 206, 30, 170)
    }

    /// Draws relative to where the current letter begins.
    private struct Pen {
        var path = Path()
        var origin: CGFloat = 0
        var height: CGFloat = 30

        mutating func curve(_ x1: CGFloat, _ y1: CGFloat, _ x2: CGFloat, _ y2: CGFloat, _ x: CGFloat, _ y: CGFloat) {
            path.addCurve(
                to: CGPoint(x: origin + x, y: y), control1: CGPoint(x: origin + x1, y: y1), control2: CGPoint(x: origin + x2, y: y2))
        }

        mutating func advance(_ width: CGFloat, height: CGFloat = 30) {
            origin += width
            self.height = height
        }
    }
}
