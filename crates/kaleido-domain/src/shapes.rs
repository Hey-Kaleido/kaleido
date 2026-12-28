//! Drawings that every app shows the same, as strokes that any system can paint.

use unicode_normalization::UnicodeNormalization;

type Point = (f64, f64);

const JOIN: f64 = 30.0;
const SLANT: f64 = 0.2;
const GRID: f64 = 96.0;
const DROP_REACH: f64 = 84.0;

/// One movement of a pen. Vertical positions grow downward, as on a screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stroke {
    /// Lift the pen and put it down here.
    Move {
        /// Horizontal position.
        x: f64,
        /// Vertical position.
        y: f64,
    },
    /// Draw a straight line to here.
    Line {
        /// Horizontal position.
        x: f64,
        /// Vertical position.
        y: f64,
    },
    /// Draw a cubic Bézier curve to `x`, `y`.
    Curve {
        /// First control point, horizontal.
        x1: f64,
        /// First control point, vertical.
        y1: f64,
        /// Second control point, horizontal.
        x2: f64,
        /// Second control point, vertical.
        y2: f64,
        /// End, horizontal.
        x: f64,
        /// End, vertical.
        y: f64,
    },
}

/// One leaf of the mark of Kaleido. Its stem is a capsule at 10, 8 of 24 by 80.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkPiece {
    /// The arm of the letter.
    Upper,
    /// The leg of the letter, the mirror of the arm.
    Lower,
}

/// Closed outline of a leaf, on a grid of 96 by 96.
pub fn mark_piece(piece: MarkPiece) -> Vec<Stroke> {
    let at = |x: f64, y: f64| (x, if piece == MarkPiece::Lower { GRID - y } else { y });
    vec![move_to(at(86.0, 8.0)), curve_to(at(86.0, 29.0), at(69.0, 46.0), at(48.0, 46.0)), line_to(at(40.0, 46.0)), curve_to(at(40.0, 25.0), at(57.0, 8.0), at(78.0, 8.0))]
}

/// Size of the island and of its corners.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct IslandSize {
    /// From shoulder to shoulder.
    pub width: f64,
    /// From the edge of the screen to the bottom.
    pub height: f64,
    /// Size of the concave top corners.
    pub shoulder: f64,
    /// Size of the round bottom corners.
    pub radius: f64,
    /// How far the bottom edge swells, like a drop about to fall. Negative values dent it.
    pub swell: f64,
    /// Where it swells, measured from the center.
    pub lean: f64,
}

/// Closed outline of the island: it hangs from the top edge of the screen, with concave shoulders and round corners below.
pub fn island_outline(size: IslandSize) -> Vec<Stroke> {
    let IslandSize { width, height, shoulder: s, swell, .. } = size;
    let r = size.radius.min(height - s).min(width / 2.0 - s).max(0.0);
    let (left, right) = (s, width - s);
    // Handles that turn a cubic curve into a quarter of a circle, and into a quadratic curve.
    let (round, soft) = (r * (1.0 - 0.552_284_75), s * 2.0 / 3.0);
    let mut strokes = vec![
        move_to((0.0, 0.0)),
        curve_to((soft, 0.0), (left, s - soft), (left, s)),
        line_to((left, height - r)),
        curve_to((left, height - round), (left + round, height), (left + r, height)),
    ];
    if swell != 0.0 {
        let half = DROP_REACH.min((width / 2.0 - s - r).max(0.0));
        let x = (width / 2.0 + size.lean).max(left + r + half).min(right - r - half);
        let bend = half / 2.0;
        strokes.extend([
            line_to((x - half, height)),
            curve_to((x - bend, height), (x - bend, height + swell), (x, height + swell)),
            curve_to((x + bend, height + swell), (x + bend, height), (x + half, height)),
        ]);
    }
    strokes.extend([
        line_to((right - r, height)),
        curve_to((right - round, height), (right, height - round), (right, height - r)),
        line_to((right, s)),
        curve_to((right, s - soft), (width - soft, 0.0), (width, 0.0)),
    ]);
    strokes
}

