//! Installing, updating, going back and uninstalling an app.

use crate::layout::{relative_app, relative_version};
use crate::manifest::{Manifest, OWN_ID};
use crate::names;
use crate::state::{InstalledApp, State};
use crate::texts;

use super::{Change, Plan, Refusal};

/// The names of the files already in `bin` and in the folder of the shortcuts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Existing {
    pub bin: Vec<String>,
    pub shortcuts: Vec<String>,
}

pub struct InstallRequest<'a> {
    pub manifest: &'a Manifest,
    pub from_catalog: bool,
    pub existing: &'a Existing,
    pub os_build: u32,
    pub now_unix: u64,
}

pub struct UpdateRequest<'a> {
    pub manifest: &'a Manifest,
    pub existing: &'a Existing,
    pub os_build: u32,
}

pub struct RollbackRequest<'a> {
    pub id: &'a str,
    /// The `fexarium.json` of the previous version, read from its folder.
    pub previous: &'a Manifest,
    pub existing: &'a Existing,
}

fn refuse<T>(why: String) -> Result<T, Refusal> {
    Err(Refusal(why))
}

fn installed<'a>(state: &'a State, id: &str) -> Result<&'a InstalledApp, Refusal> {
    state
        .find(id)
        .ok_or_else(|| Refusal(texts::not_installed(id)))
}

fn check_os(manifest: &Manifest, os_build: u32) -> Result<(), Refusal> {
    let needed = manifest.target().map_err(Refusal)?.min_os_build;
    if os_build < needed {
        return refuse(texts::windows_too_old(&manifest.id, needed, os_build));
    }
    Ok(())
}

fn has(files: &[String], name: &str) -> bool {
    files
        .iter()
        .any(|f| f.to_lowercase() == name.to_lowercase())
}

/// No command or shortcut of the manifest may take what is another app's, or a file that
/// nobody registered.
pub(super) fn check_free(
    state: &State,
    manifest: &Manifest,
    existing: &Existing,
) -> Result<(), Refusal> {
    check_commands(state, manifest, &existing.bin)?;
    check_shortcuts(state, manifest, &existing.shortcuts)
}

fn check_commands(state: &State, manifest: &Manifest, bin: &[String]) -> Result<(), Refusal> {
    for command in &manifest.commands {
        let name = &command.name;
        match state.owner_of_command(name) {
            Some(owner) if owner.id != manifest.id => {
                return refuse(texts::command_taken(name, &owner.id))
            }
            Some(_) => {}
            None => {
                let files = [format!("{name}.exe"), format!("{name}.shim")];
                if let Some(file) = files.iter().find(|f| has(bin, f)) {
                    return refuse(texts::foreign_file(&format!(r"bin\{file}")));
                }
            }
        }
    }
    Ok(())
}

fn check_shortcuts(state: &State, manifest: &Manifest, links: &[String]) -> Result<(), Refusal> {
    for shortcut in &manifest.shortcuts {
        let file = format!("{}.lnk", shortcut.name);
        match state.owner_of_shortcut(&shortcut.name) {
            Some(owner) if owner.id != manifest.id => {
                return refuse(texts::shortcut_taken(&shortcut.name, &owner.id))
            }
            Some(_) => {}
            None if has(links, &file) => return refuse(texts::foreign_file(&file)),
            None => {}
        }
    }
    Ok(())
}

/// The commands and shortcuts to take away and to write when `old` gives way to `new`.
pub(super) fn difference(old: Option<&Manifest>, new: &Manifest) -> Vec<Change> {
    let mut changes = old.map_or_else(Vec::new, |old| removals(old, new));
    changes.extend(writes(old, new));
    changes
}

fn removals(old: &Manifest, new: &Manifest) -> Vec<Change> {
    let commands = old
        .commands
        .iter()
        .filter(|c| !new.commands.iter().any(|n| n.name == c.name))
        .map(|c| Change::RemoveShim {
            id: new.id.clone(),
            command: c.name.clone(),
        });
    let shortcuts = old
        .shortcuts
        .iter()
        .filter(|s| !new.shortcuts.iter().any(|n| n.name == s.name))
        .map(|s| Change::RemoveShortcut {
            id: new.id.clone(),
            name: s.name.clone(),
        });
    commands.chain(shortcuts).collect()
}

fn writes(old: Option<&Manifest>, new: &Manifest) -> Vec<Change> {
    let commands = new
        .commands
        .iter()
        .filter(|c| !old.is_some_and(|o| o.commands.contains(c)))
        .map(|c| Change::WriteShim {
            id: new.id.clone(),
            command: c.name.clone(),
            target: c.path.clone(),
        });
    let same_text = old.is_some_and(|o| o.description == new.description);
    let shortcuts = new
        .shortcuts
        .iter()
        .filter(|s| !(same_text && old.is_some_and(|o| o.shortcuts.contains(s))))
        .map(|s| Change::WriteShortcut {
            id: new.id.clone(),
            name: s.name.clone(),
            target: s.target.clone(),
            description: new.description.clone(),
        });
    commands.chain(shortcuts).collect()
}

