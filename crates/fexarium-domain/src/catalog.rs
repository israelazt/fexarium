//! The catalog of the family: which repository each name is (decision D2).

use serde::{Deserialize, Serialize};

use crate::description::Descriptions;
use crate::names;
use crate::texts;

const SCHEMA: u32 = 1;

/// A checked `catalog.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub schema: u32,
    pub apps: Vec<CatalogEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub repository: String,
    pub description: String,
    /// The description in other languages; optional.
    #[serde(default, skip_serializing_if = "Descriptions::is_empty")]
    pub descriptions: Descriptions,
}

impl Catalog {
    pub fn parse(text: &str) -> Result<Self, String> {
        let catalog: Self =
            serde_json::from_str(text).map_err(|e| texts::bad_catalog(&e.to_string()))?;
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema != SCHEMA {
            return Err(texts::bad_catalog(&format!("schema {}", self.schema)));
        }
        for (index, app) in self.apps.iter().enumerate() {
            let repeated = self.apps[..index].iter().any(|a| a.id == app.id);
            if !names::is_valid_id(&app.id) || repeated {
                return Err(texts::bad_catalog(&texts::quoted_field("id", &app.id)));
            }
            if !names::is_valid_repository(&app.repository) {
                return Err(texts::bad_catalog(&texts::quoted_field(
                    "repository",
                    &app.repository,
                )));
            }
        }
        Ok(())
    }

    pub fn find(&self, id: &str) -> Option<&CatalogEntry> {
        self.apps.iter().find(|a| a.id == id)
    }

    /// The entry of a repository; GitHub does not tell them apart by case.
    pub fn find_repository(&self, repository: &str) -> Option<&CatalogEntry> {
        self.apps
            .iter()
            .find(|a| a.repository.eq_ignore_ascii_case(repository))
    }

    /// The apps whose id or a description contain `text`, ignoring case and accents.
    pub fn search(&self, text: &str) -> Vec<&CatalogEntry> {
        let wanted = normalize(text);
        self.apps
            .iter()
            .filter(|a| {
                [&a.id, &a.description]
                    .into_iter()
                    .chain(a.descriptions.values())
                    .any(|text| normalize(text).contains(&wanted))
            })
            .collect()
    }
}

/// Lower case and without the accents of Spanish.
fn normalize(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &str = include_str!("../../../catalog.json");

    #[test]
    fn search_ignores_accents_and_case() {
        let catalog = Catalog::parse(OWN).unwrap();
        for text in ["REPRODUCTOR", "video", "Vídeo", "spectri"] {
            let found = catalog.search(text);
            assert_eq!(found[0].id, "spectrifex", "{text}");
        }
        assert_eq!(catalog.search("video player")[0].id, "spectrifex");
        assert!(catalog.search("nada de esto").is_empty());
        assert_eq!(catalog.search("").len(), catalog.apps.len());
    }

    #[test]
    fn an_app_is_found_by_id_or_by_repository() {
        let catalog = Catalog::parse(OWN).unwrap();
        assert!(catalog.find("spectrifex").is_some() && catalog.find("Spectrifex").is_none());
        let by_repo = catalog.find_repository("IsraelAZT/Spectrifex").unwrap();
        assert_eq!(by_repo.id, "spectrifex");
    }

    #[test]
    fn a_broken_catalog_is_refused() {
        let entry = |id: &str, repo: &str| {
            format!(r#"{{"id":"{id}","repository":"{repo}","description":"d"}}"#)
        };
        let with = |schema: u32, apps: &[String]| {
            Catalog::parse(&format!(
                r#"{{"schema":{schema},"apps":[{}]}}"#,
                apps.join(",")
            ))
        };
        assert!(with(1, &[entry("ab", "a/b")]).is_ok());
        assert!(with(2, &[]).is_err());
        assert!(with(1, &[entry("Ab", "a/b")]).is_err());
        assert!(with(1, &[entry("ab", "a")]).is_err());
        assert!(with(1, &[entry("ab", "a/b"), entry("ab", "a/c")]).is_err());
        assert!(Catalog::parse("no").is_err());
    }
}
