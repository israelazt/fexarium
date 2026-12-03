//! One function for each change that can be taken back. Preconditions are checked before
//! the undo is noted; after that, the change runs.

use std::path::PathBuf;

use fexarium_domain::layout::relative_version;
use fexarium_domain::names;
use fexarium_domain::plan::{Change, Plan};
use fexarium_domain::ports::ShortcutSpec;
use fexarium_domain::shim::{ShimFile, Subsystem};
use fexarium_domain::state::{InstalledApp, State};
use fexarium_domain::texts;
use fexarium_domain::user_path::{path_with, path_without, PathValue};
use fexarium_domain::version::Version;

use super::undo::Undo;
use super::Applier;

impl Applier<'_> {
    pub(super) fn step(
        &self,
        change: &Change,
        plan: &Plan,
        journal: &mut Vec<Undo>,
    ) -> Result<(), String> {
        match change {
            Change::Extract { id, version } => self.extract(id, *version, journal),
            Change::Activate { id, version } => self.activate(id, *version, journal),
            Change::WriteShim {
                id,
                command,
                target,
            } => {
                let shim = self.shim_of(&plan.state, id, command, target)?;
                self.write_shim(command, &shim, journal)
            }
            Change::RemoveShim { id, command } => self.remove_shim(id, command, journal),
            Change::WriteShortcut {
                id,
                name,
                target,
                description,
            } => {
                let spec = self.services.shortcut_spec(id, target, description)?;
                self.write_shortcut(name, &spec, journal)
            }
            Change::RemoveShortcut { id, name } => self.remove_shortcut(id, name, journal),
            Change::RemoveJunction { id } => self.remove_junction(id, journal),
            Change::AddToPath { entry } => self.change_path(entry, true, journal),
            Change::RemoveFromPath { entry } => self.change_path(entry, false, journal),
            Change::SaveState => self.save(&plan.state, journal),
            Change::RemoveFolder { .. } | Change::RecycleData { .. } => Ok(()),
        }
    }

    fn extract(&self, id: &str, version: Version, journal: &mut Vec<Undo>) -> Result<(), String> {
        let (files, layout) = (&self.services.ports.files, &self.services.layout);
        let from = layout.staging_dir(id, version);
        let to = layout.version_dir(id, version);
        if files.exists(&to) {
            // Only what an earlier order could not remove may be removed now.
            let relative = relative_version(id, version);
            let pending = |p: &String| relative.starts_with(p.as_str());
            if !self.before.pending_removal.iter().any(pending) {
                return Err(texts::folder_not_registered(&relative));
            }
            files.remove(&to)?;
        }
        journal.push(Undo::Rename {
            from: from.clone(),
            to: to.clone(),
        });
        files.rename(&from, &to)
    }

    fn activate(&self, id: &str, version: Version, journal: &mut Vec<Undo>) -> Result<(), String> {
        let (links, layout) = (&self.services.ports.links, &self.services.layout);
        let link = layout.current(id);
        let old = links.junction_target(&link)?;
        journal.push(Undo::Junction {
            link: link.clone(),
            old,
        });
        links.point_junction(&link, &layout.version_dir(id, version))
    }

    fn remove_junction(&self, id: &str, journal: &mut Vec<Undo>) -> Result<(), String> {
        let links = &self.services.ports.links;
        let link = self.services.layout.current(id);
        let old = links.junction_target(&link)?;
        journal.push(Undo::Junction {
            link: link.clone(),
            old,
        });
        links.remove_junction(&link)
    }

    fn shim_of(
        &self,
        state: &State,
        id: &str,
        command: &str,
        target: &str,
    ) -> Result<ShimFile, String> {
        let kind = state
            .find(id)
            .and_then(|a| a.commands.iter().find(|c| c.name == command))
            .map_or_else(Subsystem::default, |c| c.kind);
        Ok(ShimFile {
            target: self
                .services
                .through_current(id, target)?
                .to_string_lossy()
                .into_owned(),
            kind,
        })
    }

    fn write_shim(
        &self,
        command: &str,
        shim: &ShimFile,
        journal: &mut Vec<Undo>,
    ) -> Result<(), String> {
        let (files, layout) = (&self.services.ports.files, &self.services.layout);
        let file = layout.shim_file(command);
        let old = files.read_text(&file)?;
        files.create_dir(&layout.bin())?;
        journal.push(Undo::Shim {
            command: command.to_string(),
            old,
        });
        files.replace_in_use(&self.shim, &layout.shim_exe(command))?;
        files.write_atomic(&file, &shim.to_text())
    }

    fn remove_shim(&self, id: &str, command: &str, journal: &mut Vec<Undo>) -> Result<(), String> {
        let (files, layout) = (&self.services.ports.files, &self.services.layout);
        let (exe, file) = (layout.shim_exe(command), layout.shim_file(command));
        let old = files.read_text(&file)?;
        if let Some(text) = &old {
            if !self.services.shim_leads_into(text, id) {
                self.services
                    .warn(&texts::changed_outside(&format!(r"bin\{command}")));
                return Ok(());
            }
        }
        journal.push(Undo::Shim {
            command: command.to_string(),
            old,
        });
        match &self.aside {
            Some(folder) if files.exists(&exe) => self.move_aside(&exe, folder, journal)?,
            _ => files.remove(&exe)?,
        }
        files.remove(&file)
    }

    fn move_aside(
        &self,
        exe: &std::path::Path,
        folder: &std::path::Path,
        journal: &mut Vec<Undo>,
    ) -> Result<(), String> {
        let files = &self.services.ports.files;
        let name = exe.file_name().ok_or(texts::no_name())?;
        let to = folder.join(name);
        journal.push(Undo::Rename {
            from: exe.to_path_buf(),
            to: to.clone(),
        });
        // Where it cannot be moved (another drive) it stays, and is named at the end.
        let moved = files
            .create_dir(folder)
            .and_then(|()| files.rename(exe, &to));
        if let Err(error) = moved {
            self.services.warn(&error);
        }
        Ok(())
    }

    fn write_shortcut(
        &self,
        name: &str,
        spec: &ShortcutSpec,
        journal: &mut Vec<Undo>,
    ) -> Result<(), String> {
        let path = self.services.layout.shortcut(name);
        let old = self.old_shortcut(name);
        journal.push(Undo::Shortcut {
            path: path.clone(),
            old,
        });
        self.services.ports.links.write_shortcut(&path, spec)
    }

    /// What a registered shortcut said before this plan.
    fn old_shortcut(&self, name: &str) -> Option<ShortcutSpec> {
        let app = self.before.owner_of_shortcut(name)?;
        let found = app
            .manifest
            .shortcuts
            .iter()
            .find(|s| s.name.to_lowercase() == name.to_lowercase())?;
        self.services
            .shortcut_spec(&app.id, &found.target, &app.manifest.description)
            .ok()
    }

    fn remove_shortcut(&self, id: &str, name: &str, journal: &mut Vec<Undo>) -> Result<(), String> {
        let links = &self.services.ports.links;
        let path = self.services.layout.shortcut(name);
        let Some(target) = links.shortcut_target(&path)? else {
            return Ok(());
        };
        if !target.starts_with(self.services.layout.app_dir(id)) {
            self.services
                .warn(&texts::changed_outside(&texts::the_shortcut(name)));
            return Ok(());
        }
        journal.push(Undo::Shortcut {
            path: path.clone(),
            old: self.old_shortcut(name),
        });
        links.remove_shortcut(&path)
    }

    fn change_path(&self, entry: &str, add: bool, journal: &mut Vec<Undo>) -> Result<(), String> {
        let user_path = &self.services.ports.user_path;
        let current = user_path.read()?;
        let entry = self.services.path_entry_of(entry);
        let new: Option<PathValue> = if add {
            path_with(current.as_ref(), &entry)
        } else {
            path_without(current.as_ref(), &entry)
        };
        let Some(new) = new else {
            if !add {
                self.services.warn(texts::path_entry_not_found());
            }
            return Ok(());
        };
        journal.push(Undo::Path(current));
        user_path.write(&new)?;
        if user_path.read()?.as_ref() != Some(&new) {
            return Err(texts::path_not_written().to_string());
        }
        self.services.announce();
        Ok(())
    }

    fn save(&self, state: &State, journal: &mut Vec<Undo>) -> Result<(), String> {
        let old = self
            .services
            .ports
            .files
            .read_text(&self.services.layout.state_file())?;
        journal.push(Undo::State(old));
        self.services.save_state(state)
    }
}

