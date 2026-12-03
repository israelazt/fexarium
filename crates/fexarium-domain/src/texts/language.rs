//! The two languages of the program and the one in use. It is set once, when the
//! program starts, like the sink of the log; until then it is Spanish.

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    /// Latin American Spanish.
    #[default]
    Es,
    /// English.
    En,
}

impl Language {
    /// The short code, as the user writes it and the settings keep it.
    pub fn code(self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
        }
    }

    /// `es` or `en`, also with a region (`es-419`, `en-US`), in any case.
    pub fn parse(text: &str) -> Option<Self> {
        let main = text.split(['-', '_']).next().unwrap_or_default();
        [Self::Es, Self::En]
            .into_iter()
            .find(|l| l.code().eq_ignore_ascii_case(main))
    }

    /// The language for a locale of the system: Spanish for any `es`, English for the
    /// rest.
    pub fn of_locale(locale: &str) -> Self {
        Self::parse(locale).unwrap_or(Self::En)
    }
}

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn language() -> Language {
    if ENGLISH.load(Ordering::Relaxed) {
        Language::En
    } else {
        Language::Es
    }
}

pub fn set_language(language: Language) {
    ENGLISH.store(language == Language::En, Ordering::Relaxed);
}

/// The one of the two that is in use.
pub(crate) fn say(es: &'static str, en: &'static str) -> &'static str {
    match language() {
        Language::Es => es,
        Language::En => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_or_a_region_names_a_language() {
        for (text, wanted) in [
            ("es", Language::Es),
            ("ES-419", Language::Es),
            ("es_MX", Language::Es),
            ("en", Language::En),
            ("en-US", Language::En),
        ] {
            assert_eq!(Language::parse(text), Some(wanted), "{text}");
        }
        for bad in ["", "fr", "spanish", "e"] {
            assert_eq!(Language::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn any_spanish_locale_is_spanish_and_the_rest_english() {
        assert_eq!(Language::of_locale("es-MX"), Language::Es);
        assert_eq!(Language::of_locale("es-ES"), Language::Es);
        for locale in ["en-GB", "pt-BR", "de-DE", ""] {
            assert_eq!(Language::of_locale(locale), Language::En, "{locale}");
        }
    }
}