pub fn plan_install(state: &State, request: &InstallRequest) -> Result<Plan, Refusal> {
    let manifest = request.manifest;
    let id = &manifest.id;
    if let Some(app) = state.find(id) {
        return refuse(texts::already_installed(id, &app.version.to_string()));
    }
    check_os(manifest, request.os_build)?;
    check_free(state, manifest, request.existing)?;
    let version = manifest.version;
    let mut changes = vec![
        Change::Extract {
            id: id.clone(),
            version,
        },
        Change::Activate {
            id: id.clone(),
            version,
        },
    ];
    changes.extend(difference(None, manifest));
    changes.push(Change::SaveState);
    let mut after = state.clone();
    after.keep(&relative_version(id, version));
    after.put(InstalledApp::new(
        manifest,
        request.from_catalog,
        request.now_unix,
    ));
    Ok(Plan {
        changes,
        state: after,
    })
}

pub fn plan_update(state: &State, request: &UpdateRequest) -> Result<Plan, Refusal> {
    let manifest = request.manifest;
    let app = installed(state, &manifest.id)?;
    if !manifest.repository.eq_ignore_ascii_case(&app.repository) {
        return refuse(texts::comes_from_elsewhere(
            &app.id,
            &app.repository,
            &manifest.repository,
        ));
    }
    if manifest.version <= app.version {
        return refuse(texts::not_newer(&app.id, &app.version.to_string()));
    }
    check_os(manifest, request.os_build)?;
    check_free(state, manifest, request.existing)?;
    let mut after = state.clone();
    after.keep(&relative_version(&app.id, manifest.version));
    after.put(app.moved_to(manifest));
    Ok(Plan {
        changes: update_changes(app, manifest),
        state: after,
    })
}

fn update_changes(app: &InstalledApp, manifest: &Manifest) -> Vec<Change> {
    let id = &app.id;
    let version = manifest.version;
    let mut changes = Vec::new();
    // After a rollback the newer version is still there, already checked once.
    if app.previous != Some(version) {
        changes.push(Change::Extract {
            id: id.clone(),
            version,
        });
    }
    changes.push(Change::Activate {
        id: id.clone(),
        version,
    });
    changes.extend(difference(Some(&app.manifest), manifest));
    changes.push(Change::SaveState);
    if let Some(old) = app.previous.filter(|p| *p != version && *p != app.version) {
        changes.push(Change::RemoveFolder {
            relative: relative_version(id, old),
        });
    }
    changes
}

pub fn plan_rollback(state: &State, request: &RollbackRequest) -> Result<Plan, Refusal> {
    let id = request.id;
    let app = installed(state, id)?;
    let Some(version) = app.previous else {
        return refuse(texts::nothing_to_go_back_to(id));
    };
    let manifest = request.previous;
    if manifest.id != id || manifest.version != version {
        return refuse(texts::previous_is_damaged(id, &version.to_string()));
    }
    check_free(state, manifest, request.existing)?;
    let mut changes = vec![Change::Activate {
        id: id.to_string(),
        version,
    }];
    changes.extend(difference(Some(&app.manifest), manifest));
    changes.push(Change::SaveState);
    let mut after = state.clone();
    after.keep(&relative_version(id, version));
    after.put(app.moved_to(manifest));
    Ok(Plan {
        changes,
        state: after,
    })
}

/// The data folders of an app, checked again before they can reach the Recycle Bin.
fn data_names(manifest: &Manifest) -> Result<Vec<String>, Refusal> {
    manifest
        .data_dirs
        .iter()
        .map(|dir| {
            names::data_dir_name(dir)
                .map(str::to_string)
                .ok_or_else(|| Refusal(texts::data_dir_outside(dir)))
        })
        .collect()
}

/// The data folders of an app that another installed app names too: `--purge` keeps them.
pub fn shared_data(state: &State, id: &str) -> Vec<String> {
    let Some(app) = state.find(id) else {
        return Vec::new();
    };
    let others = || state.apps.iter().filter(|a| a.id != id);
    let used = |dir: &str| {
        others()
            .flat_map(|a| &a.manifest.data_dirs)
            .any(|other| other.eq_ignore_ascii_case(dir))
    };
    app.manifest
        .data_dirs
        .iter()
        .filter(|dir| used(dir))
        .filter_map(|dir| names::data_dir_name(dir).map(str::to_string))
        .collect()
}

/// What goes before the state is saved: everything that leads to the app.
fn unlink(app: &InstalledApp) -> Vec<Change> {
    let shortcuts = app
        .manifest
        .shortcuts
        .iter()
        .map(|s| Change::RemoveShortcut {
            id: app.id.clone(),
            name: s.name.clone(),
        });
    let commands = app.commands.iter().map(|c| Change::RemoveShim {
        id: app.id.clone(),
        command: c.name.clone(),
    });
    let junction = Change::RemoveJunction { id: app.id.clone() };
    shortcuts.chain(commands).chain([junction]).collect()
}

pub fn plan_uninstall(state: &State, id: &str, purge: bool) -> Result<Plan, Refusal> {
    if id == OWN_ID {
        return refuse(texts::use_self_uninstall().to_string());
    }
    let app = installed(state, id)?;
    let data = if purge {
        let kept = shared_data(state, id);
        let mut names = data_names(&app.manifest)?;
        names.retain(|name| !kept.contains(name));
        names
    } else {
        Vec::new()
    };
    let mut changes = unlink(app);
    changes.push(Change::SaveState);
    let versions = [Some(app.version), app.previous];
    changes.extend(
        versions
            .into_iter()
            .flatten()
            .map(|v| Change::RemoveFolder {
                relative: relative_version(id, v),
            }),
    );
    changes.push(Change::RemoveFolder {
        relative: relative_app(id),
    });
    changes.extend(data.into_iter().map(|name| Change::RecycleData { name }));
    let mut after = state.clone();
    after.remove(id);
    Ok(Plan {
        changes,
        state: after,
    })
}
