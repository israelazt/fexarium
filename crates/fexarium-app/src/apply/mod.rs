//! Carries out a plan. Before each change the journal notes how to take it back; when one
//! fails, what was done is undone in reverse order. The final changes (decision D14) are
//! not undone: what cannot be removed is tried again later.

mod finish;
mod steps;
mod undo;

use std::path::PathBuf;

use fexarium_domain::plan::Plan;
use fexarium_domain::state::State;
use fexarium_domain::texts;

use crate::services::Services;
use undo::Undo;

/// The name of the shim as it travels in the package of fexarium.
pub const SHIM_EXE: &str = "fexarium-shim.exe";

pub struct Applier<'a> {
    services: &'a Services,
    /// The state before the plan: what an undo goes back to.
    before: State,
    /// The program copied as each command.
    shim: PathBuf,
    /// Where the shims of fexarium are moved instead of removed, because they run.
    aside: Option<PathBuf>,
}

impl<'a> Applier<'a> {
    pub fn new(services: &'a Services, before: State) -> Self {
        let shim = services.host.exe_dir.join(SHIM_EXE);
        Self {
            services,
            before,
            shim,
            aside: None,
        }
    }

    /// Uses another shim program for the commands that are written.
    pub fn with_shim(mut self, shim: PathBuf) -> Self {
        self.shim = shim;
        self
    }

    pub fn moving_shims_to(mut self, folder: PathBuf) -> Self {
        self.aside = Some(folder);
        self
    }

    /// The whole plan.
    pub fn apply(&self, plan: &Plan) -> Result<(), String> {
        self.apply_reversible(plan)?;
        self.finish(plan);
        Ok(())
    }

    /// Every change that can be taken back: all of them or none.
    pub fn apply_reversible(&self, plan: &Plan) -> Result<(), String> {
        let mut journal: Vec<Undo> = Vec::new();
        for change in plan.changes.iter().filter(|c| !c.is_final()) {
            fexarium_domain::log_info!("{}", change.describe());
            if let Err(error) = self.step(change, plan, &mut journal) {
                let failed = format!("{}: {error}", change.describe());
                return Err(self.roll_back(journal, &failed));
            }
        }
        Ok(())
    }

    fn roll_back(&self, journal: Vec<Undo>, failed: &str) -> String {
        let mut left = Vec::new();
        for undo in journal.into_iter().rev() {
            if let Err(error) = self.undo(undo) {
                left.push(error);
            }
        }
        if left.is_empty() {
            texts::undone(failed)
        } else {
            texts::half_undone(failed, &left.join("; "))
        }
    }
}

#[cfg(test)]
mod tests;
