//! One line for each change, for `--dry-run` and for the log.

use super::Change;
use crate::texts;

impl Change {
    pub fn describe(&self) -> String {
        match self {
            Self::Extract { id, version } => texts::will_extract(id, &version.to_string()),
            Self::Activate { id, version } => texts::will_activate(id, &version.to_string()),
            Self::WriteShim { id, command, .. } => texts::will_write_command(command, id),
            Self::RemoveShim { id, command } => texts::will_remove_command(command, id),
            Self::WriteShortcut { name, .. } => texts::will_write_shortcut(name),
            Self::RemoveShortcut { name, .. } => texts::will_remove_shortcut(name),
            Self::RemoveJunction { id } => texts::will_remove_link(id),
            Self::AddToPath { entry } => texts::will_add_to_path(entry),
            Self::RemoveFromPath { entry } => texts::will_remove_from_path(entry),
            Self::SaveState => texts::will_save_state().to_string(),
            Self::RemoveFolder { relative } => texts::will_remove_folder(relative),
            Self::RecycleData { name } => texts::will_recycle(name),
        }
    }
}
