//! `list`, `search` and `info`: the orders that only look.

use fexarium_domain::description::description_in;
use fexarium_domain::manifest::Manifest;
use fexarium_domain::state::InstalledApp;
use fexarium_domain::target::Target;
use fexarium_domain::texts;

use crate::outcome::{AppRow, CatalogRow, InfoView, Outcome};
use crate::services::Services;

impl Services {
    /// What is installed. Only the state is read.
    pub fn list(&self) -> Result<Outcome, String> {
        let rows = self.state()?.apps.iter().map(app_row).collect();
        Ok(Outcome::Installed(rows))
    }

    pub fn search(&self, text: &str) -> Result<Outcome, String> {
        let catalog = self.catalog()?;
        let state = self.state()?;
        let rows = catalog
            .search(text)
            .into_iter()
            .map(|entry| CatalogRow {
                id: entry.id.clone(),
                repository: entry.repository.clone(),
                description: description_in(
                    &entry.description,
                    &entry.descriptions,
                    texts::language(),
                )
                .to_string(),
                installed: state.find(&entry.id).map(|a| a.version.to_string()),
            })
            .collect();
        Ok(Outcome::Found(rows))
    }

    /// From the state when it is installed; otherwise from its release, without the zip.
    pub fn info(&self, target: &Target) -> Result<Outcome, String> {
        if target.version.is_none() {
            let name = target.source.to_string();
            let state = self.state()?;
            if let Ok(id) = self.installed_id(&name) {
                if let Some(app) = state.find(&id) {
                    return Ok(Outcome::Info(info_view(&app.manifest, true)));
                }
            }
        }
        let resolved = self.resolve(target)?;
        let installed = self
            .state()?
            .find(&resolved.manifest.id)
            .is_some_and(|a| a.version == resolved.manifest.version);
        Ok(Outcome::Info(info_view(&resolved.manifest, installed)))
    }
}

fn app_row(app: &InstalledApp) -> AppRow {
    AppRow {
        id: app.id.clone(),
        version: app.version.to_string(),
        previous: app.previous.map(|v| v.to_string()),
        repository: app.repository.clone(),
        from_catalog: app.from_catalog,
    }
}

fn info_view(manifest: &Manifest, installed: bool) -> InfoView {
    InfoView {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        description: description_in(
            &manifest.description,
            &manifest.descriptions,
            texts::language(),
        )
        .to_string(),
        repository: manifest.repository.clone(),
        version: manifest.version.to_string(),
        installed,
        license: manifest.license.clone(),
        commands: manifest.commands.iter().map(|c| c.name.clone()).collect(),
        shortcuts: manifest.shortcuts.iter().map(|s| s.name.clone()).collect(),
        data_dirs: manifest.data_dirs.clone(),
    }
}

#[cfg(test)]
mod tests;
