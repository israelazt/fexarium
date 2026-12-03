//! `language`: which language the program speaks, and choosing it.

use fexarium_domain::settings::{Choice, Settings};

use crate::outcome::Outcome;
use crate::services::Services;

impl Services {
    /// Without a choice, says the one in use; with one, saves it first.
    pub fn language(&self, choice: Option<Choice>) -> Result<Outcome, String> {
        let settings = match choice {
            Some(choice) => {
                let _lock = self.begin()?;
                let settings = Settings {
                    language: match choice {
                        Choice::Auto => None,
                        Choice::Fixed(language) => Some(language),
                    },
                };
                self.ports
                    .files
                    .write_atomic(&self.layout.settings_file(), &settings.to_json())?;
                settings
            }
            None => {
                let file = self.layout.settings_file();
                Settings::parse(self.ports.files.read_text(&file)?.as_deref())
            }
        };
        let locale = self.ports.machine.locale()?;
        Ok(Outcome::Language {
            language: settings.language_on(&locale),
            chosen: settings.language.is_some(),
        })
    }
}

#[cfg(test)]
mod tests {
    use fexarium_domain::texts::Language;

    use super::*;
    use crate::testing::Rig;

    fn spoken(outcome: &Outcome) -> (Language, bool) {
        match outcome {
            Outcome::Language { language, chosen } => (*language, *chosen),
            other => panic!("not a language: {other:?}"),
        }
    }

    #[test]
    fn without_a_choice_the_language_is_the_one_of_windows() {
        let rig = Rig::new();
        let before = rig.snapshot();
        let said = rig.services.language(None).unwrap();
        assert_eq!(spoken(&said), (Language::Es, false));
        assert_eq!(rig.snapshot(), before);
    }

    #[test]
    fn a_chosen_language_is_kept_until_auto() {
        let rig = Rig::new();
        let english = Some(Choice::Fixed(Language::En));
        let said = rig.services.language(english).unwrap();
        assert_eq!(spoken(&said), (Language::En, true));
        assert!(said.to_text().starts_with("Language: English"));
        let again = rig.services.language(None).unwrap();
        assert_eq!(spoken(&again), (Language::En, true));
        let auto = rig.services.language(Some(Choice::Auto)).unwrap();
        assert_eq!(spoken(&auto), (Language::Es, false));
        assert!(auto.to_text().starts_with("Idioma: español latino"));
    }
}
