//! `self install` and `self uninstall`: fexarium puts itself on the machine and takes
//! itself away.

use std::path::Path;

use fexarium_domain::manifest::{Manifest, OWN_ID};
use fexarium_domain::plan::{
    plan_self_install, plan_self_uninstall, Change, Plan, SelfInstallRequest,
};
use fexarium_domain::state::State;
use fexarium_domain::texts;
use fexarium_domain::user_path::has_entry;

use crate::apply::Applier;
use crate::outcome::Outcome;
use crate::services::Services;
use crate::stage::Kinds;

/// What the package of fexarium holds. The same list as `tools/package_files.txt`.
pub const PACKAGE_FILES: [&str; 6] = [
    "fexarium.exe",
    "fexarium-shim.exe",
    "fexarium.json",
    "LICENSE",
    "THIRD_PARTY.md",
    "README.md",
];

impl Services {
    /// Installs the package the running program came in.
    pub fn self_install(&self) -> Result<Outcome, String> {
        if self.host.exe_dir.starts_with(self.layout.root()) {
            return Err(texts::self_install_from_inside().to_string());
        }
        let _lock = self.begin()?;
        let manifest = self.own_package()?;
        let state = self.state()?;
        let mut plan = self.self_install_plan(&state, &manifest)?;
        if plan.changes.is_empty() {
            let version = manifest.version.to_string();
            return Ok(Outcome::NothingToDo(texts::already_installed(
                OWN_ID, &version,
            )));
        }
        if plan
            .changes
            .iter()
            .any(|c| matches!(c, Change::Extract { .. }))
        {
            for (command, kind) in self.stage_own(&manifest)? {
                plan.set_kind(OWN_ID, &command, kind);
            }
        }
        self.apply_own(state, &manifest, &plan)?;
        Ok(Outcome::Done {
            lines: self_installed_lines(&manifest, &plan),
        })
    }

    fn own_package(&self) -> Result<Manifest, String> {
        let path = self.host.exe_dir.join("fexarium.json");
        let text = self.ports.files.read_text(&path)?;
        Manifest::parse(&text.ok_or(texts::package_without_manifest())?)
    }

    fn self_install_plan(&self, state: &State, manifest: &Manifest) -> Result<Plan, String> {
        let existing = self.existing()?;
        let found = self.ports.user_path.read()?;
        let entry = self.path_entry();
        let shim_ok = state
            .find(OWN_ID)
            .is_some_and(|app| self.shims_are_right(app));
        let request = SelfInstallRequest {
            manifest,
            existing: &existing,
            path_entry: &entry.text,
            path_has_entry: has_entry(found.as_ref(), &entry),
            shim_ok,
            now_unix: self.ports.clock.unix_now(),
        };
        Ok(plan_self_install(state, &request)?)
    }

    /// Copies the package to its staging folder and checks it like any other.
    fn stage_own(&self, manifest: &Manifest) -> Result<Kinds, String> {
        let staging = self.layout.staging_dir(OWN_ID, manifest.version);
        let result = self
            .copy_package(&staging)
            .and_then(|()| self.verify(manifest, &staging));
        if result.is_err() {
            self.discard_staging(OWN_ID, &staging);
        }
        result
    }

    fn copy_package(&self, staging: &Path) -> Result<(), String> {
        self.ports.files.remove(staging)?;
        self.ports.files.create_dir(staging)?;
        PACKAGE_FILES.iter().try_for_each(|file| {
            self.ports
                .files
                .copy(&self.host.exe_dir.join(file), &staging.join(file))
        })
    }

    fn apply_own(&self, before: State, manifest: &Manifest, plan: &Plan) -> Result<(), String> {
        let result = Applier::new(self, before).apply(plan);
        if result.is_err() {
            let staging = self.layout.staging_dir(OWN_ID, manifest.version);
            self.discard_staging(OWN_ID, &staging);
        }
        result
    }

    pub fn self_uninstall(&self, all: bool, purge: bool, close: bool) -> Result<Outcome, String> {
        let lock = self.begin()?;
        let state = self.state()?;
        if !all || state.find(OWN_ID).is_none() {
            plan_self_uninstall(&state, all)?;
        }
        let mut lines = self.uninstall_others(&state, purge, close)?;
        let state = self.state()?;
        let plan = plan_self_uninstall(&state, all)?;
        let aside = self.layout.removed_dir(self.host.pid);
        Applier::new(self, state.clone())
            .moving_shims_to(aside.clone())
            .apply_reversible(&plan)?;
        self.move_running_program(&state, &aside);
        // The lock lives in a folder that is about to go.
        drop(lock);
        lines.extend(self.remove_own_folders(&plan));
        lines.push(texts::self_uninstalled().to_string());
        if self.ports.files.exists(&aside) {
            lines.push(texts::left_in_temp(&aside.to_string_lossy()));
        }
        Ok(Outcome::Done { lines })
    }

    /// Every other app, after making sure none of them is in the way.
    fn uninstall_others(
        &self,
        state: &State,
        purge: bool,
        close: bool,
    ) -> Result<Vec<String>, String> {
        let others: Vec<&str> = state
            .apps
            .iter()
            .map(|a| a.id.as_str())
            .filter(|id| *id != OWN_ID)
            .collect();
        for id in &others {
            self.ensure_closed(id, close)?;
        }
        others
            .iter()
            .map(|id| self.uninstall_locked(id, purge, close))
            .collect()
    }

    /// Windows does not remove a program that runs, but it lets it be moved.
    fn move_running_program(&self, state: &State, aside: &Path) {
        if !self.host.exe_dir.starts_with(self.layout.app_dir(OWN_ID)) {
            return;
        }
        let Some(app) = state.find(OWN_ID) else {
            return;
        };
        let Ok(target) = app.manifest.target() else {
            return;
        };
        let exe = self
            .layout
            .version_dir(OWN_ID, app.version)
            .join(&target.entry);
        let moved = self
            .ports
            .files
            .create_dir(aside)
            .and_then(|()| self.ports.files.rename(&exe, &aside.join("running.exe")));
        if let Err(error) = moved {
            self.warn(&error);
        }
    }

    /// The last removals. Nothing is remembered for later: the state is gone.
    fn remove_own_folders(&self, plan: &Plan) -> Vec<String> {
        let mut left = Vec::new();
        for change in &plan.changes {
            let Change::RemoveFolder { relative } = change else {
                continue;
            };
            let Some(path) = self.layout.from_relative(relative) else {
                continue;
            };
            if let Err(error) = self.ports.files.remove(&path) {
                left.push(texts::left_behind(&path.to_string_lossy(), &error));
            }
        }
        self.remove_if_empty(self.layout.root());
        self.tidy_shortcuts();
        left
    }
}

fn self_installed_lines(manifest: &Manifest, plan: &Plan) -> Vec<String> {
    let mut lines = vec![texts::installed(
        &manifest.name,
        &manifest.version.to_string(),
    )];
    if plan
        .changes
        .iter()
        .any(|c| matches!(c, Change::AddToPath { .. }))
    {
        lines.push(texts::open_a_new_terminal().to_string());
    }
    lines
}

#[cfg(test)]
mod tests;
