//! What the user writes after an order: an app of the catalog or `owner/repo`, with an
//! optional `@version`.

use std::fmt;

use crate::names;
use crate::texts;
use crate::version::Version;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The id of an app of the catalog.
    Catalog(String),
    /// Any repository that publishes the contract.
    Repo { owner: String, repo: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub source: Source,
    pub version: Option<Version>,
}

impl Target {
    pub fn parse(text: &str) -> Result<Self, String> {
        let (name, version) = match text.split_once('@') {
            Some((name, version)) => (name, Some(Version::parse(version)?)),
            None => (text, None),
        };
        let source = match name.split_once('/') {
            Some((owner, repo)) if names::is_valid_repository(name) => Source::Repo {
                owner: owner.to_string(),
                repo: repo.to_string(),
            },
            None if names::is_valid_id(name) => Source::Catalog(name.to_string()),
            _ => return Err(texts::bad_target(text)),
        };
        Ok(Self { source, version })
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Catalog(id) => f.write_str(id),
            Self::Repo { owner, repo } => write!(f, "{owner}/{repo}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_or_a_repository_with_or_without_a_version() {
        let app = Target::parse("spectrifex").unwrap();
        assert_eq!(app.source, Source::Catalog("spectrifex".into()));
        assert_eq!(app.version, None);
        let pinned = Target::parse("spectrifex@0.0.1").unwrap();
        assert_eq!(pinned.version, Some(Version::new(0, 0, 1)));
        let repo = Target::parse("israelazt/spectrifex@0.0.1").unwrap();
        assert_eq!(repo.source.to_string(), "israelazt/spectrifex");
        assert!(matches!(repo.source, Source::Repo { .. }));
        assert!(Target::parse("israelazt/spectrifex").is_ok());
    }

    #[test]
    fn anything_else_is_an_error() {
        for bad in [
            "",
            "@",
            "a/b/c",
            "spectrifex@",
            "spectrifex@1.0",
            "@1.0.0",
            "Spec",
            "/x",
            "x/",
            "a b",
            "spectrifex@1.0.0@1.0.0",
        ] {
            assert!(Target::parse(bad).is_err(), "{bad}");
        }
    }
}
