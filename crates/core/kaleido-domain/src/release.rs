use jiff::Timestamp;
/// A published version, ordered by age.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u32; 3]);

impl Version {
    /// Reads "1.2.3" or "v1.2.3". None for anything else, previews included.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || {
            let part = parts.next()?;
            if part.bytes().all(|letter| letter.is_ascii_digit()) { part.parse().ok() } else { None }
        };
        let version = Self([next()?, next()?, next()?]);
        parts.next().is_none().then_some(version)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self([major, minor, patch]) = self;
        write!(formatter, "{major}.{minor}.{patch}")
    }
}

/// A version of the app that can be downloaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Number shown to the user, like "1.2.3".
    pub version: String,
    /// Page that says what changed.
    pub notes: String,
    /// Address of the file for this computer.
    pub file: String,
    /// Size of the file in bytes.
    pub size: u64,
    /// SHA-256 of the file, in lowercase hexadecimal.
    pub sha256: String,
}

/// Whether a day has passed since Kaleido last looked for a new version.
pub fn is_look_due(last: Option<Timestamp>, now: Timestamp) -> bool {
    last.is_none_or(|last| now.as_second() - last.as_second() >= 24 * 60 * 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_by_number() {
        let version = |text| Version::parse(text).unwrap();
        assert!(version("v0.10.0") > version("0.9.9"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert_eq!(version("v0.2.0"), version("0.2.0"));
        assert_eq!(version("v0.2.0").to_string(), "0.2.0");
    }

    #[test]
    fn anything_else_is_not_a_version() {
        for text in ["", "1", "1.2", "1.2.3.4", "1.2.3-beta", "1.+2.3", "1..3", "latest"] {
            assert_eq!(Version::parse(text), None, "{text}");
        }
    }
}
