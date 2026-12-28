//! Everything Kaleido can do, with a sentence to try it.
use crate::{palette, ui::Glyph};
use kaleido_domain::{Command, SystemTool};
use slint::Color;

/// Something to ask for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ability {
    /// Picture.
    pub glyph: Glyph,
    /// Color of the picture.
    pub tint: Color,
    /// What it is, in English.
    pub name: &'static str,
    /// A sentence that does it, in English.
    pub example: &'static str,
    /// False while no adapter of this app can do it.
    pub is_ready: bool,
}

const fn ability(glyph: Glyph, tint: Color, name: &'static str, example: &'static str, is_ready: bool) -> Ability {
    Ability { glyph, tint, name, example, is_ready }
}

/// In the order of the help.
pub const ABILITIES: [Ability; 29] = [
    ability(Glyph::Checklist, palette::EMBER, "Reminders", "Remind me tomorrow at 9 to pay the bill", false),
    ability(Glyph::Day, palette::SKY, "Events", "Schedule a meeting with Ana on Monday at 4", false),
    ability(Glyph::Timer, palette::SUN, "Focus timer", "Set a timer for 25 minutes", true),
    ability(Glyph::Note, palette::SUN, "Notes", "Note ideas for the new logo", false),
    ability(Glyph::CloudSun, palette::SKY, "Weather", "Will it rain tomorrow?", true),
    ability(Glyph::Window, palette::SKY, "Open and close apps", "Open Calendar", true),
    ability(Glyph::Search, palette::SKY, "Search the web, YouTube or Maps", "Search for focus music on YouTube", true),
    ability(Glyph::Branch, palette::MINT, "Several things at once", "Open Calendar and set a timer for 25 minutes", true),
    ability(Glyph::Browser, palette::SKY, "Tabs of your browser", "Open a new tab in Chrome", false),
    ability(Glyph::Shuffle, palette::BLUSH, "Spotify and Apple Music", "Shuffle the music on Spotify", true),
    ability(Glyph::FileSearch, palette::EMBER, "Find files", "Find the file budget", true),
    ability(Glyph::Copy, palette::MINT, "Work with copied text", "Summarize what I copied", true),
    ability(Glyph::Clipboard, palette::MINT, "What you copied lately", "What did I copy?", true),
    ability(Glyph::MicrophoneOff, palette::BLUSH, "Microphone and Discord calls", "Mute my microphone", true),
    ability(Glyph::Stack, palette::BLUSH, "Run your Shortcuts", "Run the shortcut Good Night", false),
    ability(Glyph::Percent, palette::MINT, "Calculate and convert", "What is 15% of 340", true),
    ability(Glyph::Speaker, palette::BLUSH, "Volume and music", "Set the volume to 30", true),
    ability(Glyph::Contrast, palette::WHITE, "Dark mode, screen and screenshots", "Turn on dark mode", true),
    ability(Glyph::Record, palette::EMBER, "Record the screen, or use OBS", "Record the screen", false),
    ability(Glyph::Scan, palette::SKY, "Copy text, QR codes and colors from the screen", "Copy the text on my screen", false),
    ability(Glyph::Lyrics, palette::BLUSH, "Words of the song", "Show the lyrics", true),
    ability(Glyph::Mixer, palette::BLUSH, "Volume of each app", "Open the volume mixer", true),
    ability(Glyph::Chat, palette::EMBER, "Chat of your Twitch stream", "Show the Twitch chat", true),
    ability(Glyph::Wifi, palette::SKY, "Quick controls and Wi-Fi", "Turn off the Wi-Fi", true),
    ability(Glyph::Display, palette::BLUSH, "Widgets and wallpaper", "Add the clock widget", false),
    ability(Glyph::Palette, palette::SKY, "Color of the island", "Use the ocean theme", true),
    ability(Glyph::Mail, palette::SKY, "Mail drafts", "Write an email saying I am running late", true),
    ability(Glyph::Sun, palette::SUN, "Keep the computer awake", "Keep my computer awake for 2 hours", true),
    ability(Glyph::Drive, palette::WHITE, "Battery, storage, processor and memory", "How much free space do I have", true),
];

/// The ability a request belongs to.
pub fn ability_of(command: &Command) -> Ability {
    let glyph = match command {
        Command::CreateReminder { .. } => Glyph::Checklist,
        Command::CreateEvent { .. } | Command::ShowDay => Glyph::Day,
        Command::StartTimer { .. } | Command::StopTimer => Glyph::Timer,
        Command::ShowWeather => Glyph::CloudSun,
        Command::StartAwake { .. } | Command::StopAwake => Glyph::Sun,
        Command::PlayMusic { .. } => Glyph::Shuffle,
        Command::Browser { .. } => Glyph::Browser,
        Command::Call { .. } => Glyph::MicrophoneOff,
        Command::Studio { .. } => Glyph::Record,
        Command::ShowLyrics => Glyph::Lyrics,
        Command::SetAppVolume { .. } | Command::ShowMixer => Glyph::Mixer,
        Command::ShowChat { .. } => Glyph::Chat,
        Command::SetTheme { .. } => Glyph::Palette,
        Command::SetWidget { .. } | Command::ShowDesktop => Glyph::Display,
        Command::ShowControls => Glyph::Wifi,
        Command::ShowClips => Glyph::Clipboard,
        Command::System { tool } => glyph_of(tool),
        _ => Glyph::Speaker,
    };
    ABILITIES.into_iter().find(|ability| ability.glyph == glyph).unwrap_or(ABILITIES[0])
}

fn glyph_of(tool: &SystemTool) -> Glyph {
    match tool {
        SystemTool::MuteMicrophone { .. } => Glyph::MicrophoneOff,
        SystemTool::RecordScreen { .. } => Glyph::Record,
        SystemTool::SetWifi { .. } | SystemTool::OpenBluetooth => Glyph::Wifi,
        SystemTool::OpenApp { .. } | SystemTool::QuitApp { .. } => Glyph::Window,
        SystemTool::Search { .. } | SystemTool::OpenSite { .. } => Glyph::Search,
        SystemTool::SetAppearance { .. } | SystemTool::SleepDisplay | SystemTool::Screenshot => Glyph::Contrast,
        SystemTool::ReadScreen | SystemTool::PickColor => Glyph::Scan,
        SystemTool::RunShortcut { .. } => Glyph::Stack,
        SystemTool::CreateNote { .. } => Glyph::Note,
        SystemTool::DraftMail { .. } => Glyph::Mail,
        SystemTool::Battery | SystemTool::Storage | SystemTool::Load => Glyph::Drive,
        SystemTool::SetVolume { .. } | SystemTool::ChangeVolume { .. } | SystemTool::Mute { .. } => Glyph::Speaker,
    }
}
