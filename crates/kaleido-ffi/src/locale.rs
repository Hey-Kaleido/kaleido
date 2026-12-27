//! Languages exposed to the native apps.

/// A language of the interface.
#[derive(uniffi::Record)]
pub struct AppLanguage {
    /// Its code, such as "es" or "zh-Hans".
    pub code: String,
    /// Its own name for itself.
    pub name: String,
    /// Whether nobody who speaks it has read it yet.
    pub is_draft: bool,
    /// Whether requests can be written in it.
    pub has_commands: bool,
}

/// Every language, in the order they are tried.
#[uniffi::export]
pub fn app_languages() -> Vec<AppLanguage> {
    let record = |language: kaleido_domain::Language| AppLanguage { code: language.code, name: language.name, is_draft: language.is_draft, has_commands: language.has_commands };
    kaleido_domain::languages().into_iter().map(record).collect()
}
