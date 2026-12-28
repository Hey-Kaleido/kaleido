//! Requests about the web browser, in every language at once.
use super::lexicon::{Phrases, lexicon};
use super::tools::after;
use super::{Token, joined, written};
use crate::{Browser, BrowserAction, Command, SearchPlace, SystemTool};

/// Reads "close the tab" or "new tab in Chrome".
pub(super) fn interpret(tokens: &[Token]) -> Option<Command> {
    let say = &lexicon().requests;
    let (tokens, browser) = split(tokens).map_or((tokens, None), |(rest, browser)| (rest, Some(browser)));
    if let Some(name) = after(tokens, &say.find_tab).filter(|name| !name.is_empty()) {
        return Some(Command::Browser { action: BrowserAction::FindTab { name: written(&name) }, browser });
    }
    let text = joined(tokens);
    let options = [
        (&say.new_tab, BrowserAction::NewTab), (&say.private_window, BrowserAction::PrivateWindow), (&say.close_tab, BrowserAction::CloseTab),
        (&say.reload, BrowserAction::Reload), (&say.page_back, BrowserAction::Back), (&say.page_forward, BrowserAction::Forward),
        (&say.copy_address, BrowserAction::CopyAddress),
    ];
    // Longer sentences are about something else, such as a reminder.
    let is_said = |phrases: &Phrases| tokens.len() <= 8 && phrases.start(&norms(tokens)).is_some() || phrases.has(&text);
    options.into_iter().find(|(phrases, _)| is_said(phrases)).map(|(_, action)| Command::Browser { action, browser })
}

/// Takes "in Chrome" off the end.
pub(super) fn split(tokens: &[Token]) -> Option<(&[Token], Browser)> {
    let words = norms(tokens);
    Browser::NAMES.iter().find_map(|(name, browser)| {
        let start = words.len().checked_sub(name.split(' ').count() + 1).filter(|start| *start > 0)?;
        let is_link = lexicon().requests.browser_link.has(words[start]);
        (is_link && words[start + 1..].join(" ") == *name).then(|| (&tokens[..start], *browser))
    })
}

/// The same request inside a browser, when a browser can do it.
pub(crate) fn inside(command: Command, browser: Browser) -> Command {
    let action = match command {
        Command::System { tool: SystemTool::OpenSite { address } } => BrowserAction::Open { address },
        Command::System { tool: SystemTool::Search { place: SearchPlace::Web, query } } => BrowserAction::Search { query },
        Command::Browser { action, browser: None } => action,
        other => return other,
    };
    Command::Browser { action, browser: Some(browser) }
}

fn norms(tokens: &[Token]) -> Vec<&str> {
    tokens.iter().map(|token| token.norm.as_str()).collect()
}
