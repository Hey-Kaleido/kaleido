//! Linux.
mod apps;
mod clipboard;
mod machine;
mod player;
mod screen;
mod secrets;
mod sound;

use super::{files::Watched, towns::Maps};
use crate::ports::{Adapters, Refusal};
use slint::{BackendSelector, PlatformError, winit_030::winit::{event_loop::EventLoop, platform::x11::{EventLoopBuilderExtX11, WindowAttributesExtX11, WindowType}, window::WindowAttributes}};
use std::{cell::RefCell, env, process::{Child, Command, Stdio}, sync::{Arc, OnceLock}};
use zbus::blocking::Connection;

/// Everything Linux lends to the app.
pub fn adapters() -> Adapters {
    Adapters {
        player: Arc::new(player::Mpris),
        sound: Arc::new(sound::Pulse),
        machine: Arc::new(machine::Computer),
        apps: Arc::new(apps::Programs),
        clipboard: Arc::new(clipboard::Board::default()),
        secrets: Arc::new(secrets::Ring),
        towns: Arc::new(Maps),
        speaker: Arc::new(super::speaker::Speakers::default()),
        home: dirs::home_dir().unwrap_or_default(),
        downloads: Arc::new(Watched(dirs::download_dir())),
        pretends: false,
    }
}

/// The bus of the session. One connection for everything: some services stop their work when it closes.
fn bus() -> Option<&'static Connection> {
    static BUS: OnceLock<Option<Connection>> = OnceLock::new();
    BUS.get_or_init(|| Connection::session().inspect_err(|error| eprintln!("Kaleido could not reach the session bus: {error}")).ok()).as_ref()
}

fn is_wayland() -> bool {
    env::var("XDG_SESSION_TYPE").is_ok_and(|kind| kind == "wayland") || env::var_os("WAYLAND_DISPLAY").is_some()
}

/// Runs a program of the system without a shell. A program that is not there is something this computer does not have.
fn run(program: &str, words: &[&str]) -> Result<String, Refusal> {
    let answer = Command::new(program).args(words).env("LC_ALL", "C").stdin(Stdio::null()).output();
    let answer = answer.map_err(|error| if error.kind() == std::io::ErrorKind::NotFound { Refusal::Unsupported } else { Refusal::Failed })?;
    if answer.status.success() { Ok(String::from_utf8_lossy(&answer.stdout).into_owned()) } else { Err(Refusal::Failed) }
}

/// Starts a program that stays open after this one ends.
fn start(program: &str, words: &[&str]) -> Result<(), Refusal> {
    let child = Command::new(program).args(words).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    let mut child = child.map_err(|error| if error.kind() == std::io::ErrorKind::NotFound { Refusal::Unsupported } else { Refusal::Failed })?;
    // Someone must hear that it ended, or it would stay as a zombie.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Keeps the computer awake with an inhibitor of systemd, visible in `systemd-inhibit --list`.
pub struct Power(RefCell<Option<Child>>);

impl Power {
    /// Holds nothing yet.
    pub fn new() -> Self {
        Self(RefCell::new(None))
    }

    /// Replaces any previous hold.
    pub fn hold(&self, keep_display_awake: bool) {
        self.release();
        let what = if keep_display_awake { "--what=idle:sleep" } else { "--what=sleep" };
        // `cat` ends when Kaleido does, even after a crash, and the inhibitor with it.
        let child = Command::new("systemd-inhibit").args([what, "--who=Kaleido", "--why=Awake session", "--mode=block", "cat"]).stdin(Stdio::piped()).stdout(Stdio::null()).spawn();
        match child {
            Ok(child) => *self.0.borrow_mut() = Some(child),
            Err(error) => eprintln!("Kaleido could not keep the computer awake: {error}"),
        }
    }

    /// Lets the computer sleep again.
    pub fn release(&self) {
        if let Some(mut child) = self.0.take() {
            drop(child.stdin.take());
            let _ = child.wait();
        }
    }
}

/// Whether the user turned the animations of GNOME off.
pub fn prefers_no_motion() -> bool {
    let answer = Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "enable-animations"]).output();
    answer.is_ok_and(|answer| answer.stdout.starts_with(b"false"))
}

/// A panel, which window managers keep above and out of their lists.
pub fn dress(attributes: WindowAttributes) -> WindowAttributes {
    attributes.with_active(false).with_x11_window_type(vec![WindowType::Dock])
}

/// Goes through X11 whenever it can: Wayland lets no window choose its place, and its layer shell needs another toolkit.
pub fn start_loop(selector: BackendSelector) -> Result<(), PlatformError> {
    if env::var_os("DISPLAY").is_none() {
        return selector.select();
    }
    let mut builder = EventLoop::with_user_event();
    builder.with_x11();
    selector.with_winit_event_loop_builder(builder).select()
}