/// A word in cursive: one stroke, then its dots and accents, as a hand does. Fit it to its place keeping its proportions.
/// None when a letter has no drawing.
pub fn handwriting(word: &str) -> Option<Vec<Stroke>> {
    let mut pen = Pen { strokes: vec![], marks: vec![], origin: 0.0, height: JOIN };
    pen.strokes.push(move_to(lean((-46.0, 4.0))));
    pen.curve((-28.0, 4.0), (-14.0, 16.0), (0.0, 30.0));
    let word: String = word.to_lowercase().nfc().collect();
    if word.is_empty() {
        return None;
    }
    for letter in word.chars() {
        draw(letter, &mut pen)?;
    }
    pen.strokes.append(&mut pen.marks);
    Some(pen.strokes)
}

fn move_to((x, y): Point) -> Stroke {
    Stroke::Move { x, y }
}

fn line_to((x, y): Point) -> Stroke {
    Stroke::Line { x, y }
}

fn curve_to((x1, y1): Point, (x2, y2): Point, (x, y): Point) -> Stroke {
    Stroke::Curve { x1, y1, x2, y2, x, y }
}

/// Handwriting leans forward, and screens grow downward.
fn lean((x, y): Point) -> Point {
    (x + y * SLANT, -y)
}

/// Draws relative to where the current letter begins. Heights go up from a baseline at zero; small letters have 100.
struct Pen {
    strokes: Vec<Stroke>,
    marks: Vec<Stroke>,
    origin: f64,
    height: f64,
}

impl Pen {
    fn place(&self, (x, y): Point) -> Point {
        lean((self.origin + x, y))
    }

    fn curve(&mut self, first: Point, second: Point, end: Point) {
        self.strokes.push(curve_to(self.place(first), self.place(second), self.place(end)));
    }

    /// Keeps a dot or an accent for when the word is finished.
    fn mark(&mut self, start: Point, end: Point) {
        self.marks.extend([move_to(self.place(start)), line_to(self.place(end))]);
    }

    fn advance(&mut self, width: f64, height: f64) {
        self.origin += width;
        self.height = height;
    }

    /// The tall loop that `b`, `h` and `l` share.
    fn ascender(&mut self) {
        self.curve((34.0, 34.0 + self.height * 0.9), (84.0, 140.0), (84.0, 200.0));
        self.curve((84.0, 222.0), (76.0, 236.0), (62.0, 236.0));
        self.curve((42.0, 236.0), (32.0, 206.0), (30.0, 170.0));
    }
}

