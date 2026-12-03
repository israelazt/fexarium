//! `uninstall`.

use fexarium_domain::plan::plan_uninstall;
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
            let plan = plan_uninstall(&self.state()?, &id, purge)?;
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
        Applier::new(self, state).apply(&plan)?;
        self.tidy_shortcuts();
        Ok(texts::uninstalled(id))
    }
}

#[cfg(test)]
mod tests;
