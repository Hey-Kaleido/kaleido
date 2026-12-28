//! Copied text.
use crate::ports::{Clipboard, Copied, Refusal};
use std::sync::{Mutex, MutexGuard};

/// The clipboard of the session. On Linux a copied text lives in the program that copied it, so this one is kept.
#[derive(Default)]
pub struct Board(Mutex<Option<arboard::Clipboard>>);

impl Board {
    fn opened(&self) -> Option<MutexGuard<'_, Option<arboard::Clipboard>>> {
        let mut board = self.0.lock().unwrap_or_else(|broken| broken.into_inner());
        if board.is_none() {
            *board = arboard::Clipboard::new().ok();
        }
        board.is_some().then_some(board)
    }
}

impl Clipboard for Board {
    fn read(&self) -> Option<Copied> {
        let text = self.opened()?.as_mut()?.get_text().ok()?;
        Some(Copied { text, is_secret: false })
    }
    fn write(&self, text: &str) -> Result<(), Refusal> {
        let mut board = self.opened().ok_or(Refusal::Unsupported)?;
        board.as_mut().ok_or(Refusal::Unsupported)?.set_text(text).map_err(|_| Refusal::Failed)
    }
    /// Only some programs of KDE mark what is private, so nothing is remembered here.
    fn knows_secrets(&self) -> bool {
        false
    }
}
