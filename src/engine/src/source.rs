//! Source identity, accepted formats and input validation shared by the API and the store.

use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    Plain,
    Markdown,
}

impl MediaType {
    /// Accepts `text/plain` or `text/markdown`, optionally with `charset=utf-8`.
    pub fn parse(value: &str) -> Option<Self> {
        let mut parts = value.split(';').map(str::trim);
        let media = match parts.next()?.to_ascii_lowercase().as_str() {
            "text/plain" => Self::Plain,
            "text/markdown" => Self::Markdown,
            _ => return None,
        };
        for param in parts {
            let (name, val) = param.split_once('=')?;
            let val = val.trim().trim_matches('"');
            if !name.trim().eq_ignore_ascii_case("charset") || !val.eq_ignore_ascii_case("utf-8") {
                return None;
            }
        }
        Some(media)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Plain => "text/plain",
            Self::Markdown => "text/markdown",
        }
    }

    pub fn from_stored(value: &str) -> Self {
        if value == "text/markdown" {
            Self::Markdown
        } else {
            Self::Plain
        }
    }
}

pub const MAX_SOURCE_KEY_BYTES: usize = 512;
pub const MAX_REVISION_BYTES: usize = 128;
pub const MAX_REFERENCE_BYTES: usize = 2048;

fn printable(value: &str) -> bool {
    !value.chars().any(char::is_control)
}

pub fn valid_source_key(key: &str) -> bool {
    !key.trim().is_empty() && key.len() <= MAX_SOURCE_KEY_BYTES && printable(key)
}

pub fn valid_revision(revision: &str) -> bool {
    !revision.trim().is_empty() && revision.len() <= MAX_REVISION_BYTES && printable(revision)
}

pub fn valid_reference(reference: &str) -> bool {
    reference.len() <= MAX_REFERENCE_BYTES && printable(reference)
}

/// Names a consumer or a domain in grants and paths.
pub fn valid_name(name: &str) -> bool {
    (1..=128).contains(&name.len())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// Identifies the published content so that a reused revision name can be detected.
pub fn digest(media: MediaType, reference: Option<&str>, text: &str) -> String {
    let mut hasher = Sha256::new();
    for part in [media.as_str(), reference.unwrap_or(""), text] {
        hasher.update((part.len() as u64).to_be_bytes());
        hasher.update(part.as_bytes());
    }
    hasher.update([u8::from(reference.is_some())]);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_types_accept_only_utf8_text() {
        assert_eq!(MediaType::parse("text/plain"), Some(MediaType::Plain));
        assert_eq!(
            MediaType::parse("text/markdown; charset=UTF-8"),
            Some(MediaType::Markdown)
        );
        assert_eq!(MediaType::parse("application/pdf"), None);
        assert_eq!(MediaType::parse("text/plain; charset=latin1"), None);
        assert_eq!(MediaType::parse("text/html"), None);
    }

    #[test]
    fn digest_separates_reference_from_text() {
        let a = digest(MediaType::Plain, Some("a"), "bc");
        let b = digest(MediaType::Plain, Some("ab"), "c");
        let c = digest(MediaType::Plain, None, "abc");
        let d = digest(MediaType::Plain, Some(""), "abc");
        assert_ne!(a, b);
        assert_ne!(c, d);
        assert_eq!(a, digest(MediaType::Plain, Some("a"), "bc"));
    }

    #[test]
    fn identifiers_reject_control_characters_and_blanks() {
        assert!(valid_source_key("handbook/returns.md"));
        assert!(!valid_source_key("  "));
        assert!(!valid_source_key("a\nb"));
        assert!(valid_revision("2026-12-18"));
        assert!(!valid_revision(&"r".repeat(MAX_REVISION_BYTES + 1)));
        assert!(valid_name("support-app"));
        assert!(!valid_name("support app"));
    }
}
