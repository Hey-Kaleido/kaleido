//! Several requests in one sentence: "open Spotify and play music".
use super::lexicon::lexicon;
use super::{browser::inside, fold, interpret};
use crate::{Browser, Command, MusicService, SystemTool};
use jiff::ZonedDateTime;

/// More than this in one breath is a mistake.
pub(crate) const MOST_STEPS: usize = 5;

/// One request and the words that asked for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// What to do.
    pub command: Command,
    /// The user's words.
    pub words: String,
}

/// Splits a sentence only where both sides are requests on their own, so "bread and milk" stays whole.
pub fn interpret_steps(input: &str, now: &ZonedDateTime) -> Vec<Step> {
    let whole = || vec![Step { command: interpret(input, now), words: input.trim().into() }];
    let mut steps: Vec<Step> = Vec::new();
    let (mut start, mut end) = (0, 0);
    for (next, stop) in pieces(input) {
        let words = &input[next..stop];
        let command = interpret(words, now);
        if steps.is_empty() && end == 0 {
            (start, end) = (next, stop);
            steps.push(Step { command, words: words.into() });
            continue;
        }
        let Some(last) = steps.last_mut() else { continue };
        if can_follow(&last.command) && stands_alone(&command) {
            (start, end) = (next, stop);
            steps.push(Step { command, words: words.into() });
        } else {
            end = stop;
            *last = Step { command: interpret(&input[start..end], now), words: input[start..end].into() };
        }
    }
    let is_plan = (2..=MOST_STEPS).contains(&steps.len()) && steps.iter().all(|step| stands_alone(&step.command));
    if !is_plan {
        return whole();
    }
    let commands = in_context(steps.iter().map(|step| step.command.clone()).collect());
    steps.into_iter().zip(commands).map(|(step, command)| Step { command, ..step }).collect()
}

/// After "open Spotify", "play music" is about Spotify.
pub(crate) fn in_context(commands: Vec<Command>) -> Vec<Command> {
    let (mut player, mut browser) = (None, None);
    let place = |command| {
        let command = match (command, player, browser) {
            (Command::Music { action, service: None }, Some(_), _) => Command::Music { action, service: player },
            (Command::PlayMusic { query, service: None }, Some(_), _) => Command::PlayMusic { query, service: player },
            (command, _, Some(browser)) => inside(command, browser),
            (command, ..) => command,
        };
        match &command {
            Command::System { tool: SystemTool::OpenApp { name, .. } } => match fold(name).as_str() {
                "spotify" => player = Some(MusicService::Spotify),
                "apple music" => player = Some(MusicService::AppleMusic),
                name => browser = Browser::named(name).or(browser),
            },
            Command::Browser { browser: Some(named), .. } => browser = Some(*named),
            _ => {}
        }
        command
    };
    commands.into_iter().map(place).collect()
}

/// A title takes everything after it, so nothing follows one.
fn can_follow(command: &Command) -> bool {
    stands_alone(command) && !has_title(command)
}

pub(super) fn has_title(command: &Command) -> bool {
    matches!(
        command,
        Command::CreateReminder { .. } | Command::CreateEvent { .. } | Command::System { tool: SystemTool::CreateNote { .. } | SystemTool::DraftMail { .. } }
    )
}

fn stands_alone(command: &Command) -> bool {
    !matches!(command, Command::Unknown | Command::Incomplete { .. } | Command::Help | Command::AskAboutClipboard | Command::Show { .. })
}

/// Where each piece between "and", "then" or a comma starts and ends.
pub(super) fn pieces(input: &str) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = Vec::new();
    let mut is_open = false;
    let mut at = 0;
    for word in input.split_whitespace() {
        let start = at + input[at..].find(word).unwrap_or_default();
        at = start + word.len();
        if lexicon().requests.then.has(&fold(word.trim_end_matches([',', ';', '.']))) {
            is_open = false;
            continue;
        }
        let kept = word.trim_end_matches([',', ';']);
        let end = start + kept.len();
        match found.last_mut().filter(|_| is_open) {
            Some(piece) => piece.1 = end,
            None => found.push((start, end)),
        }
        is_open = kept.len() == word.len();
    }
    found
}
