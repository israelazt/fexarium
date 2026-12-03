//! What the user chose, in `cli\\settings.json`. Today, only the language.

use serde::{Deserialize, Serialize};

use crate::texts::Language;

const SCHEMA: u32 = 1;

/// The file as it is written. The JSON names are a contract.
#[derive(Serialize, Deserialize)]
struct Saved {
    schema: u32,
    language: Option<String>,
}

/// What the user asks `fexarium language` for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Whatever Windows is set to.
    Auto,
    Fixed(Language),
}

impl Choice {
    /// `auto`, or the code of a language.
    pub fn parse(word: &str) -> Option<Self> {
        if word.eq_ignore_ascii_case("auto") {
            return Some(Self::Auto);
        }
        Language::parse(word).map(Self::Fixed)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Settings {
    /// `None` follows Windows.
    pub language: Option<Language>,
}

impl Settings {
    /// A missing or broken file means nothing was chosen: a preference never stops a
    /// command.
    pub fn parse(text: Option<&str>) -> Self {
        let saved = text.and_then(|t| serde_json::from_str::<Saved>(t).ok());
        Self {
            language: saved
                .and_then(|s| s.language)
                .and_then(|code| Language::parse(&code)),
        }
    }

    pub fn to_json(self) -> String {
        let saved = Saved {
            schema: SCHEMA,
            language: self.language.map(|l| l.code().to_string()),
        };
        serde_json::to_string_pretty(&saved).unwrap_or_default()
    }

    /// The language to speak on a machine with this locale.
    pub fn language_on(self, locale: &str) -> Language {
        self.language.unwrap_or_else(|| Language::of_locale(locale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chosen_language_wins_over_the_one_of_windows() {
        let chosen = Settings {
            language: Some(Language::Es),
        };
        assert_eq!(chosen.language_on("en-US"), Language::Es);
        assert_eq!(Settings::default().language_on("en-US"), Language::En);
        assert_eq!(Settings::default().language_on("es-MX"), Language::Es);
    }

    #[test]
    fn the_settings_read_back_what_they_wrote() {
        for language in [None, Some(Language::Es), Some(Language::En)] {
            let settings = Settings { language };
            assert_eq!(Settings::parse(Some(&settings.to_json())), settings);
        }
        let json = Settings {
            language: Some(Language::En),
        }
        .to_json();
        assert!(json.contains(r#""schema": 1"#) && json.contains(r#""language": "en""#));
    }

    #[test]
    fn a_broken_or_missing_file_chooses_nothing() {
        for text in [
            None,
            Some(""),
            Some("{"),
            Some(r#"{"schema":1,"language":"fr"}"#),
        ] {
            assert_eq!(Settings::parse(text), Settings::default(), "{text:?}");
        }
    }

    #[test]
    fn a_choice_is_auto_or_a_language() {
        assert_eq!(Choice::parse("AUTO"), Some(Choice::Auto));
        assert_eq!(Choice::parse("es-419"), Some(Choice::Fixed(Language::Es)));
        assert_eq!(Choice::parse("fr"), None);
    }
}
