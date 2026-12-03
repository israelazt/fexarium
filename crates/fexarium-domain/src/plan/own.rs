//! Putting fexarium itself on the machine and taking it away.

use crate::layout::relative_version;
use crate::manifest::{Manifest, OWN_ID};
use crate::state::{InstalledApp, State};
use crate::texts;

use super::apps::{check_free, difference, Existing};
use super::{Change, Plan, Refusal};

pub struct SelfInstallRequest<'a> {
    pub manifest: &'a Manifest,
    pub existing: &'a Existing,
    /// The text of our entry of the `PATH`.
    pub path_entry: &'a str,
    pub path_has_entry: bool,
    /// Whether the shims of fexarium are as they should be.
    pub shim_ok: bool,
    pub now_unix: u64,
}

/// The first time: the version, its junction and its commands.
fn first_time(state: &State, request: &SelfInstallRequest) -> Result<Plan, Refusal> {
    let manifest = request.manifest;
    check_free(state, manifest, request.existing)?;
    let version = manifest.version;
    let mut changes = vec![
        Change::Extract {
            id: OWN_ID.into(),
            version,
        },
        Change::Activate {
            id: OWN_ID.into(),
            version,
        },
    ];
    changes.extend(difference(None, manifest));
    let mut after = state.clone();
    after.keep(&relative_version(OWN_ID, version));
    after.put(InstalledApp::new(manifest, true, request.now_unix));
    Ok(Plan {
        changes,
        state: after,
    })
}

/// The same version again: only what is missing.
fn repair(state: &State, app: &InstalledApp, shim_ok: bool) -> Plan {
    let changes = if shim_ok {
        Vec::new()
    } else {
        difference(None, &app.manifest)
    };
    Plan {
        changes,
        state: state.clone(),
    }
}

pub fn plan_self_install(state: &State, request: &SelfInstallRequest) -> Result<Plan, Refusal> {
    let manifest = request.manifest;
    if manifest.id != OWN_ID {
        return Err(Refusal(texts::not_the_cli_package(&manifest.id)));
    }
    let mut plan = match state.find(OWN_ID) {
        None => first_time(state, request)?,
        Some(app) if app.version == manifest.version => repair(state, app, request.shim_ok),
        Some(app) => return Err(Refusal(texts::other_cli_version(&app.version.to_string()))),
    };
    if !request.path_has_entry {
        let entry = request.path_entry.to_string();
        plan.state.path_entry = Some(entry.clone());
        plan.changes.push(Change::AddToPath { entry });
    }
    if plan.state != *state {
        plan.changes.push(Change::SaveState);
    }
    Ok(plan)
}

/// Takes away fexarium. With `all`, the other apps are uninstalled first, each with its
/// own plan.
pub fn plan_self_uninstall(state: &State, all: bool) -> Result<Plan, Refusal> {
    let others: Vec<&str> = state
        .apps
        .iter()
        .filter(|a| a.id != OWN_ID)
        .map(|a| a.id.as_str())
        .collect();
    if !all && !others.is_empty() {
        return Err(Refusal(texts::apps_still_installed(&others)));
    }
    let Some(app) = state.find(OWN_ID) else {
        return Err(Refusal(texts::not_self_installed().to_string()));
    };
    let mut after = state.clone();
    after.remove(OWN_ID);
    Ok(Plan {
        changes: self_removal(app, state.path_entry.as_deref()),
        state: after,
    })
}

fn self_removal(app: &InstalledApp, path_entry: Option<&str>) -> Vec<Change> {
    let mut changes: Vec<Change> = app
        .commands
        .iter()
        .map(|c| Change::RemoveShim {
            id: OWN_ID.into(),
            command: c.name.clone(),
        })
        .collect();
    changes.push(Change::RemoveJunction { id: OWN_ID.into() });
    if let Some(entry) = path_entry {
        changes.push(Change::RemoveFromPath {
            entry: entry.to_string(),
        });
    }
    changes.push(Change::SaveState);
    changes.extend(["bin", "apps", "cli"].map(|folder| Change::RemoveFolder {
        relative: folder.to_string(),
    }));
    changes
}
