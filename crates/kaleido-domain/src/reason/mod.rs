//! From loose words to a command. A model on this computer reasons about the result the user expects; then the evidence
//! in the sentence confirms it or not. The model only fills forms: nothing it writes is carried out as it comes.
mod bank;
mod build;
mod menu;

use crate::{BrowserAction, Command, Step, SystemTool, parser::{evidence, steps::in_context}};
use jiff::ZonedDateTime;

const EXAMPLES: usize = 12;
const MOST_OPTIONS: u32 = 3;
/// A tool that does nothing by itself: the user wants an answer.
const ANSWER: &str = "answer";

/// What an answer in a form may be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Accepts {
    /// Free words.
    Words,
    /// Exactly one of these.
    OneOf {
        /// What can be chosen.
        options: Vec<String>,
    },
    /// Between one and `most` of these.
    SomeOf {
        /// What can be chosen.
        options: Vec<String>,
        /// How many at most.
        most: u32,
    },
}

/// One question of a form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// Its name.
    pub name: String,
    /// What to write in it.
    pub about: String,
    /// What it takes.
    pub accepts: Accepts,
}

/// Something for a model to fill in, field by field and in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Questionnaire {
    /// Who the model is and what it knows.
    pub instructions: String,
    /// What it is asked now.
    pub question: String,
    /// What it must write.
    pub fields: Vec<Field>,
}

/// What to do with a request once it was thought over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Do this, in order.
    Act {
        /// Each command with the words that asked for it.
        steps: Vec<Step>,
    },
    /// Probably this, but the evidence points elsewhere: ask first.
    Doubt {
        /// Each command with the words that asked for it.
        steps: Vec<Step>,
    },
    /// The user wants an answer, or something Kaleido cannot do.
    Answer,
}

/// A tool chosen for a request, before its values are read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    way: &'static str,
    literal: Option<Command>,
    is_doubtful: bool,
}

/// The separate requests in a sentence, in the user's words.
pub fn requests(sentence: &str, now: &ZonedDateTime) -> Vec<String> {
    evidence::requests(sentence, now)
}

/// First question: which result does the user expect?
pub fn choice_form(request: &str) -> Questionnaire {
    let options: Vec<_> = menu::MENU.iter().map(|way| way.id.to_owned()).collect();
    let menu: Vec<_> = menu::MENU.iter().map(|way| format!("{}: {}", way.id, way.purpose)).collect();
    let mut examples: Vec<_> = bank::closest(request, EXAMPLES).into_iter().map(|(say, way)| format!("\"{say}\" -> {way}")).collect();
    // A small model gives more weight to what it read last.
    examples.reverse();
    let field = |name: &str, about: &str, accepts| Field { name: name.into(), about: about.into(), accepts };
    Questionnaire {
        instructions: format!(
            "You decide what an assistant on the user's computer does. People speak loosely and in any language: find the result they expect, compare the tools, and choose the one that gives it.\nTools:\n{}",
            menu.join("\n")
        ),
        question: format!("Similar requests and their tools:\n{}\n\nThe user says: \"{request}\"", examples.join("\n")),
        fields: vec![
            field("wants", "The result the user expects, not the words used", Accepts::Words),
            field("options", "Tools that could give that result", Accepts::SomeOf { options: options.clone(), most: MOST_OPTIONS }),
            field("best", "The option that gives exactly that result", Accepts::OneOf { options }),
        ],
    }
}

/// Weighs the model's choice against the closest known request and the literal reading. The model wins unless both disagree with it.
pub fn deliberate(request: &str, answers: &[String], now: &ZonedDateTime) -> Option<Choice> {
    let [_, _, best] = answers else { return None };
    let model = menu::find(best)?.id;
    let nearest = bank::closest(request, 1).first().map(|(_, way)| *way);
    let literal = evidence::literal(request, now);
    let read = literal.as_ref().and_then(way_of);
    let way = if read.is_some() && nearest == read { read? } else { model };
    let is_doubtful = way != ANSWER && way == model && nearest != Some(model) && read.is_some_and(|read| read != model);
    Some(Choice { way, literal: literal.filter(|_| read == Some(way)), is_doubtful })
}

impl Choice {
    /// Whether the user wants an answer and not an action.
    pub fn is_answer(&self) -> bool {
        self.way == ANSWER
    }

    /// Whether the evidence points elsewhere, or the command is only the sentence repeated: "I am bored" is not a song.
    pub fn is_doubtful(&self, request: &str, command: &Command) -> bool {
        let is_echo = matches!(command, Command::PlayMusic { query, .. } if evidence::plain(query) == evidence::plain(request));
        self.is_doubtful || is_echo
    }

