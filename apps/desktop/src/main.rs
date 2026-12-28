//! Kaleido for Windows and Linux.
#![cfg_attr(windows, windows_subsystem = "windows")]
// A Mac only takes pictures, so what touches the system waits for the other two.
#![cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code))]

mod app;
mod calendar;
mod features;
mod motion;
mod palette;
mod platform;
mod ports;
mod snapshots;
mod words;

#[allow(missing_docs, clippy::all)]
mod ui {
    slint::include_modules!();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    platform::start_loop(slint::BackendSelector::new().backend_name("winit".into()).with_winit_window_attributes_hook(platform::dress))?;
    match arguments.next().as_deref() {
        Some("--snapshots") => snapshots::take(arguments.next().ok_or("--snapshots needs a folder")?.into(), arguments.next(), arguments.next()),
        _ => app::run(),
    }
}
