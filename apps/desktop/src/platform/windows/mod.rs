//! Windows.
mod apps;
mod clipboard;
mod machine;
mod player;
mod secrets;
mod sound;

use super::{files::Watched, towns::Maps};
use crate::ports::{Adapters, Refusal};
use slint::{BackendSelector, PlatformError, winit_030::winit::{platform::windows::WindowAttributesExtWindows, window::WindowAttributes}};
use std::sync::Arc;
use windows::{core::{Error, PWSTR}, Win32::{
    System::{Com::{COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree}, Power::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState}},
    UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW},
}};

/// Everything Windows lends to the app.
pub fn adapters() -> Adapters {
    Adapters {
        player: Arc::new(player::Media),
        sound: Arc::new(sound::Audio),
        machine: Arc::new(machine::Computer),
        apps: Arc::new(apps::Programs),
        clipboard: Arc::new(clipboard::Board),
        secrets: Arc::new(secrets::Vault),
        towns: Arc::new(Maps),
        speaker: Arc::new(super::speaker::Speakers::default()),
        home: dirs::home_dir().unwrap_or_default(),
        downloads: Arc::new(Watched(dirs::download_dir())),
        pretends: false,
    }
}

impl From<Error> for Refusal {
    fn from(_: Error) -> Self {
        Self::Failed
    }
}

/// Lets this thread use COM. It lasts as long as the thread.
fn use_com() {
    // SAFETY: takes no pointers; a thread that already chose its way keeps it.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

/// Takes a text that COM lent and frees it.
fn taken(text: PWSTR) -> String {
    if text.is_null() {
        return String::new();
    }
    // SAFETY: COM hands over a text that ends in zero, which is freed only once, here.
    unsafe {
        let copy = text.to_string().unwrap_or_default();
        CoTaskMemFree(Some(text.0.cast()));
        copy
    }
}

/// Keeps the computer awake. The request belongs to the thread, so it is always used from the one of the interface.
pub struct Power;

impl Power {
    /// Holds nothing yet.
    pub fn new() -> Self {
        Self
    }

    /// Replaces any previous hold.
    pub fn hold(&self, keep_display_awake: bool) {
        let display = if keep_display_awake { ES_DISPLAY_REQUIRED } else { Default::default() };
        // SAFETY: takes only flags.
        unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | display) };
    }

    /// Lets the computer sleep again.
    pub fn release(&self) {
        // SAFETY: takes only flags.
        unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
    }
}

/// Whether the user turned the animations of Windows off.
pub fn prefers_no_motion() -> bool {
    let mut animates = windows::core::BOOL(1);
    // SAFETY: this query writes one BOOL.
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut animates).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    read.is_ok() && !animates.as_bool()
}

/// Out of the taskbar and without taking the focus.
pub fn dress(attributes: WindowAttributes) -> WindowAttributes {
    attributes.with_skip_taskbar(true).with_active(false)
}

/// The usual event loop.
pub fn start_loop(selector: BackendSelector) -> Result<(), PlatformError> {
    selector.select()
}
