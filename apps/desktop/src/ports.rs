//! What the app needs from each system. An adapter that cannot do something says so and never pretends.
use kaleido_domain::{Appearance, MediaReading, MusicAction, MusicService, Town};
use std::{future::Future, path::PathBuf, pin::Pin, sync::Arc};

/// Why the system did not do something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// This computer has no way to do it, or Kaleido does not know it yet.
    Unsupported,
    /// Nothing plays.
    NoPlayer,
    /// The system tried and could not.
    Failed,
}

/// What to do with the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlayerOrder {
    /// Play, or pause when it plays.
    Toggle,
    /// Go to this second.
    Seek(f64),
    /// What the user said.
    Do(MusicAction),
}

/// Whatever plays on this computer. Every call may take a moment.
pub trait Player: Send + Sync {
    /// What plays now.
    fn read(&self) -> Option<MediaReading>;
    /// Its picture, as the file the player gives.
    fn cover(&self) -> Option<Vec<u8>>;
    /// Asks the player to do it.
    fn send(&self, order: PlayerOrder, service: Option<MusicService>) -> Result<(), Refusal>;
}

/// How loud the computer is.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Loudness {
    /// From 0 to 1.
    pub level: f64,
    /// Whether nothing sounds.
    pub is_muted: bool,
}

/// Something with a name and an identifier of its system.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Named {
    /// Identifier of the system.
    pub id: String,
    /// Name on screen.
    pub name: String,
}

/// Speakers, microphone and the volume of each app. Every call may take a moment.
pub trait Sound: Send + Sync {
    /// None when the volume cannot be changed from here.
    fn loudness(&self) -> Option<Loudness>;
    /// Changes the volume, from 0 to 1.
    fn set_level(&self, level: f64) -> Result<(), Refusal>;
    /// Silences the computer, or lets it sound again.
    fn mute(&self, on: bool) -> Result<(), Refusal>;
    /// None when there is no microphone.
    fn is_microphone_muted(&self) -> Option<bool>;
    /// Turns the microphone off for every app, or on again.
    fn mute_microphone(&self, on: bool) -> Result<(), Refusal>;
    /// Places where sound can come out.
    fn outputs(&self) -> Vec<Named>;
    /// Identifier of the one in use.
    fn output(&self) -> Option<String>;
    /// Plays through another output.
    fn use_output(&self, id: &str) -> Result<(), Refusal>;
    /// Apps making sound now.
    fn apps(&self) -> Vec<Named>;
    /// Changes how loud an app is, from 0 to 1.
    fn set_app_level(&self, id: &str, level: f64) -> Result<(), Refusal>;
}

/// Switches of the computer; none for the ones it does not have.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Switches {
    /// Whether the Wi-Fi is on.
    pub wifi: Option<bool>,
    /// Whether windows are dark.
    pub dark: Option<bool>,
}

/// Charge of the battery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    /// From 0 to 100.
    pub percent: u8,
    /// Whether it is plugged in.
    pub is_charging: bool,
}

/// The computer itself. Every call may take a moment.
pub trait Machine: Send + Sync {
    /// How the switches are now.
    fn switches(&self) -> Switches;
    /// Connects to wireless networks, or stops using them.
    fn set_wifi(&self, on: bool) -> Result<(), Refusal>;
    /// Switches between light and dark.
    fn set_look(&self, look: Appearance) -> Result<(), Refusal>;
    /// Opens the Bluetooth settings.
    fn open_bluetooth(&self) -> Result<(), Refusal>;
    /// Turns the screen off without sleeping.
    fn sleep_display(&self) -> Result<(), Refusal>;
    /// Opens the screenshot tool.
    fn screenshot(&self) -> Result<(), Refusal>;
    /// None when it has no battery.
    fn battery(&self) -> Option<Battery>;
    /// Runs a program with its words in the user's terminal. The words are never read as code.
    fn open_terminal(&self, words: &[String]) -> Result<(), Refusal>;
    /// Whether the app opens with the session.
    fn opens_at_login(&self) -> bool;
    /// Opens the app with the session, or stops doing it.
    fn set_opens_at_login(&self, on: bool) -> Result<(), Refusal>;
    /// Whether it can move the pointer one pixel, for chat apps to see the user.
    fn can_nudge(&self) -> bool;
    /// Moves the pointer one pixel and back.
    fn nudge(&self);
    /// Time since the last key or movement.
    fn seconds_since_input(&self) -> f64;
    /// Plays the sound of the system for news.
    fn chime(&self);
    /// Whether something fills the screen, such as a film or a game.
    fn is_covered(&self) -> bool;
    /// The window in use, to give the keyboard back later.
    fn front(&self) -> Option<u64>;
    /// Gives the keyboard back to a window, unless the user is already somewhere else.
    fn bring_front(&self, window: u64);
}

