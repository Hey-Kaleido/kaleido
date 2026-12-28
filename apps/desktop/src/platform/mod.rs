//! What each system does its own way.
#[cfg(target_os = "linux")]
#[path = "linux/mod.rs"]
mod system;
#[cfg(windows)]
#[path = "windows/mod.rs"]
mod system;
#[cfg(not(any(windows, target_os = "linux")))]
#[path = "preview.rs"]
mod system;

pub mod files;
pub mod load;
pub mod pretend;
#[cfg(any(windows, target_os = "linux"))]
mod speaker;
mod store;
#[cfg(any(windows, target_os = "linux"))]
mod towns;

pub use store::Store;
pub use system::{Power, adapters, dress, prefers_no_motion, start_loop};

use crate::ports::{Adapters, Machine};
use jiff::ZonedDateTime;
use kaleido_application::{Clock, JournalStore, PresenceKeeper, RunningApps, SettingsStore, SleepGuard};
use kaleido_domain::{Journal, Settings};
use std::{collections::HashSet, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, thread};

/// Everything the engine needs from this computer.
pub struct Host {
    power: Power,
    store: Store,
    system: Adapters,
    open: Arc<Mutex<HashSet<String>>>,
    is_looking: Arc<AtomicBool>,
}

impl Host {
    /// Keeps its files in `store`.
    pub fn new(store: Store, system: &Adapters) -> Self {
        Self { power: Power::new(), store, system: system.clone(), open: Arc::default(), is_looking: Arc::default() }
    }

    fn machine(&self) -> &dyn Machine {
        &*self.system.machine
    }
}

impl Clock for Host {
    fn now(&self) -> ZonedDateTime {
        ZonedDateTime::now()
    }
}

impl SleepGuard for Host {
    fn hold(&self, keep_display_awake: bool) {
        self.power.hold(keep_display_awake);
    }
    fn release(&self) {
        self.power.release();
    }
}

impl PresenceKeeper for Host {
    fn is_authorized(&self) -> bool {
        self.machine().can_nudge()
    }
    fn seconds_since_input(&self) -> f64 {
        self.machine().seconds_since_input()
    }
    fn nudge(&self) {
        self.machine().nudge();
    }
}

impl RunningApps for Host {
    /// What was open a moment ago: looking takes longer than a frame, so it happens elsewhere.
    fn ids(&self) -> HashSet<String> {
        if !self.is_looking.swap(true, Ordering::AcqRel) {
            let (apps, open, is_looking) = (self.system.apps.clone(), self.open.clone(), self.is_looking.clone());
            thread::spawn(move || {
                let now = apps.open().into_iter().map(|app| app.id).collect();
                *open.lock().unwrap_or_else(|broken| broken.into_inner()) = now;
                is_looking.store(false, Ordering::Release);
            });
        }
        self.open.lock().unwrap_or_else(|broken| broken.into_inner()).clone()
    }
}

impl SettingsStore for Host {
    fn load(&self) -> Settings {
        if self.system.pretends {
            return serde_json::from_value(pretend::settings()).unwrap_or_default();
        }
        self.store.read("settings.json").unwrap_or_default()
    }
    fn save(&self, settings: &Settings) {
        self.store.write("settings.json", settings);
    }
}

impl JournalStore for Host {
    fn load_journal(&self) -> Journal {
        if self.system.pretends {
            return serde_json::from_value(pretend::journal()).unwrap_or_default();
        }
        self.store.read("journal.json").unwrap_or_default()
    }
    fn save_journal(&self, journal: &Journal) {
        self.store.write("journal.json", journal);
    }
}
