//! Texts of the interface, in the language of the computer. The English text is the key.
use kaleido_application::Outcome;
use icu::{locale::Locale, plurals::{PluralCategory, PluralRules}};
use serde_json::Value;

include!(concat!(env!("OUT_DIR"), "/languages.rs"));

/// What the user can choose, with the name each language gives itself.
pub const NAMES: [(&str, &str); 13] = [
    ("de", "Deutsch"), ("en", "English"), ("es", "Español"), ("fr", "Français"), ("it", "Italiano"), ("ja", "日本語"), ("ko", "한국어"),
    ("nl", "Nederlands"), ("pl", "Polski"), ("pt", "Português"), ("ru", "Русский"), ("tr", "Türkçe"), ("zh-Hans", "中文"),
];

/// Translates the interface.
pub struct Words {
    texts: Value,
    code: &'static str,
    plurals: Option<PluralRules>,
}

impl Words {
    /// Takes the language of a locale such as `es-MX`; English when there is no translation.
    pub fn new(locale: &str) -> Self {
        let language = locale.split(['-', '_']).next().unwrap_or_default().to_lowercase();
        let (code, json) = LANGUAGES.iter().find(|(code, _)| code.split('-').next() == Some(language.as_str())).unwrap_or(&("en", "{}"));
        let rules = code.parse::<Locale>().ok().and_then(|locale| PluralRules::try_new_cardinal((&locale).into()).ok());
        Self { texts: serde_json::from_str(json).unwrap_or(Value::Null), code, plurals: rules }
    }

    /// Code of the language in use, such as `zh-Hans`.
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// The translation of a text that changes with a number.
    pub fn count(&self, english: &str, number: usize) -> String {
        let form = self.plurals.as_ref().map_or(PluralCategory::Other, |rules| rules.category_for(number));
        let name = match form {
            PluralCategory::Zero => "zero",
            PluralCategory::One => "one",
            PluralCategory::Two => "two",
            PluralCategory::Few => "few",
            PluralCategory::Many => "many",
            PluralCategory::Other => "other",
        };
        let forms = self.texts.get(english);
        let text = forms.and_then(|forms| forms.get(name).or_else(|| forms.get("other"))).and_then(Value::as_str);
        filled(text.map_or_else(|| self.say(english), str::to_owned), &[&number.to_string()])
    }

    /// The translation of a text without gaps.
    pub fn say(&self, english: &str) -> String {
        self.texts.get(english).and_then(Value::as_str).unwrap_or(english).into()
    }

    /// The translation of a text with gaps, filled in order.
    pub fn fill(&self, english: &str, values: &[&str]) -> String {
        filled(self.say(english), values)
    }

    /// How a request ended.
    pub fn outcome(&self, outcome: &Outcome) -> String {
        match outcome {
            Outcome::Quiet | Outcome::Files { .. } | Outcome::Choices { .. } => String::new(),
            Outcome::Done => self.say("Done."),
            Outcome::ReminderSaved => self.say("Reminder saved."),
            Outcome::EventAdded => self.say("Event added to your calendar."),
            Outcome::NoteSaved => self.say("Note saved."),
            Outcome::StaysAwake => self.say("Your computer will stay awake."),
            Outcome::AwakeEnded => self.say("Your computer can sleep"),
            Outcome::TimerSet { minutes } => self.fill("Timer set for %u min.", &[&minutes.to_string()]),
            Outcome::TimerCancelled => self.say("Timer cancelled."),
            Outcome::DayShown => self.say("Here is your day."),
            Outcome::Microphone { is_on: true } => self.say("Your microphone is on."),
            Outcome::Microphone { is_on: false } => self.say("Your microphone is off."),
            Outcome::Copied { is_answer: true, .. } => self.say("Copied."),
            Outcome::Copied { text, .. } => self.fill("%@ copied.", &[text]),
            Outcome::Told { text } | Outcome::Problem { text } => text.clone(),
            Outcome::NotFound { name } => self.fill("I could not find “%@”.", &[name]),
            Outcome::NoFiles => self.say("No file has that name."),
            Outcome::NoText => self.say("There is no text there."),
            Outcome::NothingCopied => self.say("There is no copied text."),
            Outcome::CopiedTooLong => self.say("The copied text is too long."),
            Outcome::NothingHeard => self.say("I did not hear anything."),
            Outcome::KeepsQuiet => self.say("I stay quiet while you are in a meeting or the sound is off."),
            Outcome::NeedsTime => self.say("At what time? Add it and press Return again."),
            Outcome::NeedsTitle => self.say("What is it about? Add it and press Return again."),
        }
    }
}

/// Replaces each gap by its value, read once so a value never opens another gap.
fn filled(text: String, values: &[&str]) -> String {
    let (mut result, mut rest, mut next) = (String::new(), text.as_str(), 0);
    while let Some(at) = rest.find('%') {
        result.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        if let Some(after) = rest.strip_prefix('%') {
            result.push('%');
            rest = after;
            continue;
        }
        let (place, after) = match rest.split_once('$') {
            Some((digits, after)) if digits.len() == 1 && digits.as_bytes()[0].is_ascii_digit() => (digits.parse::<usize>().ok(), after),
            _ => (None, rest),
        };
        match ["@", "lld", "u"].iter().find_map(|mark| after.strip_prefix(mark)) {
            Some(after) => {
                next += 1;
                result.push_str(values.get(place.unwrap_or(next) - 1).unwrap_or(&""));
                rest = after;
            }
            None => result.push('%'),
        }
    }
    result + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_are_filled_in_the_order_of_each_language() {
        let spanish = Words::new("es-MX");
        assert_eq!(spanish.fill("%@ needs you · %@", &["Codex", "web"]), "Codex te necesita · web");
        assert_eq!(spanish.fill("%@ copied.", &["%@"]), "%@ copiado.");
        assert_eq!(Words::new("xx").say("Cancel"), "Cancel");
    }

    #[test]
    fn numbers_choose_their_form() {
        let spanish = Words::new("es");
        assert_eq!([spanish.count("%lld pieces", 1), spanish.count("%lld pieces", 4)], ["1 pieza", "4 piezas"]);
        assert_eq!(spanish.fill("Battery at %lld%%.", &["80"]), "Batería al 80%.");
        assert!(NAMES.iter().all(|(code, _)| LANGUAGES.iter().any(|(known, _)| known == code)));
    }

    #[test]
    fn chinese_is_found_by_its_language() {
        assert_ne!(Words::new("zh-CN").say("Cancel"), "Cancel");
    }
}