/// The speakers, for the voice of Kaleido.
pub trait Speaker: Send + Sync {
    /// Plays mono samples and returns when they end or are stopped.
    fn play(&self, samples: Vec<f32>, rate: u32) -> Result<(), Refusal>;
    /// Stops at once.
    fn stop(&self);
}

/// Installed and open applications. Every call may take a moment.
pub trait Apps: Send + Sync {
    /// Everything that can be opened.
    fn installed(&self) -> Vec<Named>;
    /// What is open now, once each.
    fn open(&self) -> Vec<Named>;
    /// Opens an installed app.
    fn launch(&self, id: &str) -> Result<(), Refusal>;
    /// Asks an open app to quit; it may offer to save first.
    fn quit(&self, id: &str) -> Result<(), Refusal>;
}

/// A text that someone copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copied {
    /// The whole text.
    pub text: String,
    /// Whether a password manager marked it as private.
    pub is_secret: bool,
}

/// The clipboard of the system.
pub trait Clipboard: Send + Sync {
    /// What is copied now.
    fn read(&self) -> Option<Copied>;
    /// Copies a text.
    fn write(&self, text: &str) -> Result<(), Refusal>;
    /// Whether it knows what password managers mark. Without it nothing may be remembered.
    fn knows_secrets(&self) -> bool;
}

/// The password store of the system. Every call may take a moment.
pub trait Secrets: Send + Sync {
    /// Reads a secret.
    fn read(&self, name: &str) -> Option<String>;
    /// Keeps a secret, replacing the one before.
    fn save(&self, name: &str, secret: &str) -> Result<(), Refusal>;
    /// Erases a secret.
    fn erase(&self, name: &str) -> Result<(), Refusal>;
}

/// Finds towns by name.
pub trait TownFinder: Send + Sync {
    /// Sends only the name the user wrote.
    fn find(&self, name: String) -> Pin<Box<dyn Future<Output = Result<Vec<Town>, Refusal>> + Send>>;
}

/// A file on its way.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Download {
    /// Name it will have; empty while nobody knows it.
    pub name: String,
    /// How much is here, from 0 to 1. None when nobody says how big it is.
    pub fraction: Option<f64>,
    /// How much is here, in words.
    pub size: String,
}

/// Files that browsers are downloading. Every call may take a moment.
pub trait Downloads: Send + Sync {
    /// What is on its way now.
    fn read(&self) -> Vec<Download>;
}

/// Everything outside the app.
#[derive(Clone)]
pub struct Adapters {
    /// Whatever plays.
    pub player: Arc<dyn Player>,
    /// Speakers and microphone.
    pub sound: Arc<dyn Sound>,
    /// The computer itself.
    pub machine: Arc<dyn Machine>,
    /// Applications.
    pub apps: Arc<dyn Apps>,
    /// Copied text.
    pub clipboard: Arc<dyn Clipboard>,
    /// Keys and permissions.
    pub secrets: Arc<dyn Secrets>,
    /// Towns by name.
    pub towns: Arc<dyn TownFinder>,
    /// Where the voice sounds.
    pub speaker: Arc<dyn Speaker>,
    /// Folder of the user, where agents keep their settings.
    pub home: PathBuf,
    /// What browsers are downloading.
    pub downloads: Arc<dyn Downloads>,
    /// True for invented data: nothing of the user is read and nothing is reached.
    pub pretends: bool,
}
