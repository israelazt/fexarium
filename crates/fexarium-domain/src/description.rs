//! The description of an app in the languages it offers: `description` always, and
//! optionally `descriptions`, one for each language code.

use std::collections::BTreeMap;

use crate::texts::Language;

/// By language code: `es`, `en`.
pub type Descriptions = BTreeMap<String, String>;

/// The one of the language, or the plain one when it has none.
pub fn description_in<'a>(plain: &'a str, others: &'a Descriptions, language: Language) -> &'a str {
    others.get(language.code()).map_or(plain, String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_without_its_own_description_gets_the_plain_one() {
        let others = Descriptions::from([("en".to_string(), "A player".to_string())]);
        assert_eq!(
            description_in("Un reproductor", &others, Language::En),
            "A player"
        );
        assert_eq!(
            description_in("Un reproductor", &others, Language::Es),
            "Un reproductor"
        );
    }
}
