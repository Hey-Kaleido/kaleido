//! What people call each kind of app, in every language at once.
use super::{joined, lexicon::lexicon, tokenize};
use crate::AppRole;

/// The kind of app a name stands for; none when it is the name of an app.
pub(crate) fn role(name: &str) -> Option<AppRole> {
    let (roles, around) = (&lexicon().roles, &lexicon().around_apps);
    let words = tokenize(name);
    let start = words.iter().position(|word| !around.has(&word.norm))?;
    let end = words.iter().rposition(|word| !around.has(&word.norm))? + 1;
    roles.exact(&joined(&words)).or_else(|| roles.exact(&joined(&words[start..end])))
}
