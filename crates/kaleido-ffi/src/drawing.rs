//! Restates how an answer is drawn for UniFFI.
use kaleido_domain::{Bar, Piece};

#[uniffi::remote(Record)]
pub struct Bar {
    pub label: String,
    pub amount: f64,
    pub shown: String,
}

#[uniffi::remote(Enum)]
pub enum Piece {
    Text { markdown: String },
    Heading { text: String },
    List { items: Vec<String>, is_numbered: bool },
    Table { header: Vec<String>, rows: Vec<Vec<String>> },
    Bars { bars: Vec<Bar> },
    Choices { options: Vec<String> },
}

/// Reads an answer into pieces, in order. Nothing in it is ever run.
#[uniffi::export]
pub fn draw(answer: String) -> Vec<Piece> {
    kaleido_domain::draw(&answer)
}