fn draw(letter: char, pen: &mut Pen) -> Option<()> {
    match letter {
        'l' => {
            pen.ascender();
            pen.curve((30.0, 130.0), (28.0, 90.0), (28.0, 54.0));
            pen.curve((28.0, 18.0), (40.0, 0.0), (60.0, 0.0));
            pen.curve((78.0, 0.0), (90.0, 16.0), (104.0, 30.0));
            pen.advance(104.0, 30.0);
        }
        'h' => {
            pen.ascender();
            pen.curve((30.0, 130.0), (26.0, 60.0), (22.0, 0.0));
            pen.curve((28.0, 56.0), (52.0, 100.0), (80.0, 100.0));
            pen.curve((104.0, 100.0), (108.0, 80.0), (106.0, 54.0));
            pen.curve((103.0, 18.0), (112.0, 0.0), (132.0, 0.0));
            pen.curve((150.0, 0.0), (162.0, 16.0), (176.0, 30.0));
            pen.advance(176.0, 30.0);
        }
        'e' => {
            pen.curve((18.0, 44.0), (92.0, 40.0), (92.0, 72.0));
            pen.curve((92.0, 90.0), (78.0, 100.0), (60.0, 100.0));
            pen.curve((32.0, 100.0), (16.0, 76.0), (16.0, 48.0));
            pen.curve((16.0, 18.0), (34.0, 0.0), (60.0, 0.0));
            pen.curve((82.0, 0.0), (98.0, 14.0), (114.0, 30.0));
            pen.advance(114.0, 30.0);
        }
        'o' => {
            pen.curve((16.0, 46.0), (30.0, 100.0), (70.0, 100.0));
            pen.curve((36.0, 100.0), (16.0, 78.0), (16.0, 48.0));
            pen.curve((16.0, 18.0), (34.0, 0.0), (60.0, 0.0));
            pen.curve((90.0, 0.0), (108.0, 22.0), (108.0, 52.0));
            pen.curve((108.0, 82.0), (92.0, 100.0), (70.0, 100.0));
            pen.curve((52.0, 100.0), (54.0, 74.0), (80.0, 72.0));
            pen.curve((104.0, 70.0), (124.0, 74.0), (142.0, 88.0));
            pen.advance(142.0, 88.0);
        }
        'a' | 'á' => {
            if letter == 'á' {
                pen.mark((84.0, 138.0), (112.0, 176.0));
            }
            pen.curve((16.0, 46.0), (30.0, 100.0), (68.0, 100.0));
            pen.curve((86.0, 100.0), (100.0, 92.0), (108.0, 78.0));
            pen.curve((100.0, 92.0), (86.0, 100.0), (68.0, 100.0));
            pen.curve((36.0, 100.0), (16.0, 78.0), (16.0, 48.0));
            pen.curve((16.0, 18.0), (32.0, 0.0), (54.0, 0.0));
            pen.curve((82.0, 0.0), (102.0, 36.0), (110.0, 96.0));
            pen.curve((106.0, 72.0), (104.0, 58.0), (104.0, 46.0));
            pen.curve((104.0, 16.0), (114.0, 0.0), (134.0, 0.0));
            pen.curve((154.0, 0.0), (170.0, 14.0), (188.0, 34.0));
            pen.advance(188.0, 34.0);
        }
        'b' => {
            pen.ascender();
            pen.curve((29.0, 120.0), (28.0, 80.0), (28.0, 46.0));
            pen.curve((28.0, 16.0), (44.0, 0.0), (68.0, 0.0));
            pen.curve((98.0, 0.0), (114.0, 24.0), (114.0, 54.0));
            pen.curve((114.0, 82.0), (100.0, 100.0), (82.0, 98.0));
            pen.curve((66.0, 96.0), (66.0, 76.0), (86.0, 74.0));
            pen.curve((108.0, 72.0), (126.0, 76.0), (142.0, 88.0));
            pen.advance(142.0, 88.0);
        }
        'j' => {
            pen.mark((60.0, 146.0), (60.5, 146.0));
            pen.curve((20.0, 48.0), (38.0, 74.0), (50.0, 100.0));
            pen.curve((50.0, 40.0), (50.0, -30.0), (42.0, -84.0));
            pen.curve((36.0, -122.0), (16.0, -136.0), (-4.0, -132.0));
            pen.curve((-34.0, -126.0), (-28.0, -84.0), (4.0, -58.0));
            pen.curve((38.0, -30.0), (70.0, -4.0), (98.0, 30.0));
            pen.advance(98.0, 30.0);
        }
        'n' => {
            pen.curve((10.0, pen.height + 12.0), (16.0, 100.0), (26.0, 98.0));
            pen.curve((36.0, 94.0), (30.0, 44.0), (28.0, 0.0));
            pen.curve((34.0, 56.0), (56.0, 100.0), (84.0, 100.0));
            pen.curve((108.0, 100.0), (112.0, 80.0), (110.0, 54.0));
            pen.curve((107.0, 18.0), (116.0, 0.0), (136.0, 0.0));
            pen.curve((154.0, 0.0), (166.0, 16.0), (180.0, 30.0));
            pen.advance(180.0, 30.0);
        }
        'r' => {
            pen.curve((16.0, 50.0), (28.0, 82.0), (34.0, 114.0));
            pen.curve((42.0, 96.0), (62.0, 94.0), (86.0, 94.0));
            pen.curve((76.0, 72.0), (68.0, 48.0), (68.0, 32.0));
            pen.curve((68.0, 10.0), (80.0, 0.0), (98.0, 0.0));
            pen.curve((116.0, 0.0), (130.0, 14.0), (146.0, 32.0));
            pen.advance(146.0, 32.0);
        }
        'u' => {
            pen.curve((10.0, pen.height + 10.0), (20.0, 102.0), (26.0, 98.0));
            pen.curve((28.0, 74.0), (20.0, 52.0), (20.0, 36.0));
            pen.curve((20.0, 12.0), (34.0, 0.0), (52.0, 0.0));
            pen.curve((80.0, 0.0), (100.0, 44.0), (106.0, 98.0));
            pen.curve((102.0, 72.0), (100.0, 56.0), (100.0, 42.0));
            pen.curve((100.0, 14.0), (112.0, 0.0), (130.0, 0.0));
            pen.curve((148.0, 0.0), (160.0, 16.0), (174.0, 30.0));
            pen.advance(174.0, 30.0);
        }
        _ => return None,
    }
    Some(())
}
