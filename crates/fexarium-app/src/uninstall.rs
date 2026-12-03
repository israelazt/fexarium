//! `uninstall`.

use fexarium_domain::plan::{plan_uninstall, shared_data};
use fexarium_domain::state::State;
use fexarium_domain::texts;

use crate::apply::Applier;
use crate::outcome::Outcome;
use crate::services::Services;

impl Services {
    pub fn uninstall(
        &self,
        name: &str,
        purge: bool,
        close: bool,
        dry_run: bool,
    ) -> Result<Outcome, String> {
        let id = self.installed_id(name)?;
        if dry_run {
            let state = self.state()?;
            let plan = plan_uninstall(&state, &id, purge)?;
            self.say_what_is_kept(&state, &id, purge);
            return Ok(Outcome::Planned(plan));
        }
        let _lock = self.begin()?;
        self.uninstall_locked(&id, purge, close).map(Outcome::done)
    }

    /// Uninstalls with the lock already held; returns the line that says so.
    pub fn uninstall_locked(&self, id: &str, purge: bool, close: bool) -> Result<String, String> {
        let state = self.state()?;
        let plan = plan_uninstall(&state, id, purge)?;
        self.ensure_closed(id, close)?;
        self.say_what_is_kept(&state, id, purge);
        Applier::new(self, state).apply(&plan)?;
        self.tidy_shortcuts();
        Ok(texts::uninstalled(id))
    }

    fn say_what_is_kept(&self, state: &State, id: &str, purge: bool) {
        if !purge {
            return;
        }
        for name in shared_data(state, id) {
            let folder = self.layout.data_dir(&name);
            self.warn(&texts::data_kept(&folder.to_string_lossy()));
        }
    }
}

#[cfg(test)]
mod tests;
