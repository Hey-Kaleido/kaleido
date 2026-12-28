//! Which app the user means.
use serde::Deserialize;

const MOST_CHOICES: usize = 5;
const SHORTEST_BEGINNING: usize = 2;
const SHORTEST_FRAGMENT: usize = 3;

type Test<'a> = &'a dyn Fn(&[String]) -> bool;

/// A kind of app the user can name instead of the app itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppRole {
    /// Where events are.
    Calendar,
    /// Opens websites.
    Browser,
    /// Reads mail.
    Mail,
    /// Plays music.
    Music,
    /// Keeps notes.
    Notes,
    /// Runs commands.
    Terminal,
    /// Shows files and folders.
    Files,
    /// Text messages.
    Messages,
    /// Maps and routes.
    Maps,
    /// Photo library.
    Photos,
    /// To-do lists.
    Reminders,
    /// Adds numbers.
    Calculator,
    /// The computer's own settings.
    SystemSettings,
    /// Where apps are installed from.
    Store,
}

/// What a name refers to among the installed apps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppMatch {
    /// One app, by its position in the list.
    App {
        /// Position in the list.
        index: u32,
    },
    /// Whatever app the user has chosen in the system for this.
    Default {
        /// What the app is for.
        role: AppRole,
    },
    /// Several fit; the user must choose.
    Several {
        /// Positions in the list.
        indexes: Vec<u32>,
    },
    /// Nothing fits.
    Nothing,
}

/// Finds an app. An exact name wins, then a kind of app, then whole words, beginnings of words and fragments.
/// Each app comes with every name it goes by.
pub fn match_app(wanted: &str, role: Option<AppRole>, apps: &[Vec<String>]) -> AppMatch {
    let wanted = words(wanted);
    let packed = wanted.concat();
    if packed.is_empty() {
        return role.map_or(AppMatch::Nothing, |role| AppMatch::Default { role });
    }
    let fitting = |test: Test| -> Vec<u32> {
        let fits = |names: &Vec<String>| names.iter().any(|name| test(&words(name)));
        apps.iter().enumerate().filter(|(_, names)| fits(names)).map(|(index, _)| index as u32).collect()
    };
    // The same app may be listed twice, so the first exact name is enough.
    if let Some(index) = fitting(&|name| name.concat() == packed).first() {
        return AppMatch::App { index: *index };
    }
    if let Some(role) = role {
        return AppMatch::Default { role };
    }
    let tests: [Test; 3] = [
        &|name| name.windows(wanted.len()).any(|part| part == wanted),
        &|name| packed.len() >= SHORTEST_BEGINNING && (0..name.len()).any(|start| name[start..].concat().starts_with(&packed)),
        &|name| packed.len() >= SHORTEST_FRAGMENT && name.concat().contains(&packed),
    ];
    for test in tests {
        match fitting(test).as_slice() {
            [] => {}
            [index] => return AppMatch::App { index: *index },
            many => return AppMatch::Several { indexes: many.iter().copied().take(MOST_CHOICES).collect() },
        }
    }
    AppMatch::Nothing
}

fn words(name: &str) -> Vec<String> {
    name.split(|letter: char| !letter.is_alphanumeric() && !('\u{300}'..='\u{36f}').contains(&letter))
        .map(crate::parser::fold)
        .filter(|word| !word.is_empty())
        .collect()
}
