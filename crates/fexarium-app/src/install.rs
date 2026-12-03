//! `install`.

use fexarium_domain::manifest::OWN_ID;
use fexarium_domain::plan::{plan_install, InstallRequest, Plan};
use fexarium_domain::target::Target;
use fexarium_domain::texts;
use fexarium_domain::user_path::has_entry;

use crate::apply::Applier;
use crate::outcome::Outcome;
use crate::resolve::Resolved;
use crate::services::Services;
use crate::stage::Kinds;

impl Services {
    pub fn install(&self, target: &Target, yes: bool, dry_run: bool) -> Result<Outcome, String> {
        let (repository, id) = self.locate(target)?;
        if id.is_none() && !yes {
            return Err(texts::not_of_the_family(&repository));
        }
        // A dry run changes nothing, so it needs no lock.
        let _lock = if dry_run { None } else { Some(self.begin()?) };
        let resolved = self.resolve_at(&repository, id.as_deref(), target.version)?;
        if id.is_none() {
            self.refuse_a_family_name(&resolved)?;
        }
        let plan = self.install_plan(&resolved)?;
        if dry_run {
            return Ok(Outcome::Planned(plan));
        }
        let kinds = self.prepare(&resolved)?;
        self.carry_out(&resolved, plan, &kinds)?;
        self.warn_if_not_on_path();
        Ok(Outcome::Done {
            lines: installed_lines(&resolved),
        })
    }

    /// A repository outside the catalog may not pass for one of the family: its id
    /// would take the folder, and later the name, of the real one.
    fn refuse_a_family_name(&self, resolved: &Resolved) -> Result<(), String> {
        let id = &resolved.manifest.id;
        if id != OWN_ID && self.catalog()?.find(id).is_none() {
            return Ok(());
        }
        let repository = &resolved.release.repository;
        Err(texts::name_of_the_family(repository, id))
    }

    fn install_plan(&self, resolved: &Resolved) -> Result<Plan, String> {
        let state = self.state()?;
        let existing = self.existing()?;
        let request = InstallRequest {
            manifest: &resolved.manifest,
            from_catalog: resolved.from_catalog,
            existing: &existing,
            os_build: self.ports.machine.os_build()?,
            now_unix: self.ports.clock.unix_now(),
        };
        Ok(plan_install(&state, &request)?)
    }

    /// Applies the plan of a prepared release; a failure leaves no staging behind.
    pub fn carry_out(
        &self,
        resolved: &Resolved,
        mut plan: Plan,
        kinds: &Kinds,
    ) -> Result<(), String> {
        let manifest = &resolved.manifest;
        for (command, kind) in kinds {
            plan.set_kind(&manifest.id, command, *kind);
        }
        let result = self
            .state()
            .and_then(|before| Applier::new(self, before).apply(&plan));
        if result.is_err() {
            let staging = self.layout.staging_dir(&manifest.id, manifest.version);
            self.discard_staging(&manifest.id, &staging);
        }
        result
    }

    fn warn_if_not_on_path(&self) {
        let found = self.ports.user_path.read();
        if found.is_ok_and(|value| !has_entry(value.as_ref(), &self.path_entry())) {
            self.warn(texts::not_on_path());
        }
    }
}

fn installed_lines(resolved: &Resolved) -> Vec<String> {
    let manifest = &resolved.manifest;
    let mut lines = vec![texts::installed(
        &manifest.name,
        &manifest.version.to_string(),
    )];
    lines.extend(
        manifest
            .commands
            .iter()
            .map(|c| texts::new_command(&c.name)),
    );
    lines.extend(
        manifest
            .shortcuts
            .iter()
            .map(|s| texts::new_shortcut(&s.name)),
    );
    lines
}

#[cfg(test)]
mod tests;
