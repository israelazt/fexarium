//! From what the user wrote to a release that can be installed: the catalog, the tag and
//! the manifest, checked against each other.

use serde::{Deserialize, Serialize};

use fexarium_domain::catalog::Catalog;
use fexarium_domain::manifest::Manifest;
use fexarium_domain::ports::Redirect;
use fexarium_domain::release::{tag_from_latest, urls, Release};
use fexarium_domain::target::{Source, Target};
use fexarium_domain::texts;
use fexarium_domain::version::Version;

use crate::services::Services;

/// How long a saved catalog is used without asking again, in seconds.
const CATALOG_AGE: u64 = 3600;
/// The largest manifest or catalog that is read.
const TEXT_MAX: u64 = 64 * 1024;
/// The catalog that travels inside the program, for a first run without a network.
const BUILT_IN: &str = include_str!("../../../catalog.json");

#[derive(Serialize, Deserialize)]
struct SavedCatalog {
    saved_at_unix: u64,
    catalog: Catalog,
}

pub fn catalog_is_fresh(saved_at_unix: u64, now_unix: u64) -> bool {
    now_unix
        .checked_sub(saved_at_unix)
        .is_some_and(|age| age < CATALOG_AGE)
}

/// A release ready to be downloaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub release: Release,
    pub manifest: Manifest,
    pub from_catalog: bool,
}

impl Services {
    /// The catalog of the family: the saved one while it is recent, then the published
    /// one; without a network, the saved one however old, or the one inside.
    pub fn catalog(&self) -> Result<Catalog, String> {
        let saved = self.saved_catalog();
        let now = self.ports.clock.unix_now();
        if let Some(saved) = &saved {
            if catalog_is_fresh(saved.saved_at_unix, now) {
                return Ok(saved.catalog.clone());
            }
        }
        match self.published_catalog() {
            Ok(catalog) => {
                self.save_catalog(now, &catalog);
                Ok(catalog)
            }
            Err(error) => {
                self.warn(&texts::old_catalog(&error));
                match saved {
                    Some(saved) => Ok(saved.catalog),
                    None => Catalog::parse(BUILT_IN),
                }
            }
        }
    }

    /// A saved catalog that cannot be read is as good as none.
    fn saved_catalog(&self) -> Option<SavedCatalog> {
        let path = self.layout.catalog_cache();
        let text = self.ports.files.read_text(&path).ok()??;
        let saved: SavedCatalog = serde_json::from_str(&text).ok()?;
        saved.catalog.validate().ok()?;
        Some(saved)
    }

    fn published_catalog(&self) -> Result<Catalog, String> {
        let url = urls::catalog();
        let text = self.ports.web.text(&url, TEXT_MAX)?;
        Catalog::parse(&text.ok_or_else(|| texts::not_published(&url))?)
    }

    fn save_catalog(&self, now: u64, catalog: &Catalog) {
        let saved = SavedCatalog {
            saved_at_unix: now,
            catalog: catalog.clone(),
        };
        let text = serde_json::to_string_pretty(&saved).unwrap_or_default();
        let written = self
            .ports
            .files
            .write_atomic(&self.layout.catalog_cache(), &text);
        if let Err(error) = written {
            fexarium_domain::log_warn!("the catalog was not saved: {error}");
        }
    }

    /// The repository a target names, and its id when it is in the catalog.
    pub fn locate(&self, target: &Target) -> Result<(String, Option<String>), String> {
        let catalog = self.catalog()?;
        match &target.source {
            Source::Catalog(id) => {
                let entry = catalog.find(id).ok_or_else(|| texts::not_in_catalog(id))?;
                Ok((entry.repository.clone(), Some(entry.id.clone())))
            }
            Source::Repo { .. } => {
                let repository = target.source.to_string();
                match catalog.find_repository(&repository) {
                    Some(entry) => Ok((entry.repository.clone(), Some(entry.id.clone()))),
                    None => Ok((repository, None)),
                }
            }
        }
    }

    pub fn resolve(&self, target: &Target) -> Result<Resolved, String> {
        let (repository, id) = self.locate(target)?;
        self.resolve_at(&repository, id.as_deref(), target.version)
    }

    /// The release of a repository: the asked version, or the latest.
    pub fn resolve_at(
        &self,
        repository: &str,
        catalog_id: Option<&str>,
        version: Option<Version>,
    ) -> Result<Resolved, String> {
        let tag = match version {
            Some(version) => version.tag(),
            None => self.latest_tag(repository)?,
        };
        let version = Version::from_tag(&tag).ok_or_else(|| texts::bad_tag(repository, &tag))?;
        let url = urls::manifest(repository, &tag);
        let text = self.ports.web.text(&url, TEXT_MAX)?;
        let text = text.ok_or_else(|| texts::no_manifest(repository, &tag))?;
        let manifest = Manifest::parse(&text)?;
        matches_release(&manifest, repository, version, catalog_id)?;
        Ok(Resolved {
            release: Release {
                repository: repository.to_string(),
                tag,
                version,
            },
            manifest,
            from_catalog: catalog_id.is_some(),
        })
    }

    fn latest_tag(&self, repository: &str) -> Result<String, String> {
        match self.ports.web.redirect_of(&urls::latest(repository))? {
            Redirect::To(location) => tag_from_latest(repository, &location)?
                .ok_or_else(|| texts::no_releases(repository)),
            Redirect::NotFound => Err(texts::no_repository(repository)),
            Redirect::Other(code) => Err(texts::web_answered(repository, code)),
        }
    }
}

/// A manifest has to talk about the release it was found in.
fn matches_release(
    manifest: &Manifest,
    repository: &str,
    version: Version,
    catalog_id: Option<&str>,
) -> Result<(), String> {
    if manifest.version != version {
        return Err(texts::manifest_disagrees(
            "version",
            &manifest.version.to_string(),
        ));
    }
    if !manifest.repository.eq_ignore_ascii_case(repository) {
        return Err(texts::manifest_disagrees(
            "repository",
            &manifest.repository,
        ));
    }
    match catalog_id {
        Some(id) if id != manifest.id => Err(texts::manifest_disagrees("id", &manifest.id)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests;