impl crate::services::Services {
    /// A path of a manifest as it is reached through the junction `current`.
    pub fn through_current(&self, id: &str, relative: &str) -> Result<PathBuf, String> {
        let parts = names::safe_relative_path(relative)
            .ok_or_else(|| texts::bad_field("path", relative))?;
        Ok(parts
            .iter()
            .fold(self.layout.current(id), |p, part| p.join(part)))
    }

    pub fn shortcut_spec(
        &self,
        id: &str,
        target: &str,
        description: &str,
    ) -> Result<ShortcutSpec, String> {
        Ok(ShortcutSpec {
            target: self.through_current(id, target)?,
            workdir: self.layout.current(id),
            description: description.to_string(),
        })
    }

    /// Whether every command of the app has its shim, saying what the state says.
    pub fn shims_are_right(&self, app: &InstalledApp) -> bool {
        app.manifest
            .commands
            .iter()
            .all(|c| self.shim_is_right(app, &c.name, &c.path))
    }

    pub fn shim_is_right(&self, app: &InstalledApp, command: &str, target: &str) -> bool {
        let text = self.ports.files.read_text(&self.layout.shim_file(command));
        let found = text.ok().flatten().and_then(|t| ShimFile::parse(&t));
        let wanted = self.through_current(&app.id, target);
        self.ports.files.exists(&self.layout.shim_exe(command))
            && found.zip(wanted.ok()).is_some_and(|(shim, wanted)| {
                std::path::Path::new(&shim.target) == wanted
                    && app
                        .commands
                        .iter()
                        .any(|c| c.name == command && c.kind == shim.kind)
            })
    }

    /// Whether the text of a `.shim` leads into the folder of the app.
    pub fn shim_leads_into(&self, text: &str, id: &str) -> bool {
        ShimFile::parse(text)
            .is_some_and(|s| std::path::Path::new(&s.target).starts_with(self.layout.app_dir(id)))
    }
}
