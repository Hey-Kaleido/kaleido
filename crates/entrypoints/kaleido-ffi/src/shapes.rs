//! Drawings shared by the native apps.
use kaleido_domain::{MarkPiece, Stroke};

#[uniffi::remote(Enum)]
pub enum Stroke {
    Move { x: f64, y: f64 },
    Line { x: f64, y: f64 },
    Curve { x1: f64, y1: f64, x2: f64, y2: f64, x: f64, y: f64 },
}

#[uniffi::remote(Enum)]
pub enum MarkPiece {
    Upper,
    Lower,
}

/// Closed outline of a leaf of the mark, on a grid of 96 by 96.
#[uniffi::export]
pub fn mark_piece(piece: MarkPiece) -> Vec<Stroke> {
    kaleido_domain::mark_piece(piece)
}

/// A word in cursive, to be fitted to its place keeping its proportions. None when a letter has no drawing.
#[uniffi::export]
pub fn handwriting(word: &str) -> Option<Vec<Stroke>> {
    kaleido_domain::handwriting(word)
}
