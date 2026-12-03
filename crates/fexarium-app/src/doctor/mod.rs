//! `doctor`: what the state says against what is there, and putting right what can be
//! made again from the state.

mod checks;

use fexarium_domain::plan::{Change, Plan};
use fexarium_domain::state::State;

use crate::apply::Applier;
use crate::outcome::Outcome;
use crate::services::Services;

impl Services {
    pub fn doctor(&self, fix: bool) -> Result<Outcome, String> {
        if !fix {
            return Ok(Outcome::Health(self.diagnose(&self.state()?)?));
        }
        let _lock = self.guard()?;
        let mut findings = self.diagnose(&self.state()?)?;
        for finding in &mut findings {
            let Some(change) = &finding.fix else {
                continue;
            };
            match self.put_right(change) {
                Ok(()) => finding.fixed = true,
                Err(error) => self.warn(&error),
            }
        }
        Ok(Outcome::Health(findings))
    }

    fn put_right(&self, change: &Change) -> Result<(), String> {
        let mut state = self.state()?;
        match change {
            Change::RemoveFolder { relative } => self.remove_leftover(state, relative),
            Change::AddToPath { entry } => {
                let before = state.clone();
                state.path_entry = Some(entry.clone());
                let changes = vec![change.clone(), Change::SaveState];
                Applier::new(self, before).apply(&Plan { changes, state })
            }
            _ => {
                let plan = Plan {
                    changes: vec![change.clone()],
                    state: state.clone(),
                };
                Applier::new(self, state).apply(&plan)
            }
        }
    }

    fn remove_leftover(&self, mut state: State, relative: &str) -> Result<(), String> {
        if !self.remove_relative(relative) {
            return Err(fexarium_domain::texts::still_there(relative));
        }
        let before = state.pending_removal.len();
        state.keep(relative);
        if state.pending_removal.len() != before {
            self.save_state(&state)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
