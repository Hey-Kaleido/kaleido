use crate::AppRole;
use serde::Deserialize;

/// Where a search happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchPlace {
    /// The default browser.
    Web,
    /// YouTube.
    YouTube,
    /// Maps.
    Maps,
    /// Files on this computer.
    Files,
}

/// How windows look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    /// Light windows.
    Light,
    /// Dark windows.
    Dark,
}

/// Something the operating system does on request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemTool {
    /// Open an app.
    OpenApp {
        /// Name as the user said it.
        name: String,
        /// Kind of app the name stands for, such as "my browser".
        role: Option<AppRole>,
    },
    /// Ask an app to quit; it may offer to save first.
    QuitApp {
        /// Name as the user said it.
        name: String,
        /// Kind of app the name stands for.
        role: Option<AppRole>,
    },
    /// Open a website.
    OpenSite {
        /// Address without a scheme.
        address: String,
    },
    /// Look something up.
    Search {
        /// Where to look.
        place: SearchPlace,
        /// What to look for.
        query: String,
    },
    /// Set the volume.
    SetVolume {
        /// From 0 to 100.
        percent: u8,
    },
    /// Turn the volume up or down.
    ChangeVolume {
        /// Points to add.
        points: i8,
    },
    /// Silence the computer, or let it sound again.
    Mute {
        /// True to silence.
        on: bool,
    },
    /// Turn the microphone off for every app, or on again.
    MuteMicrophone {
        /// True to turn it off.
        on: bool,
    },
    /// Switch between light and dark.
    SetAppearance {
        /// The new look.
        look: Appearance,
    },
    /// Connect to wireless networks, or stop using them.
    SetWifi {
        /// True to connect.
        on: bool,
    },
    /// Open the Bluetooth settings, where the user can switch it.
    OpenBluetooth,
    /// Turn the screen off without sleeping.
    SleepDisplay,
    /// Open the screenshot tool.
    Screenshot,
    /// Record the screen to a file, or finish.
    RecordScreen {
        /// True to start.
        on: bool,
    },
    /// Copy the text and codes in a window or screen the user points at.
    ReadScreen,
    /// Copy the color of a point the user picks.
    PickColor,
    /// Run an automation the user made.
    RunShortcut {
        /// Name as the user said it.
        name: String,
    },
    /// Save a note.
    CreateNote {
        /// The whole note.
        text: String,
    },
    /// Open a mail draft; sending it is up to the user.
    DraftMail {
        /// Body of the message.
        text: String,
    },
    /// Say how much battery is left.
    Battery,
    /// Say how much disk space is left.
    Storage,
    /// Say how busy the processor, the graphics and the memory are.
    Load,
}

impl SystemTool {
    /// Tools that save, close or run something of the user's wait for an explicit yes.
    pub fn needs_confirmation(&self) -> bool {
        matches!(self, Self::QuitApp { .. } | Self::RunShortcut { .. } | Self::CreateNote { .. })
    }
}
