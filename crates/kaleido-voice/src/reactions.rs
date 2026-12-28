//! How each model is asked to laugh and to sigh.
use crate::pack::Engine;

/// The same text, with its reactions the way the model performs them in that language.
pub(crate) fn performed(text: &str, language: &str, engine: Engine) -> String {
    let (laugh, sigh) = match engine {
        // In any other language it reads the name of the tag aloud.
        Engine::Supertonic if language == "en" => return text.to_owned(),
        Engine::Voxcpm2 => ("[laughing]", "[sigh]"),
        Engine::Supertonic | Engine::Qwen3 => (laughter(language), ""),
    };
    text.replace("<laugh>", laugh).replace("<sigh>", sigh).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A laugh as it is written.
fn laughter(language: &str) -> &'static str {
    match language {
        "es" => "Jajaja.",
        "ru" | "bg" | "uk" => "Ха-ха-ха.",
        "el" => "Χαχαχα.",
        "ja" => "あはは。",
        "ko" => "하하하.",
        "zh" => "哈哈哈。",
        "ar" => "هاهاها.",
        "hi" => "हाहाहा.",
        _ => "Hahaha.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_never_reaches_a_model_that_would_read_it() {
        let text = "<laugh> No puedo. <sigh>";
        assert_eq!(performed(text, "en", Engine::Supertonic), text);
        assert_eq!(performed(text, "es", Engine::Supertonic), "Jajaja. No puedo.");
        assert_eq!(performed(text, "es", Engine::Qwen3), "Jajaja. No puedo.");
        assert_eq!(performed(text, "es", Engine::Voxcpm2), "[laughing] No puedo. [sigh]");
        for pack in crate::all_packs().iter().filter(|pack| pack.engine != Engine::Voxcpm2) {
            for language in pack.languages.iter().filter(|language| *language != "en") {
                assert!(!performed(text, language, pack.engine).contains('<'), "{language}");
            }
        }
    }
}
