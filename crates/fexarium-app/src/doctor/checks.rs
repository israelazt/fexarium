//! Each thing that is looked at.

use fexarium_domain::layout::{relative_app, relative_version};
use fexarium_domain::manifest::OWN_ID;
use fexarium_domain::plan::Change;
use fexarium_domain::state::{InstalledApp, State};
use fexarium_domain::texts;
use fexarium_domain::user_path::has_entry;
use fexarium_domain::version::Version;

use crate::outcome::Finding;
use crate::services::Services;

fn finding(what: String, fix: Option<Change>) -> Finding {
    Finding {
        what,
        fix,
        fixed: false,
    }
}

impl Services {
    pub(super) fn diagnose(&self, state: &State) -> Result<Vec<Finding>, String> {
        let mut found = Vec::new();
        for app in &state.apps {
            self.check_junction(app, &mut found);
            self.check_commands(app, &mut found);
            self.check_shortcuts(app, &mut found)?;
        }
        self.check_path(state, &mut found)?;
        self.check_folders(state, &mut found)?;
        self.check_downloads(&mut found)?;
        found.extend(state.pending_removal.iter().map(|relative| {
            let fix = Change::RemoveFolder {
                relative: relative.clone(),
            };
            finding(texts::waits_removal(relative), Some(fix))
        }));
        Ok(found)
    }

    fn check_junction(&self, app: &InstalledApp, found: &mut Vec<Finding>) {
        let wanted = self.layout.version_dir(&app.id, app.version);
        let version = app.version.to_string();
        if !self.ports.files.exists(&wanted) {
            found.push(finding(texts::version_missing(&app.id, &version), None));
            return;
        }
        let link = self.layout.current(&app.id);
        if !matches!(self.ports.links.junction_target(&link), Ok(Some(t)) if t == wanted) {
            let fix = Change::Activate {
                id: app.id.clone(),
                version: app.version,
            };
            found.push(finding(texts::junction_wrong(&app.id, &version), Some(fix)));
        }
    }

    fn check_commands(&self, app: &InstalledApp, found: &mut Vec<Finding>) {
        for command in &app.manifest.commands {
            if !self.shim_is_right(app, &command.name, &command.path) {
                let fix = Change::WriteShim {
                    id: app.id.clone(),
                    command: command.name.clone(),
                    target: command.path.clone(),
                };
                found.push(finding(
                    texts::shim_wrong(&app.id, &command.name),
                    Some(fix),
                ));
            }
        }
    }

    fn check_shortcuts(&self, app: &InstalledApp, found: &mut Vec<Finding>) -> Result<(), String> {
        for shortcut in &app.manifest.shortcuts {
            let lnk = self.layout.shortcut(&shortcut.name);
            let wanted = self.through_current(&app.id, &shortcut.target)?;
            let fix = Change::WriteShortcut {
                id: app.id.clone(),
                name: shortcut.name.clone(),
                target: shortcut.target.clone(),
                description: app.manifest.description.clone(),
            };
            match self.ports.links.shortcut_target(&lnk)? {
                Some(target) if target == wanted => {}
                // One that leads somewhere else was changed by hand: it is not ours.
                Some(target) if !target.starts_with(self.layout.app_dir(&app.id)) => {
                    let what = texts::changed_outside(&format!("el acceso «{}»", shortcut.name));
                    found.push(finding(what, None));
                }
                _ => found.push(finding(texts::shortcut_wrong(&shortcut.name), Some(fix))),
            }
        }
        Ok(())
    }

    fn check_path(&self, state: &State, found: &mut Vec<Finding>) -> Result<(), String> {
        if state.find(OWN_ID).is_none() {
            return Ok(());
        }
        let entry = self.path_entry();
        if !has_entry(self.ports.user_path.read()?.as_ref(), &entry) {
            let fix = Change::AddToPath { entry: entry.text };
            found.push(finding(texts::NOT_ON_PATH.to_string(), Some(fix)));
        }
        Ok(())
    }

    /// Half unpacked folders and versions nobody registered.
    fn check_folders(&self, state: &State, found: &mut Vec<Finding>) -> Result<(), String> {
        for id in self.ports.files.list(&self.layout.apps())? {
            let app = state.find(&id);
            for name in self.ports.files.list(&self.layout.app_dir(&id))? {
                let relative = format!(r"{}\{name}", relative_app(&id));
                if state.pending_removal.contains(&relative) {
                    continue;
                }
                let fix = Change::RemoveFolder {
                    relative: relative.clone(),
                };
                if name.ends_with(".tmp") {
                    found.push(finding(texts::left_over(&relative), Some(fix)));
                } else if let Ok(version) = Version::parse(&name) {
                    let kept =
                        app.is_some_and(|a| [Some(a.version), a.previous].contains(&Some(version)));
                    if !kept {
                        let fix = app.map(|_| fix);
                        let relative = relative_version(&id, version);
                        found.push(finding(texts::not_registered(&relative), fix));
                    }
                }
            }
        }
        Ok(())
    }

    fn check_downloads(&self, found: &mut Vec<Finding>) -> Result<(), String> {
        for name in self.ports.files.list(&self.layout.downloads())? {
            let relative = format!(r"cli\downloads\{name}");
            let fix = Change::RemoveFolder {
                relative: relative.clone(),
            };
            found.push(finding(texts::left_over(&relative), Some(fix)));
        }
        Ok(())
    }
}
