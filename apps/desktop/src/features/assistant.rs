//! What a request needs from this computer, and how it reads before a yes.
use super::ability_of;
use crate::{calendar::Calendar, palette, ui::Glyph, words::Words};
use jiff::tz::TimeZone;
use kaleido_domain::{BrowserAction, Command, Repeat, SearchPlace, SystemTool};
use slint::Color;

/// What is said when no adapter can do something.
pub const NOT_YET: &str = "Kaleido cannot do that on this computer yet.";
const WORKDAYS: [u8; 5] = [1, 2, 3, 4, 5];

/// Request waiting for a yes.
#[derive(Debug, Clone, PartialEq)]
pub struct Proposal {
    /// What will be saved or done.
    pub title: String,
    /// When, or what happens.
    pub detail: String,
    /// Words of the button that accepts it.
    pub action: String,
    /// Picture.
    pub glyph: Glyph,
    /// Color behind the picture.
    pub tint: Color,
}

/// Whether something that asks for a yes can then be done here. Nobody should accept what will fail.
pub fn can_do(command: &Command) -> bool {
    matches!(command, Command::Studio { .. } | Command::System { tool: SystemTool::QuitApp { .. } })
}

/// The page that carries out a command, if a page does.
pub fn address(command: &Command) -> Option<String> {
    match command {
        Command::Browser { action: BrowserAction::Open { address }, .. } | Command::System { tool: SystemTool::OpenSite { address } } => Some(format!("https://{}", address.trim_start_matches("https://"))),
        Command::Browser { action: BrowserAction::Search { query }, .. } | Command::System { tool: SystemTool::Search { place: SearchPlace::Web, query } } => {
            Some(format!("https://www.google.com/search?q={}", escaped(query)))
        }
        Command::System { tool: SystemTool::Search { place: SearchPlace::YouTube, query } } => Some(format!("https://www.youtube.com/results?search_query={}", escaped(query))),
        Command::System { tool: SystemTool::Search { place: SearchPlace::Maps, query } } => Some(format!("https://www.google.com/maps/search/{}", escaped(query))),
        Command::System { tool: SystemTool::DraftMail { text } } => Some(format!("mailto:?body={}", escaped(text))),
        _ => None,
    }
}

/// Text that is safe inside an address.
pub fn escaped(text: &str) -> String {
    text.bytes().map(|byte| if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") }).collect()
}

/// How a request reads before the user accepts it.
pub fn proposal(command: &Command, words: &Words, calendar: &Calendar) -> Proposal {
    let day = |at: jiff::Timestamp| calendar.day(at.to_zoned_datetime(TimeZone::system()).date());
    let again = |repeats: &Option<Repeat>| repeats.as_ref().map(|repeats| format!(" · {}", rhythm(repeats, words, calendar))).unwrap_or_default();
    let detail = match command {
        Command::CreateReminder { when: Some(when), repeats, .. } if when.has_time => format!("{}, {}{}", day(when.at), calendar.clock(when.at), again(repeats)),
        Command::CreateReminder { when: Some(when), repeats, .. } => day(when.at) + &again(repeats),
        Command::CreateReminder { .. } => words.say("No date"),
        Command::CreateEvent { start, end, repeats, .. } => format!("{}, {}{}", day(*start), calendar.span(*start, *end), again(repeats)),
        Command::System { tool: SystemTool::QuitApp { .. } } => words.say("The app may ask you to save first"),
        Command::Browser { action: BrowserAction::CloseTab, .. } => words.say("What you wrote in it may be lost"),
        Command::System { tool: SystemTool::Search { query: about, .. } | SystemTool::OpenApp { name: about, .. } } => about.clone(),
        _ => words.say("Is this what you want?"),
    };
    let title = match command {
        Command::CreateReminder { title, .. } | Command::CreateEvent { title, .. } => title.clone(),
        Command::System { tool: SystemTool::CreateNote { text: title } | SystemTool::QuitApp { name: title, .. } | SystemTool::RunShortcut { name: title } } => title.clone(),
        Command::Browser { action: BrowserAction::CloseTab, .. } => words.say("Close this tab?"),
        _ => words.say(ability_of(command).name),
    };
    let (glyph, tint, action) = match command {
        Command::CreateEvent { .. } => (Glyph::Day, palette::RED, "Add Event"),
        Command::System { tool: SystemTool::QuitApp { .. } } => (Glyph::Window, palette::GRAPHITE, "Quit App"),
        Command::Browser { .. } => (Glyph::Browser, palette::GRAPHITE, "Close Tab"),
        Command::Studio { .. } => (Glyph::Broadcast, palette::EMBER, "Run"),
        Command::CreateReminder { .. } | Command::System { tool: SystemTool::CreateNote { .. } } => (Glyph::Checklist, palette::BLUE, "Save"),
        _ => (Glyph::Window, palette::GRAPHITE, "Run"),
    };
    Proposal { title, detail, action: words.say(action), glyph, tint }
}

fn rhythm(repeats: &Repeat, words: &Words, calendar: &Calendar) -> String {
    match repeats {
        Repeat::Daily => words.say("Every day"),
        Repeat::Days { days } if *days == WORKDAYS => words.say("Monday to Friday"),
        Repeat::Days { days } => days.iter().map(|day| calendar.weekday(weekday(*day))).collect::<Vec<_>>().join(", "),
        Repeat::Weekly => words.say("Every week"),
        Repeat::Monthly => words.say("Every month"),
    }
}

/// Any date that falls on a day of the week, from Monday, 1, to Sunday, 7.
pub fn weekday(day: u8) -> jiff::civil::Date {
    jiff::civil::date(2024, 1, day.clamp(1, 7) as i8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaleido_domain::{StudioAction, interpret};

    fn asked(sentence: &str) -> Command {
        interpret(sentence, &jiff::ZonedDateTime::now())
    }

    #[test]
    fn a_search_becomes_one_escaped_address() {
        assert_eq!(address(&asked("search for café tacvba on YouTube")).unwrap(), "https://www.youtube.com/results?search_query=caf%C3%A9%20tacvba");
        assert_eq!(address(&asked("set a timer for 25 minutes")), None);
    }

    #[test]
    fn what_cannot_be_saved_is_not_offered() {
        assert!(!can_do(&asked("remind me to buy bread tomorrow at 9")));
        assert!(can_do(&Command::Studio { action: StudioAction::StartStream }));
    }

    #[test]
    fn a_proposal_says_what_and_when() {
        let proposal = proposal(&asked("remind me to buy bread tomorrow at 9"), &Words::new("en"), &Calendar::new("en-US"));
        assert!(proposal.title.eq_ignore_ascii_case("buy bread") && proposal.detail.contains("9:00"));
        assert_eq!(proposal.action, "Save");
    }
}
