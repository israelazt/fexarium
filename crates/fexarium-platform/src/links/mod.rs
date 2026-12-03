//! The junction `current` of each app and the shortcuts of the Start menu.

mod junction;
mod reparse;
mod shortcut;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use fexarium_domain::ports::{Links, ShortcutSpec};

#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsLinks;

impl Links for WindowsLinks {
    fn point_junction(&self, link: &Path, target: &Path) -> Result<(), String> {
        junction::point(link, target)
    }

    fn junction_target(&self, link: &Path) -> Result<Option<PathBuf>, String> {
        junction::read(link)
    }

    fn remove_junction(&self, link: &Path) -> Result<(), String> {
        junction::remove(link)
    }

    fn write_shortcut(&self, lnk: &Path, spec: &ShortcutSpec) -> Result<(), String> {
        shortcut::write(lnk, spec)
    }

    fn shortcut_target(&self, lnk: &Path) -> Result<Option<PathBuf>, String> {
        shortcut::read(lnk)
    }

    fn remove_shortcut(&self, lnk: &Path) -> Result<(), String> {
        shortcut::remove(lnk)
    }
}
