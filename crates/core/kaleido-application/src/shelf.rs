//! Files left on the island for a moment. Only their place is remembered, never a copy.
const MOST: usize = 12;

/// The newest file goes first.
#[derive(Debug, Default)]
pub struct Shelf {
    files: Vec<String>,
}

impl Shelf {
    /// Paths of the files.
    pub fn files(&self) -> &[String] {
        &self.files
    }

    /// Puts files first, once each.
    pub fn add(&mut self, new: Vec<String>) {
        let old = std::mem::take(&mut self.files);
        self.files = new;
        self.files.extend(old);
        let mut seen = std::collections::HashSet::new();
        self.files.retain(|file| seen.insert(file.clone()));
        self.files.truncate(MOST);
    }

    /// Takes off every file that is not in the list.
    pub fn keep(&mut self, present: &[String]) {
        self.files.retain(|file| present.contains(file));
    }
}
