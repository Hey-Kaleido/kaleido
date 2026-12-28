//! How each model is asked to laugh and to sigh.
use crate::pack::Engine;

/// The same text, with its reactions the way the model performs them in that language.
pub(crate) fn performed(text: &str, language: &str, engine: Engine) -> String {
    match engine {
        Engine::Supertonic if matches!(language, "en" | "ja" | "ko") => text.to_owned(),
        Engine::Voxcpm2 => text.replace("<laugh>", "[laughing]").replace("<sigh>", "[sigh]"),
        Engine::Supertonic | Engine::Qwen3 => kaleido_domain::without_reactions(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_never_reaches_a_model_that_would_read_it() {
        let text = "<laugh> No puedo. <sigh>";
        assert_eq!(performed(text, "en", Engine::Supertonic), text);
        assert_eq!(performed(text, "es", Engine::Supertonic), "No puedo.");
        assert_eq!(performed(text, "es", Engine::Qwen3), "No puedo.");
        assert_eq!(performed(text, "es", Engine::Voxcpm2), "[laughing] No puedo. [sigh]");
        for pack in crate::all_packs().iter().filter(|pack| pack.engine != Engine::Voxcpm2) {
            for language in pack.languages.iter().filter(|language| !matches!(language.as_str(), "en" | "ja" | "ko")) {
                assert!(!performed(text, language, pack.engine).contains('<'), "{language}");
            }
        }
    }
}
