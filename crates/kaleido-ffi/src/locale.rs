//! Languages exposed to the native apps.

/// A language Kaleido understands and speaks.
#[derive(uniffi::Record)]
pub struct AppLanguage {
    /// Two letters, such as "es".
    pub code: String,
    /// Its own name for itself.
    pub name: String,
    /// Whether nobody who speaks it has read it yet.
    pub is_draft: bool,
}

/// Every language, in the order they are tried.
#[uniffi::export]
pub fn app_languages() -> Vec<AppLanguage> {
    let record = |language: kaleido_domain::Language| AppLanguage { code: language.code, name: language.name, is_draft: language.is_draft };
    kaleido_domain::languages().into_iter().map(record).collect()
}