    /// Second question: what does the tool need? None when the sentence already says it.
    pub fn values_form(&self, request: &str) -> Option<Questionnaire> {
        let way = menu::find(self.way).filter(|way| !way.params.is_empty() && self.certain().is_none())?;
        let field = |param: &menu::Param| Field {
            name: param.name.into(),
            about: param.about.into(),
            accepts: if param.options.is_empty() { Accepts::Words } else { Accepts::OneOf { options: param.options.iter().map(|option| (*option).to_owned()).collect() } },
        };
        Some(Questionnaire {
            instructions: format!(
                "Read the values for {} ({}) in what the user said. Copy the user's own words and language; keep words that describe style or mood. Write none for what was not said. Never guess.",
                way.id, way.purpose
            ),
            question: format!("User: {request}"),
            fields: way.params.iter().map(field).collect(),
        })
    }

    /// The command, with only what the user said. None when a value was made up.
    pub fn command(&self, request: &str, values: &[String], now: &ZonedDateTime) -> Option<Command> {
        self.certain().cloned().or_else(|| build::command(self.way, request, values, now))
    }

    /// The literal reading already has every value. It misses the minutes of "a timer of 15", which are read again.
    fn certain(&self) -> Option<&Command> {
        self.literal.as_ref().filter(|command| self.way != "start_timer" && !evidence::is_roundabout(command))
    }
}

/// Puts the steps together, so "open Spotify and play jazz" plays it there.
pub fn verdict(steps: Vec<Step>, is_doubtful: bool) -> Verdict {
    let commands = in_context(steps.iter().map(|step| step.command.clone()).collect());
    let steps: Vec<_> = steps.into_iter().zip(commands).map(|(step, command)| Step { command, ..step }).collect();
    match (steps.is_empty(), is_doubtful) {
        (true, _) => Verdict::Answer,
        (false, true) => Verdict::Doubt { steps },
        (false, false) => Verdict::Act { steps },
    }
}

/// The entry of the menu that a command belongs to. None for what is only read word for word.
fn way_of(command: &Command) -> Option<&'static str> {
    Some(match command {
        Command::CreateReminder { .. } => "reminder",
        Command::CreateEvent { .. } => "calendar_event",
        Command::StartAwake { .. } => "keep_awake",
        Command::StopAwake => "let_sleep",
        Command::StartTimer { .. } => "start_timer",
        Command::StopTimer => "stop_timer",
        Command::Music { .. } => "control_music",
        Command::NameSong => "name_song",
        Command::PlayMusic { .. } => "play_music",
        Command::Call { .. } => "voice_call",
        Command::Studio { .. } | Command::ShowChat { .. } => "stream",
        Command::ShowLyrics => "lyrics",
        Command::SetAppVolume { .. } | Command::ShowMixer => "app_sound",
        Command::SetTheme { .. } => "island_color",
        Command::SetWidget { .. } | Command::ShowDesktop => "widget",
        Command::ShowClips => "copied_before",
        Command::Count { .. } => "count_numbers",
        Command::ShowDay => "show_day",
        Command::ShowWeather => "weather",
        Command::Show { .. } => ANSWER,
        Command::Browser { action, .. } => match action {
            BrowserAction::Open { .. } => "open_website",
            BrowserAction::Search { .. } => "search",
            BrowserAction::FindTab { .. } => "go_to_tab",
            _ => "browser_tab",
        },
        Command::System { tool } => match tool {
            SystemTool::OpenApp { .. } => "open_app",
            SystemTool::QuitApp { .. } => "close_app",
            SystemTool::OpenSite { .. } => "open_website",
            SystemTool::Search { .. } => "search",
            SystemTool::SetVolume { .. } | SystemTool::ChangeVolume { .. } | SystemTool::Mute { .. } => "change_sound",
            SystemTool::MuteMicrophone { .. } => "microphone",
            SystemTool::SetAppearance { .. } => "dark_or_light",
            SystemTool::SetWifi { .. } => "wifi",
            SystemTool::OpenBluetooth => "bluetooth",
            SystemTool::SleepDisplay => "screen_off",
            SystemTool::Screenshot => "screenshot",
            SystemTool::RecordScreen { .. } => "record_screen",
            SystemTool::ReadScreen | SystemTool::PickColor => "copy_from_screen",
            SystemTool::RunShortcut { .. } => "run_shortcut",
            SystemTool::CreateNote { .. } => "write_note",
            SystemTool::DraftMail { .. } => "write_mail",
            SystemTool::Battery => "battery",
            SystemTool::Storage => "disk_space",
            SystemTool::Load => "computer_load",
        },
        Command::ShowControls | Command::AskAboutClipboard | Command::Help | Command::Incomplete { .. } | Command::Unknown => return None,
    })
}
