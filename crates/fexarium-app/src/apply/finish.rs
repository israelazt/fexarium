//! The final changes, and what the orders do around a plan: retrying what could not be
//! removed and tidying up.

use fexarium_domain::plan::{Change, Plan};
use fexarium_domain::ports::LockGuard;
use fexarium_domain::texts;

use super::Applier;
use crate::services::Services;

impl Applier<'_> {
    /// Removals and recycling, after the state is saved. Nothing here fails the order.
    pub fn finish(&self, plan: &Plan) {
        let mut later = Vec::new();
        for change in plan.changes.iter().filter(|c| c.is_final()) {
            match change {
                Change::RemoveFolder { relative } => {
                    if !self.services.remove_relative(relative) {
                        later.push(relative.clone());
                    }
                }
                Change::RecycleData { name } => self.services.recycle_data(name),
                _ => {}
            }
        }
        if !later.is_empty() {
            self.services.remember_pending(later);
        }
    }
}

impl Services {
    /// Removes a folder given relative to the root; `false` when it has to wait. The
    /// folder of the program that runs always waits.
    pub fn remove_relative(&self, relative: &str) -> bool {
        let Some(path) = self.layout.from_relative(relative) else {
            self.warn(&texts::bad_field("pending_removal", relative));
            return true;
        };
        if self.host.exe_dir.starts_with(&path) {
            return false;
        }
        match self.ports.files.remove(&path) {
            Ok(()) => true,
            Err(error) => {
                self.warn(&texts::removed_later(relative, &error));
                false
            }
        }
    }

    pub fn recycle_data(&self, name: &str) {
        let folder = self.layout.data_dir(name);
        if !self.ports.files.exists(&folder) {
            return;
        }
        if let Err(error) = self.ports.files.recycle(&folder) {
            self.warn(&texts::not_recycled(&folder.to_string_lossy(), &error));
        }
    }

    fn remember_pending(&self, pending: Vec<String>) {
        let saved = self.state().and_then(|mut state| {
            for relative in pending {
                state.remove_later(relative);
            }
            self.save_state(&state)
        });
        if let Err(error) = saved {
            self.warn(&error);
        }
    }

    /// Tries again what earlier orders could not remove.
    pub fn retry_pending(&self) -> Result<(), String> {
        let mut state = self.state()?;
        let before = state.pending_removal.len();
        state
            .pending_removal
            .retain(|relative| !self.remove_relative(relative));
        if state.pending_removal.len() != before {
            self.save_state(&state)?;
        }
        Ok(())
    }

    /// Removes the folder of our shortcuts when nothing is left in it.
    pub fn tidy_shortcuts(&self) {
        self.remove_if_empty(&self.layout.shortcuts_dir());
    }

    pub fn remove_if_empty(&self, folder: &std::path::Path) {
        let files = &self.ports.files;
        if files.exists(folder) && files.list(folder).is_ok_and(|names| names.is_empty()) {
            if let Err(error) = files.remove(folder) {
                self.warn(&error);
            }
        }
    }

    /// Tells the system the environment changed; failing to is only worth a warning.
    pub fn announce(&self) {
        if let Err(error) = self.ports.user_path.announce() {
            self.warn(&error);
        }
    }

    /// What every order that changes something does first (decision D10 and the lock).
    pub fn begin(&self) -> Result<Box<dyn LockGuard>, String> {
        let lock = self.guard()?;
        self.retry_pending()?;
        Ok(lock)
    }

    /// Refuses to run elevated and takes the lock.
    pub fn guard(&self) -> Result<Box<dyn LockGuard>, String> {
        if self.ports.machine.is_elevated()? {
            return Err(texts::elevated().to_string());
        }
        self.ports.files.lock()
    }
}
