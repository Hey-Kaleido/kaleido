//! Size of the island on its way between closed and open.
use crate::motion::{CLOSED_RADIUS, CLOSED_WIDTH, COLLAPSE, EXPAND, ISLAND_WIDTH, OPEN_RADIUS, PEEK, SETTLE, SHOULDER, SWELL, Spring};
use kaleido_domain::{IslandSize, MarkPiece, Stroke, handwriting, island_outline, mark_piece};
use std::fmt::Write;

/// Height of the closed island.
pub const CLOSED_HEIGHT: f64 = 32.0;
/// What the closed island grows under the pointer.
pub const PEEK_ROOM: (f64, f64) = (12.0, 5.0);
const SWELL_SECONDS: f64 = 0.16;

/// What to draw now.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// Width with its shoulders.
    pub width: f64,
    /// Height without the drop.
    pub height: f64,
    /// Outline, as the commands of an SVG path.
    pub outline: String,
    /// From closed, 0, to open, 1.
    pub openness: f64,
    /// How far the edge stretches.
    pub swell: f64,
}

/// The surface at the top of the screen.
pub struct Island {
    is_open: bool,
    is_peeking: bool,
    is_reaching: bool,
    has_motion: bool,
    width: Spring,
    height: Spring,
    radius: Spring,
    swell: Spring,
    openness: Spring,
    lean: f64,
    swells_for: f64,
}

impl Island {
    /// Closed. Without motion every change is immediate.
    pub fn new(has_motion: bool) -> Self {
        Self {
            is_open: false,
            is_peeking: false,
            is_reaching: false,
            has_motion,
            width: Spring::new(CLOSED_WIDTH),
            height: Spring::new(CLOSED_HEIGHT),
            radius: Spring::new(CLOSED_RADIUS),
            swell: Spring::new(0.0),
            openness: Spring::new(0.0),
            lean: 0.0,
            swells_for: 0.0,
        }
    }

    /// Whether it is open, or on its way.
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Opens or closes. The bar below falls from it like a drop, and goes back into it.
    pub fn set_open(&mut self, is_open: bool) {
        if self.is_open != is_open {
            self.is_open = is_open;
            self.pull(if is_open { 26.0 } else { 9.0 }, 0.0);
        }
    }

    /// Grows a little under the pointer while it is closed.
    pub fn peek(&mut self, is_peeking: bool) {
        self.is_peeking = is_peeking;
    }

    /// Keeps the edge stretched while a file is over the island.
    pub fn reach(&mut self, is_near: bool) {
        self.is_reaching = is_near;
        if self.has_motion {
            (self.lean, self.swells_for) = (0.0, 0.0);
            if is_near { self.swell.go(22.0, SWELL) } else { self.swell.go(0.0, SETTLE) }
        }
    }

    /// Stretches the bottom edge for a moment, `lean` away from the center.
    pub fn pull(&mut self, distance: f64, lean: f64) {
        if self.has_motion && !self.is_reaching {
            self.lean = lean;
            self.swell.go(distance, SWELL);
            self.swells_for = SWELL_SECONDS;
        }
    }

    /// Follows its content: the width it needs closed and the height it needs open.
    pub fn fit(&mut self, closed_width: f64, open_height: f64) {
        let feel = if self.is_open { EXPAND } else { COLLAPSE };
        let shoulders = 2.0 * SHOULDER;
        let (width, height, radius, openness) = if self.is_open {
            (ISLAND_WIDTH + shoulders, open_height, OPEN_RADIUS, 1.0)
        } else {
            let (wider, taller) = if self.is_peeking { PEEK_ROOM } else { (0.0, 0.0) };
            (closed_width.max(CLOSED_WIDTH) + shoulders + wider, CLOSED_HEIGHT + taller, CLOSED_RADIUS, 0.0)
        };
        let feel = if !self.is_open && self.openness.value() < 1.0 { PEEK } else { feel };
        self.width.go(width, feel);
        self.height.go(height, feel);
        self.radius.go(radius, feel);
        // Small numbers rest too early for a spring measured in pixels.
        self.openness.go(openness * 100.0, feel);
    }

