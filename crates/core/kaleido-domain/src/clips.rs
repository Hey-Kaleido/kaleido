//! What the user copied lately. Lives in memory only.
use jiff::Timestamp;

const MOST_CLIPS: usize = 30;
const LONGEST_CLIP: usize = 20_000;

/// One copied text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    /// Identifies it until it is forgotten.
    pub id: u64,
    /// The whole text.
    pub text: String,
    /// When it was last copied.
    pub at: Timestamp,
}

/// Texts copied since the app opened, newest first.
#[derive(Debug, Default)]
pub struct Clips {
    items: Vec<Clip>,
    last_id: u64,
}

impl Clips {
    /// Remembers a text. Secrets, blanks and very long texts are never kept; a repeated one moves to the top.
    pub fn record(&mut self, text: String, is_secret: bool, at: Timestamp) {
        if is_secret || text.trim().is_empty() || text.chars().count() > LONGEST_CLIP {
            return;
        }
        self.items.retain(|clip| clip.text != text);
        self.last_id += 1;
        self.items.insert(0, Clip { id: self.last_id, text, at });
        self.items.truncate(MOST_CLIPS);
    }

    /// Everything remembered, newest first.
    pub fn items(&self) -> &[Clip] {
        &self.items
    }

    /// Forgets one text.
    pub fn forget(&mut self, id: u64) {
        self.items.retain(|clip| clip.id != id);
    }

    /// Forgets everything.
    pub fn clear(&mut self) {
        self.items.clear();
    }
}
