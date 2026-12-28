//! The language of a text, told on this computer.
use whatlang::{Detector, Lang};

/// The ones a voice may speak, with their two letters.
const KNOWN: [(Lang, &str); 32] = [
    (Lang::Ara, "ar"), (Lang::Bul, "bg"), (Lang::Ces, "cs"), (Lang::Dan, "da"), (Lang::Deu, "de"), (Lang::Ell, "el"), (Lang::Eng, "en"), (Lang::Spa, "es"),
    (Lang::Est, "et"), (Lang::Fin, "fi"), (Lang::Fra, "fr"), (Lang::Hin, "hi"), (Lang::Hrv, "hr"), (Lang::Hun, "hu"), (Lang::Ind, "id"), (Lang::Ita, "it"),
    (Lang::Jpn, "ja"), (Lang::Kor, "ko"), (Lang::Lit, "lt"), (Lang::Lav, "lv"), (Lang::Nld, "nl"), (Lang::Pol, "pl"), (Lang::Por, "pt"), (Lang::Ron, "ro"),
    (Lang::Rus, "ru"), (Lang::Slk, "sk"), (Lang::Slv, "sl"), (Lang::Swe, "sv"), (Lang::Tur, "tr"), (Lang::Ukr, "uk"), (Lang::Vie, "vi"), (Lang::Cmn, "zh"),
];

/// Two letters. A text too short to tell is in `usual`, the language of the user.
pub fn language_of(text: &str, usual: &str) -> String {
    let found = Detector::with_allowlist(KNOWN.map(|(lang, _)| lang).into()).detect(text).filter(|found| found.is_reliable());
    let code = found.and_then(|found| KNOWN.iter().find(|(lang, _)| *lang == found.lang())).map(|(_, code)| *code);
    code.unwrap_or_else(|| usual.split(['-', '_']).next().unwrap_or(usual)).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_texts_are_in_the_language_of_the_user() {
        assert_eq!([language_of("Ok", "es-MX"), language_of("42", "de")], ["es", "de"]);
        assert_eq!(language_of("The quick brown fox jumps over the lazy dog while everyone in the garden is watching it.", "es"), "en");
        assert_eq!(language_of("Mañana por la tarde tienes una junta con tu equipo y después puedes descansar un rato.", "en"), "es");
        assert_eq!(language_of("今日はとても天気がいいですね", "es"), "ja");
    }
}
