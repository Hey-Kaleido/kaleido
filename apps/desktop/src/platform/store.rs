//! Files of the app, in a folder only the user can read.
use serde::{Serialize, de::DeserializeOwned};
use std::{fs, io, path::{Path, PathBuf}};

/// A folder with JSON files. Without a folder nothing is kept.
#[derive(Debug, Clone)]
pub struct Store(Option<PathBuf>);

impl Store {
    /// The user's own data folder.
    pub fn of_user() -> Self {
        Self(dirs::data_local_dir().map(|folder| folder.join("Kaleido")))
    }

    /// Keeps nothing.
    pub fn nowhere() -> Self {
        Self(None)
    }

    /// The folder, for what is not JSON.
    pub fn folder(&self) -> Option<&Path> {
        self.0.as_deref()
    }

    /// What a file holds; none when it is missing or unreadable.
    pub fn read<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_slice(&fs::read(self.0.as_ref()?.join(name)).ok()?).ok()
    }

    /// Replaces a file whole, so a crash never leaves half of it.
    pub fn write<T: Serialize>(&self, name: &str, value: &T) {
        if let Err(error) = self.try_write(name, value) {
            eprintln!("Kaleido could not save {name}: {error}");
        }
    }

    fn try_write<T: Serialize>(&self, name: &str, value: &T) -> io::Result<()> {
        let Some(folder) = &self.0 else { return Ok(()) };
        create_private(folder)?;
        let new = folder.join(format!("{name}.new"));
        fs::write(&new, serde_json::to_vec(value)?)?;
        fs::rename(new, folder.join(name))
    }
}

#[cfg(unix)]
fn create_private(folder: &PathBuf) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(folder)
}

/// The data folder of Windows already belongs to the user alone.
#[cfg(not(unix))]
fn create_private(folder: &PathBuf) -> io::Result<()> {
    fs::create_dir_all(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read_again() {
        let folder = std::env::temp_dir().join(format!("kaleido-store-{}", std::process::id()));
        let store = Store(Some(folder.clone()));
        assert_eq!(store.read::<Vec<u8>>("a.json"), None);
        store.write("a.json", &[1, 2]);
        assert_eq!(store.read::<Vec<u8>>("a.json"), Some(vec![1, 2]));
        fs::remove_dir_all(folder).unwrap();
    }
}