    /// Moves on. Returns whether something still moves.
    pub fn advance(&mut self, seconds: f64) -> bool {
        let springs = [&mut self.width, &mut self.height, &mut self.radius, &mut self.openness];
        if !self.has_motion {
            springs.into_iter().for_each(Spring::jump);
            return false;
        }
        if self.swells_for > 0.0 {
            self.swells_for -= seconds;
            if self.swells_for <= 0.0 {
                self.swell.go(0.0, SETTLE);
            }
        }
        // Every spring must advance, so this cannot stop at the first one that moves.
        let moving = springs.into_iter().filter_map(|spring| spring.advance(seconds).then_some(())).count();
        self.swell.advance(seconds) || moving > 0 || self.swells_for > 0.0
    }

    /// What to draw now.
    pub fn frame(&self) -> Frame {
        let (width, height) = (self.width.value(), self.height.value());
        let size = IslandSize { width, height, shoulder: SHOULDER, radius: self.radius.value(), swell: self.swell.value(), lean: self.lean };
        Frame { width, height, outline: commands(&island_outline(size)), openness: (self.openness.value() / 100.0).clamp(0.0, 1.0), swell: self.swell.value() }
    }
}

/// Height of the window around the open island: what is empty below would swallow clicks meant for other apps.
/// It grows at once and shrinks at rest, so it never cuts a moving island.
pub fn height_around(now: f64, wanted: f64, moves: bool) -> f64 {
    if moves { now.max(wanted) } else { wanted }
}

/// Strokes as the commands of a closed SVG path.
pub fn commands(strokes: &[Stroke]) -> String {
    open_path(strokes) + "Z"
}

fn open_path(strokes: &[Stroke]) -> String {
    let mut text = String::new();
    for stroke in strokes {
        let _ = match stroke {
            Stroke::Move { x, y } => write!(text, "M{x:.2} {y:.2}"),
            Stroke::Line { x, y } => write!(text, "L{x:.2} {y:.2}"),
            Stroke::Curve { x1, y1, x2, y2, x, y } => write!(text, "C{x1:.2} {y1:.2} {x2:.2} {y2:.2} {x:.2} {y:.2}"),
        };
    }
    text
}

/// The upper leaf of the mark alone: from its tip at 0, 0 to its other end at 0, −1.
pub fn petal() -> String {
    const TIP: (f64, f64) = (40.0, 46.0);
    const ACROSS: (f64, f64) = (46.0, 38.0);
    let (size, turn) = (ACROSS.0.hypot(ACROSS.1).recip(), ACROSS.1.atan2(ACROSS.0) - std::f64::consts::FRAC_PI_2);
    let place = |x: f64, y: f64| {
        let (x, y) = ((x - TIP.0) * size, (y - TIP.1) * size);
        (x * turn.cos() - y * turn.sin(), x * turn.sin() + y * turn.cos())
    };
    commands(&moved(mark_piece(MarkPiece::Upper), place))
}

/// A word written by hand on a sheet of 440 by 189, up to a part of its length. None when a letter has no strokes.
pub fn handwriting_until(word: &str, part: f64) -> Option<String> {
    const SHEET: (f64, f64) = (440.0, 189.0);
    let strokes = handwriting(word)?;
    let points = strokes.iter().map(end);
    let (left, right, top, bottom) = points.fold((f64::MAX, f64::MIN, f64::MAX, f64::MIN), |edges, (x, y)| (edges.0.min(x), edges.1.max(x), edges.2.min(y), edges.3.max(y)));
    let size = (SHEET.0 / (right - left)).min(SHEET.1 / (bottom - top));
    let (left, top) = ((SHEET.0 - (right - left) * size) / 2.0 - left * size, (SHEET.1 - (bottom - top) * size) / 2.0 - top * size);
    let strokes = moved(strokes, |x, y| (x * size + left, y * size + top));
    Some(open_path(&trimmed(&strokes, part)))
}

fn end(stroke: &Stroke) -> (f64, f64) {
    match *stroke {
        Stroke::Move { x, y } | Stroke::Line { x, y } | Stroke::Curve { x, y, .. } => (x, y),
    }
}

fn moved(strokes: Vec<Stroke>, place: impl Fn(f64, f64) -> (f64, f64)) -> Vec<Stroke> {
    let one = |stroke| match stroke {
        Stroke::Move { x, y } => { let (x, y) = place(x, y); Stroke::Move { x, y } }
        Stroke::Line { x, y } => { let (x, y) = place(x, y); Stroke::Line { x, y } }
        Stroke::Curve { x1, y1, x2, y2, x, y } => {
            let ((x1, y1), (x2, y2), (x, y)) = (place(x1, y1), place(x2, y2), place(x, y));
            Stroke::Curve { x1, y1, x2, y2, x, y }
        }
    };
    strokes.into_iter().map(one).collect()
}

