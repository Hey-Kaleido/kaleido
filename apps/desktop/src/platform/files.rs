//! Files of the user: finding one by its name, and the ones a browser is downloading.
use super::load::bytes;
use crate::ports::{Download, Downloads};
use kaleido_domain::download_name;
use std::{cmp::Reverse, collections::VecDeque, fs, path::{Path, PathBuf}, time::{Duration, Instant, SystemTime}};

const MOST_FOUND: usize = 5;
const PATIENCE: Duration = Duration::from_secs(4);
/// Folders of tools, never of the user.
const SKIPPED: [&str; 7] = ["node_modules", "target", "AppData", "Library", "snap", "__pycache__", "vendor"];
/// A download that nobody touches was left behind.
const ABANDONED: Duration = Duration::from_secs(120);

/// Looks for a name below a folder, the nearest and newest first, for a few seconds at most.
pub fn find(home: &Path, name: &str) -> Vec<String> {
    let (wanted, start) = (name.trim().to_lowercase(), Instant::now());
    let mut folders = VecDeque::from([home.to_owned()]);
    let mut found: Vec<(bool, Reverse<Option<SystemTime>>, String)> = Vec::new();
    while let Some(folder) = folders.pop_front().filter(|_| start.elapsed() < PATIENCE && !wanted.is_empty()) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            // A link could lead out of the home or back into it.
            let Ok(kind) = entry.file_type() else { continue };
            if file.starts_with('.') || SKIPPED.contains(&file.as_str()) || kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                folders.push_back(entry.path());
            } else if file.to_lowercase().contains(&wanted) {
                let is_other = Path::new(&file).file_stem().is_none_or(|stem| stem.to_string_lossy().to_lowercase() != wanted);
                found.push((is_other, Reverse(entry.metadata().and_then(|data| data.modified()).ok()), entry.path().display().to_string()));
            }
        }
    }
    found.sort();
    found.into_iter().take(MOST_FOUND).map(|(.., path)| path).collect()
}

/// Unfinished files of a folder. Browsers do not tell how big they will be.
pub struct Watched(pub Option<PathBuf>);

impl Downloads for Watched {
    fn read(&self) -> Vec<Download> {
        let entries = self.0.iter().filter_map(|folder| fs::read_dir(folder).ok()).flatten().flatten();
        let one = |entry: fs::DirEntry| {
            let data = entry.metadata().ok()?;
            let is_alive = data.modified().ok()?.elapsed().is_ok_and(|age| age < ABANDONED);
            let file = entry.file_name().to_string_lossy().into_owned();
            let name = download_name(&file)?;
            is_alive.then(|| Download { name: name.into(), fraction: None, size: bytes(data.len()) })
        };
        entries.filter_map(one).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exact_name_comes_first() {
        let home = std::env::temp_dir().join(format!("kaleido-files-{}", std::process::id()));
        fs::create_dir_all(home.join("work/node_modules")).unwrap();
        for file in ["old budget.txt", "work/Budget.xlsx", "work/node_modules/budget.js"] {
            fs::write(home.join(file), "").unwrap();
        }
        let found = find(&home, "budget");
        fs::remove_dir_all(&home).unwrap();
        assert_eq!(found, [home.join("work").join("Budget.xlsx"), home.join("old budget.txt")].map(|file| file.display().to_string()));
    }
}
