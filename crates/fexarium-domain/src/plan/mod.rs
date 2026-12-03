//! The changes an order makes to the system, decided without touching anything. A plan
//! is the list of changes and the state that remains after them.

mod apps;
mod describe;
mod own;

use crate::shim::Subsystem;
use crate::state::State;
use crate::version::Version;

pub use apps::{
    plan_install, plan_rollback, plan_uninstall, plan_update, shared_data, Existing,
    InstallRequest, RollbackRequest, UpdateRequest,
};
pub use own::{plan_self_install, plan_self_uninstall, SelfInstallRequest};

/// One change of the system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// The checked staging folder becomes the folder of the version.
    Extract {
        id: String,
        version: Version,
    },
    /// The junction `current` leads to the version.
    Activate {
        id: String,
        version: Version,
    },
    /// `target` is relative to the folder of the version.
    WriteShim {
        id: String,
        command: String,
        target: String,
    },
    RemoveShim {
        id: String,
        command: String,
    },
    WriteShortcut {
        id: String,
        name: String,
        target: String,
        description: String,
    },
    RemoveShortcut {
        id: String,
        name: String,
    },
    RemoveJunction {
        id: String,
    },
    AddToPath {
        entry: String,
    },
    RemoveFromPath {
        entry: String,
    },
    SaveState,
    /// A folder relative to the root.
    RemoveFolder {
        relative: String,
    },
    /// A data folder of an app, by its name, to the Recycle Bin.
    RecycleData {
        name: String,
    },
}

impl Change {
    /// A change that cannot be taken back, or that only cleans: it goes after the state
    /// is saved, and when it fails it is tried again later (decision D14).
    pub fn is_final(&self) -> bool {
        matches!(self, Self::RemoveFolder { .. } | Self::RecycleData { .. })
    }
}

/// What an order will do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub changes: Vec<Change>,
    /// The state `SaveState` writes.
    pub state: State,
}

impl Plan {
    pub fn describe(&self) -> Vec<String> {
        self.changes.iter().map(Change::describe).collect()
    }

    /// Notes the kind read from a program. When it differs from the one the command had,
    /// its shim is written again even if the contract did not change it.
    pub fn set_kind(&mut self, id: &str, command: &str, kind: Subsystem) {
        let Some(app) = self.state.apps.iter_mut().find(|a| a.id == id) else {
            return;
        };
        let Some(target) = app.manifest.commands.iter().find(|c| c.name == command) else {
            return;
        };
        let target = target.path.clone();
        let Some(found) = app.commands.iter_mut().find(|c| c.name == command) else {
            return;
        };
        if found.kind == kind {
            return;
        }
        found.kind = kind;
        self.write_shim_before_saving(id, command, target);
    }

    /// Writes again the shim of every command of every app: the shim program changed.
    pub fn rewrite_every_shim(&mut self) {
        let all: Vec<(String, String, String)> = self
            .state
            .apps
            .iter()
            .flat_map(|a| {
                a.manifest
                    .commands
                    .iter()
                    .map(|c| (a.id.clone(), c.name.clone(), c.path.clone()))
            })
            .collect();
        for (id, command, target) in all {
            self.write_shim_before_saving(&id, &command, target);
        }
    }

    fn write_shim_before_saving(&mut self, id: &str, command: &str, target: String) {
        let written = self
            .changes
            .iter()
            .any(|c| matches!(c, Change::WriteShim { command: n, .. } if n == command));
        if written {
            return;
        }
        let at = self
            .changes
            .iter()
            .position(|c| *c == Change::SaveState)
            .unwrap_or(self.changes.len());
        let change = Change::WriteShim {
            id: id.to_string(),
            command: command.to_string(),
            target,
        };
        self.changes.insert(at, change);
    }
}

/// Why an order is not carried out; the text says what to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal(pub String);

impl From<Refusal> for String {
    fn from(refusal: Refusal) -> Self {
        refusal.0
    }
}

#[cfg(test)]
mod tests;
