//! `update` and `rollback`.

use fexarium_domain::manifest::{Manifest, OWN_ID};
use fexarium_domain::plan::{
    plan_rollback, plan_update, Change, Plan, RollbackRequest, UpdateRequest,
};
use fexarium_domain::state::{InstalledApp, State};
use fexarium_domain::texts;
use fexarium_domain::version::Version;

use crate::apply::{Applier, SHIM_EXE};
use crate::outcome::{Outcome, UpdateRow};
use crate::resolve::Resolved;
use crate::services::Services;
use crate::stage::Kinds;

/// What updating one app came to.
enum Updated {
    Said(String),
    Planned(Plan),
}

impl Services {
    /// One app, or all of them with fexarium last.
    pub fn update(
        &self,
        app: Option<&str>,
        check: bool,
        close: bool,
        dry_run: bool,
    ) -> Result<Outcome, String> {
        let ids = match app {
            Some(name) => vec![self.installed_id(name)?],
            None => everything(&self.state()?),
        };
        if ids.is_empty() {
            return Ok(Outcome::NothingToDo(texts::nothing_installed().to_string()));
        }
        if check {
            return self.check_updates(&ids);
        }
        let _lock = if dry_run { None } else { Some(self.begin()?) };
        let mut lines = Vec::new();
        let mut plans = Vec::new();
        let mut errors = Vec::new();
        for id in &ids {
            match self.update_one(id, close, dry_run) {
                Ok(Updated::Said(line)) => lines.push(line),
                Ok(Updated::Planned(plan)) => plans.push(plan),
                Err(error) => errors.push(format!("{id}: {error}")),
            }
        }
        conclude(lines, plans, errors)
    }

    fn check_updates(&self, ids: &[String]) -> Result<Outcome, String> {
        let state = self.state()?;
        let mut rows = Vec::new();
        let mut last_error = None;
        for app in ids.iter().filter_map(|id| state.find(id)) {
            match self.latest_of(app) {
                Ok(latest) => rows.push(UpdateRow {
                    id: app.id.clone(),
                    installed: app.version.to_string(),
                    latest: latest.release.version.to_string(),
                    newer: latest.release.version > app.version,
                }),
                Err(error) => {
                    self.warn(&format!("{}: {error}", app.id));
                    last_error = Some(error);
                }
            }
        }
        match last_error {
            Some(error) if rows.is_empty() => Err(error),
            _ => Ok(Outcome::Updates(rows)),
        }
    }

    fn latest_of(&self, app: &InstalledApp) -> Result<Resolved, String> {
        let catalog_id = app.from_catalog.then_some(app.id.as_str());
        let latest = self.resolve_at(&app.repository, catalog_id, None)?;
        // Outside the catalog nothing else says which app the release is of.
        if latest.manifest.id != app.id {
            return Err(texts::manifest_disagrees("id", &latest.manifest.id));
        }
        Ok(latest)
    }

    fn update_one(&self, id: &str, close: bool, dry_run: bool) -> Result<Updated, String> {
        let state = self.state()?;
        let app = state.find(id).ok_or_else(|| texts::not_installed(id))?;
        let resolved = self.latest_of(app)?;
        if resolved.release.version <= app.version {
            return Ok(Updated::Said(texts::not_newer(
                id,
                &app.version.to_string(),
            )));
        }
        if !dry_run {
            self.ensure_closed(id, close)?;
        }
        let mut plan = self.update_plan(&state, &resolved.manifest)?;
        if dry_run {
            return Ok(Updated::Planned(plan));
        }
        let version = resolved.release.version;
        let extracts = plan
            .changes
            .iter()
            .any(|c| matches!(c, Change::Extract { .. }));
        let kinds = if extracts {
            self.prepare(&resolved)?
        } else {
            self.verify(&resolved.manifest, &self.layout.version_dir(id, version))?
        };
        set_kinds(&mut plan, id, &kinds);
        self.switch(id, version, plan)?;
        Ok(Updated::Said(texts::updated(id, &version.to_string())))
    }

    fn update_plan(&self, state: &State, manifest: &Manifest) -> Result<Plan, String> {
        let existing = self.existing()?;
        let request = UpdateRequest {
            manifest,
            existing: &existing,
            os_build: self.ports.machine.os_build()?,
        };
        Ok(plan_update(state, &request)?)
    }

    /// Applies a plan that changes the active version. A new fexarium brings a new shim,
    /// and every command gets it.
    fn switch(&self, id: &str, version: Version, mut plan: Plan) -> Result<(), String> {
        let before = self.state()?;
        let mut applier_shim = None;
        if id == OWN_ID {
            plan.rewrite_every_shim();
            applier_shim = Some(self.layout.version_dir(id, version).join(SHIM_EXE));
        }
        let mut applier = Applier::new(self, before);
        if let Some(shim) = applier_shim {
            applier = applier.with_shim(shim);
        }
        let result = applier.apply(&plan);
        if result.is_err() {
            let staging = self.layout.staging_dir(id, version);
            self.discard_staging(id, &staging);
        }
        result
    }

    pub fn rollback(&self, name: &str, close: bool) -> Result<Outcome, String> {
        let id = self.installed_id(name)?;
        let _lock = self.begin()?;
        let state = self.state()?;
        let app = state.find(&id).ok_or_else(|| texts::not_installed(&id))?;
        let version = app
            .previous
            .ok_or_else(|| texts::nothing_to_go_back_to(&id))?;
        let folder = self.layout.version_dir(&id, version);
        let manifest = self.manifest_in(&id, version)?;
        let existing = self.existing()?;
        let request = RollbackRequest {
            id: &id,
            previous: &manifest,
            existing: &existing,
        };
        let mut plan = plan_rollback(&state, &request)?;
        self.ensure_closed(&id, close)?;
        // The old version has to answer today, not only when it was installed.
        let kinds = self.verify(&manifest, &folder)?;
        set_kinds(&mut plan, &id, &kinds);
        self.switch(&id, version, plan)?;
        Ok(Outcome::done(texts::rolled_back(&id, &version.to_string())))
    }

    /// The contract saved with an installed version.
    fn manifest_in(&self, id: &str, version: Version) -> Result<Manifest, String> {
        let path = self.layout.version_dir(id, version).join("fexarium.json");
        let text = self.ports.files.read_text(&path)?;
        let damaged = || texts::previous_is_damaged(id, &version.to_string());
        Manifest::parse(&text.ok_or_else(damaged)?)
    }
}

fn everything(state: &State) -> Vec<String> {
    let mut ids: Vec<String> = state.apps.iter().map(|a| a.id.clone()).collect();
    ids.sort_by_key(|id| (id == OWN_ID, id.clone()));
    ids
}

fn set_kinds(plan: &mut Plan, id: &str, kinds: &Kinds) {
    for (command, kind) in kinds {
        plan.set_kind(id, command, *kind);
    }
}

fn conclude(
    mut lines: Vec<String>,
    plans: Vec<Plan>,
    errors: Vec<String>,
) -> Result<Outcome, String> {
    if !errors.is_empty() {
        lines.extend(errors);
        return Err(lines.join("\n"));
    }
    let mut plans = plans.into_iter();
    match plans.next() {
        Some(mut all) => {
            all.changes.extend(plans.flat_map(|p| p.changes));
            Ok(Outcome::Planned(all))
        }
        None => Ok(Outcome::Done { lines }),
    }
}

#[cfg(test)]
mod tests;
