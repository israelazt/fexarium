//! How each change is taken back. Every undo can run when its change was only half done
//! or not done at all.

use std::path::{Path, PathBuf};

use fexarium_domain::ports::ShortcutSpec;
use fexarium_domain::user_path::PathValue;

use super::Applier;

pub enum Undo {
    /// Move `to` back to `from`.
    Rename {
        from: PathBuf,
        to: PathBuf,
    },
    /// Lead the junction where it led, or take it away.
    Junction {
        link: PathBuf,
        old: Option<PathBuf>,
    },
    /// Put back the shim that was there, or take it away.
    Shim {
        command: String,
        old: Option<String>,
    },
    Shortcut {
        path: PathBuf,
        old: Option<ShortcutSpec>,
    },
    Path(Option<PathValue>),
    /// The text of the state file.
    State(Option<String>),
}

impl Applier<'_> {
    pub(super) fn undo(&self, undo: Undo) -> Result<(), String> {
        let ports = &self.services.ports;
        match undo {
            Undo::Rename { from, to } => self.move_back(&from, &to),
            Undo::Junction {
                link,
                old: Some(old),
            } => ports.links.point_junction(&link, &old),
            Undo::Junction { link, old: None } => ports.links.remove_junction(&link),
            Undo::Shim { command, old } => self.restore_shim(&command, old.as_deref()),
            Undo::Shortcut {
                path,
                old: Some(old),
            } => ports.links.write_shortcut(&path, &old),
            Undo::Shortcut { path, old: None } => {
                ports.links.remove_shortcut(&path)?;
                self.services.tidy_shortcuts();
                Ok(())
            }
            Undo::Path(old) => self.restore_path(old),
            Undo::State(Some(text)) => ports
                .files
                .write_atomic(&self.services.layout.state_file(), &text),
            Undo::State(None) => ports.files.remove(&self.services.layout.state_file()),
        }
    }

    fn move_back(&self, from: &Path, to: &Path) -> Result<(), String> {
        let files = &self.services.ports.files;
        if files.exists(to) && !files.exists(from) {
            files.rename(to, from)?;
        }
        Ok(())
    }

    fn restore_shim(&self, command: &str, old: Option<&str>) -> Result<(), String> {
        let (files, layout) = (&self.services.ports.files, &self.services.layout);
        let (exe, file) = (layout.shim_exe(command), layout.shim_file(command));
        let Some(text) = old else {
            files.remove(&exe)?;
            return files.remove(&file);
        };
        // The shim of the program that runs: the one the old version had.
        let running = self.services.host.exe_dir.join(super::SHIM_EXE);
        files.replace_in_use(&running, &exe)?;
        files.write_atomic(&file, text)
    }

    fn restore_path(&self, old: Option<PathValue>) -> Result<(), String> {
        let user_path = &self.services.ports.user_path;
        // A value that was not there is left empty: the port cannot delete it.
        let old = old.unwrap_or(PathValue {
            expand: true,
            text: String::new(),
        });
        if user_path.read()?.as_ref() != Some(&old) {
            user_path.write(&old)?;
            self.services.announce();
        }
        Ok(())
    }
}
