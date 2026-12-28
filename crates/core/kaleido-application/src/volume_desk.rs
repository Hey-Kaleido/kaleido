//! Volumes the user changed. While one change is being made only the last one waits.
use std::collections::{HashMap, HashSet};

const UNTOUCHED: u8 = 100;

/// Volume of each app, from 0 to 100.
#[derive(Debug, Default)]
pub struct VolumeDesk {
    volumes: HashMap<String, u8>,
    busy: HashSet<String>,
}

impl VolumeDesk {
    /// Only the apps with a changed volume.
    pub fn volumes(&self) -> &HashMap<String, u8> {
        &self.volumes
    }

    /// Volume of an app.
    pub fn volume(&self, app: &str) -> u8 {
        self.volumes.get(app).copied().unwrap_or(UNTOUCHED)
    }

    /// Which of the `known` apps stay on the list after they stop sounding: those with a changed volume.
    pub fn silent(&self, playing: &[String], known: &[String]) -> Vec<String> {
        known.iter().filter(|app| self.volumes.contains_key(*app) && !playing.contains(app)).cloned().collect()
    }

    /// The user wants another volume. True when nothing is being changed in that app, so it can be made now.
    pub fn set(&mut self, app: String, percent: u8) -> bool {
        if percent < UNTOUCHED { self.volumes.insert(app.clone(), percent) } else { self.volumes.remove(&app) };
        self.busy.insert(app)
    }

    /// A change was made. Returns the one that waited, if the user moved on meanwhile.
    pub fn made(&mut self, app: &str, percent: u8) -> Option<u8> {
        let wanted = self.volume(app);
        if wanted != percent {
            return Some(wanted);
        }
        self.busy.remove(app);
        None
    }

    /// A change could not be made: the app sounds as before.
    pub fn failed(&mut self, app: &str) {
        self.volumes.remove(app);
        self.busy.remove(app);
    }
}
