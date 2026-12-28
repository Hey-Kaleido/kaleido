//! Installed and open programs, from the entries that every desktop reads.
use super::{screen::{Seen, screen}, start};
use crate::ports::{Apps, Named, Refusal};
use std::{collections::HashMap, env, fs, path::{Path, PathBuf}};

/// Programs of Linux.
pub struct Programs;

/// What an entry says about a program.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Entry {
    path: PathBuf,
    name: String,
    class: String,
}

/// Folders with entries, the ones of the user first.
fn folders() -> Vec<PathBuf> {
    let shared = env::var("XDG_DATA_DIRS").ok().filter(|list| !list.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let mut all: Vec<_> = dirs::data_dir().into_iter().chain(shared.split(':').map(PathBuf::from)).collect();
    // Not every session lists the ones of Flatpak and Snap.
    all.extend(dirs::data_dir().map(|folder| folder.join("flatpak/exports/share")));
    all.extend(["/var/lib/flatpak/exports/share", "/var/lib/snapd/desktop"].map(PathBuf::from));
    all.into_iter().map(|folder| folder.join("applications")).collect()
}

/// Reads an entry in the language of the user. None for the ones that ask not to be shown.
fn entry(path: &Path, text: &str, language: &str) -> Option<Entry> {
    let lines = text.lines().skip_while(|line| line.trim() != "[Desktop Entry]").skip(1).take_while(|line| !line.starts_with('['));
    let facts: HashMap<&str, &str> = lines.filter_map(|line| line.split_once('=')).map(|(key, value)| (key.trim(), value.trim())).collect();
    let says = |key: &str| facts.get(key).copied().unwrap_or_default();
    if says("Type") != "Application" || says("NoDisplay") == "true" || says("Hidden") == "true" {
        return None;
    }
    let (full, short) = (language.replace('-', "_"), language.split(['-', '_']).next().unwrap_or_default());
    let name = [format!("Name[{full}]"), format!("Name[{short}]"), "Name".into()].iter().map(|key| says(key)).find(|name| !name.is_empty())?;
    Some(Entry { path: path.into(), name: name.into(), class: says("StartupWMClass").to_lowercase() })
}

fn entries() -> Vec<Entry> {
    let language = sys_locale::get_locale().unwrap_or_default();
    let mut known: HashMap<String, Option<Entry>> = HashMap::new();
    for file in folders().iter().filter_map(|folder| fs::read_dir(folder).ok()).flatten().flatten().map(|file| file.path()) {
        if file.extension().is_some_and(|kind| kind == "desktop") && let Some(id) = file.file_name() {
            // The first folder wins, also to hide a program.
            known.entry(id.to_string_lossy().into_owned()).or_insert_with(|| entry(&file, &fs::read_to_string(&file).ok()?, &language));
        }
    }
    known.into_values().flatten().collect()
}

/// The name of the program of a window. Its class is the one of an entry, or the name of its file.
fn named(class: &str, entries: &[Entry]) -> String {
    let class = class.to_lowercase();
    let stem = |entry: &Entry| entry.path.file_stem().map(|stem| stem.to_string_lossy().to_lowercase()).unwrap_or_default();
    let found = entries.iter().find(|entry| entry.class == class).or_else(|| entries.iter().find(|entry| { let stem = stem(entry); stem == class || stem.ends_with(&format!(".{class}")) }));
    found.map_or(class, |entry| entry.name.clone())
}

fn others() -> Vec<Seen> {
    screen().map(|screen| screen.windows()).unwrap_or_default().into_iter().filter(|seen| seen.process != std::process::id()).collect()
}

impl Apps for Programs {
    fn installed(&self) -> Vec<Named> {
        entries().into_iter().map(|entry| Named { id: entry.path.display().to_string(), name: entry.name }).collect()
    }
    fn open(&self) -> Vec<Named> {
        let entries = entries();
        let mut apps: Vec<_> = others().into_iter().map(|seen| Named { name: named(&seen.class, &entries), id: seen.class.to_lowercase() }).collect();
        apps.sort_by(|one, other| one.id.cmp(&other.id));
        apps.dedup_by(|one, other| one.id == other.id);
        apps
    }
    fn launch(&self, id: &str) -> Result<(), Refusal> {
        // Both understand every field of an entry, such as opening it in a terminal.
        start("gio", &["launch", id]).or_else(|_| {
            let name = Path::new(id).file_stem().ok_or(Refusal::Failed)?.to_string_lossy().into_owned();
            start("gtk-launch", &[&name])
        })
    }
    fn quit(&self, id: &str) -> Result<(), Refusal> {
        let screen = screen().ok_or(Refusal::Unsupported)?;
        let closed = others().into_iter().filter(|seen| seen.class.to_lowercase() == id).filter(|seen| screen.close(seen.window)).count();
        if closed > 0 { Ok(()) } else { Err(Refusal::Failed) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: &str = "# made by hand\n[Desktop Entry]\nType=Application\nName=Files\nName[es]=Archivos\nStartupWMClass=org.gnome.Nautilus\n[Desktop Action new]\nName=New Window\n";

    #[test]
    fn entries_speak_the_language_of_the_user() {
        let read = |text: &str, language: &str| entry(Path::new("/a/org.gnome.Nautilus.desktop"), text, language).map(|entry| entry.name);
        assert_eq!([read(FILES, "es-MX"), read(FILES, "de-DE")], [Some("Archivos".into()), Some("Files".into())]);
        assert_eq!(read(&FILES.replace("Type=Application", "Type=Application\nNoDisplay=true"), "es"), None);
        let entries = [entry(Path::new("/a/org.gnome.Nautilus.desktop"), FILES, "es").unwrap()];
        assert_eq!([named("Org.gnome.Nautilus", &entries), named("nautilus", &entries), named("xterm", &entries)], ["Archivos", "Archivos", "xterm"]);
    }
}