/// The first part of some strokes, measured along the pen.
fn trimmed(strokes: &[Stroke], part: f64) -> Vec<Stroke> {
    let mut from = (0.0, 0.0);
    let lengths: Vec<f64> = strokes.iter().map(|stroke| { let length = length(from, stroke); from = end(stroke); length }).collect();
    let mut left = lengths.iter().sum::<f64>() * part.clamp(0.0, 1.0);
    let mut kept = Vec::new();
    from = (0.0, 0.0);
    for (stroke, length) in strokes.iter().zip(lengths) {
        if matches!(stroke, Stroke::Move { .. }) || length <= left {
            kept.push(*stroke);
        } else if left <= 0.0 {
            break;
        } else {
            kept.push(cut(from, stroke, left / length));
            break;
        }
        left -= length;
        from = end(stroke);
    }
    // A stroke not begun yet would leave a dot.
    if matches!(kept.last(), Some(Stroke::Move { .. })) {
        kept.pop();
    }
    kept
}

fn length(from: (f64, f64), stroke: &Stroke) -> f64 {
    const PIECES: u32 = 24;
    match stroke {
        Stroke::Move { .. } => 0.0,
        Stroke::Line { x, y } => (x - from.0).hypot(y - from.1),
        Stroke::Curve { .. } => {
            let mut before = from;
            (1..=PIECES).map(|step| { let next = end(&cut(from, stroke, f64::from(step) / f64::from(PIECES))); let piece = (next.0 - before.0).hypot(next.1 - before.1); before = next; piece }).sum()
        }
    }
}

fn cut(from: (f64, f64), stroke: &Stroke, part: f64) -> Stroke {
    let between = |one: (f64, f64), other: (f64, f64)| (one.0 + (other.0 - one.0) * part, one.1 + (other.1 - one.1) * part);
    match *stroke {
        Stroke::Curve { x1, y1, x2, y2, x, y } => {
            let (one, two, three) = (between(from, (x1, y1)), between((x1, y1), (x2, y2)), between((x2, y2), (x, y)));
            let (first, second) = (between(one, two), between(two, three));
            let last = between(first, second);
            Stroke::Curve { x1: one.0, y1: one.1, x2: first.0, y2: first.1, x: last.0, y: last.1 }
        }
        _ => { let (x, y) = between(from, end(stroke)); Stroke::Line { x, y } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_grows_at_once_and_shrinks_at_rest() {
        assert_eq!(height_around(300.0, 500.0, true), 500.0);
        assert_eq!(height_around(500.0, 300.0, true), 500.0);
        assert_eq!(height_around(500.0, 300.0, false), 300.0);
    }

    #[test]
    fn it_opens_to_its_content_and_closes_again() {
        let mut island = Island::new(true);
        island.set_open(true);
        island.fit(100.0, 300.0);
        while island.advance(1.0 / 60.0) {}
        let open = island.frame();
        assert_eq!((open.width, open.height, open.openness), (ISLAND_WIDTH + 2.0 * SHOULDER, 300.0, 1.0));
        island.set_open(false);
        island.fit(100.0, 300.0);
        while island.advance(1.0 / 60.0) {}
        let closed = island.frame();
        assert_eq!((closed.width, closed.height, closed.openness), (CLOSED_WIDTH + 2.0 * SHOULDER, CLOSED_HEIGHT, 0.0));
    }

    #[test]
    fn without_motion_it_changes_at_once() {
        let mut island = Island::new(false);
        island.set_open(true);
        island.fit(100.0, 300.0);
        assert!(!island.advance(0.0));
        assert_eq!(island.frame().height, 300.0);
    }

    #[test]
    fn the_pen_never_leaves_the_sheet() {
        let whole = handwriting_until("Hola", 1.0).unwrap();
        let half = handwriting_until("Hola", 0.5).unwrap();
        assert!(handwriting_until("Hola", 0.0).unwrap().is_empty() && half.len() < whole.len());
        let numbers = whole.split(|letter: char| !(letter.is_ascii_digit() || letter == '.' || letter == '-')).filter_map(|text| text.parse::<f64>().ok());
        let far: Vec<_> = numbers.filter(|number| !(-60.0..=500.0).contains(number)).collect();
        assert!(far.is_empty(), "{far:?}");
    }
}
