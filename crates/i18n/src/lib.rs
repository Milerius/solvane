//! First-class 5-language localization catalog (EN, FR, ES, PT, JA).
//!
//! Enforced by `just i18n-check` (`i18n_missing_keys_max = 0`).

use serde::{Deserialize, Serialize};

/// Supported UI languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Locale {
    /// English (canonical baseline).
    #[default]
    En,
    /// French.
    Fr,
    /// Spanish.
    Es,
    /// Portuguese.
    Pt,
    /// Japanese.
    Ja,
}

impl Locale {
    /// Two-letter language code used by the document and language selector.
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::Pt => "pt",
            Self::Ja => "ja",
        }
    }

    /// Parses a 2-letter BCP-47 language code.
    pub fn from_code(code: &str) -> Self {
        match code.to_ascii_lowercase().as_str() {
            "fr" => Self::Fr,
            "es" => Self::Es,
            "pt" => Self::Pt,
            "ja" => Self::Ja,
            _ => Self::En,
        }
    }

    /// Returns the embedded `.ftl` catalog source for this locale.
    pub const fn bundle_source(self) -> &'static str {
        match self {
            Self::En => include_str!("../locales/en.ftl"),
            Self::Fr => include_str!("../locales/fr.ftl"),
            Self::Es => include_str!("../locales/es.ftl"),
            Self::Pt => include_str!("../locales/pt.ftl"),
            Self::Ja => include_str!("../locales/ja.ftl"),
        }
    }
}

include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

// Only build-generated data reaches this decoder. Expand it once and retain
// direct slices into the original UTF-8 catalog for every subsequent lookup.
fn unpack() -> String {
    let packed = include_bytes!(concat!(env!("OUT_DIR"), "/catalog.bin"));
    let mut text = Vec::with_capacity(ROWS.last().map_or(0, |row| usize::from(row[6])));
    let mut i = 0;
    while i < packed.len() {
        if packed[i] == 0xff {
            let len = usize::from(packed[i + 1]);
            let start = usize::from(u16::from_le_bytes([packed[i + 2], packed[i + 3]]));
            text.extend_from_within(start..start + len);
            i += 4;
        } else {
            text.push(packed[i]);
            i += 1;
        }
    }
    String::from_utf8(text).unwrap_or_default()
}

/// Resolve a key against the packed catalog, returning an empty string if absent.
pub fn translate(locale: Locale, key: &str) -> &'static str {
    static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let text = TEXT.get_or_init(unpack);
    let field = |row: &[u16; 7], column: usize| {
        &text[usize::from(row[column])..usize::from(row[column + 1])]
    };
    ROWS.binary_search_by(|row| field(row, 0).cmp(key))
        .map_or("", |index| field(&ROWS[index], locale as usize + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_catalog_matches_every_source_line() {
        for loc in [Locale::En, Locale::Fr, Locale::Es, Locale::Pt, Locale::Ja] {
            for line in loc.bundle_source().lines() {
                if let Some((key, value)) = line.split_once('=') {
                    assert_eq!(translate(loc, key.trim()), value.trim());
                }
            }
            assert_eq!(translate(loc, ""), "");
        }
    }

    #[test]
    fn all_five_locales_resolve_core_keys() {
        for loc in [Locale::En, Locale::Fr, Locale::Es, Locale::Pt, Locale::Ja] {
            assert_eq!(Locale::from_code(loc.code()), loc);
            assert_eq!(translate(loc, "game_title"), "Solvane");
            assert_ne!(translate(loc, "auth_google"), "");
            assert_ne!(translate(loc, "combat_end_turn"), "");
        }
    }
}
