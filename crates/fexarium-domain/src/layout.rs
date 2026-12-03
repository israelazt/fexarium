//! Where everything of fexarium lives (decision D7). Every path comes from here.

use std::path::{Component, Path, PathBuf};

use crate::names;
use crate::version::Version;

/// The three places fexarium writes in. Data, not a port: services receive them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    /// `%LOCALAPPDATA%\Fexarium`, or a folder of the sandbox.
    pub root: PathBuf,
    /// The `Programs` folder of the Start menu.
    pub start_menu: PathBuf,
    /// The temporary folder.
    pub temp: PathBuf,
    /// How `root` is written with variables, to put in the `PATH` of the user.
    /// `None` writes the absolute path.
    pub portable_root: Option<String>,
}

/// Name of the folder of the family in the Start menu.
const SHORTCUTS: &str = "Fexarium";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    places: Places,
}

impl Layout {
    pub fn new(places: Places) -> Self {
        Self { places }
    }

    pub fn root(&self) -> &Path {
        &self.places.root
    }

    pub fn temp(&self) -> &Path {
        &self.places.temp
    }

    pub fn apps(&self) -> PathBuf {
        self.root().join("apps")
    }

    pub fn app_dir(&self, id: &str) -> PathBuf {
        self.apps().join(id)
    }

    pub fn version_dir(&self, id: &str, version: Version) -> PathBuf {
        self.app_dir(id).join(version.to_string())
    }

    /// Where a version is unpacked and checked before it exists.
    pub fn staging_dir(&self, id: &str, version: Version) -> PathBuf {
        self.app_dir(id).join(format!("{version}.tmp"))
    }

    /// The junction to the active version.
    pub fn current(&self, id: &str) -> PathBuf {
        self.app_dir(id).join("current")
    }

    pub fn bin(&self) -> PathBuf {
        self.root().join("bin")
    }

    pub fn shim_exe(&self, command: &str) -> PathBuf {
        self.bin().join(format!("{command}.exe"))
    }

    pub fn shim_file(&self, command: &str) -> PathBuf {
        self.bin().join(format!("{command}.shim"))
    }

    pub fn cli(&self) -> PathBuf {
        self.root().join("cli")
    }

    pub fn state_file(&self) -> PathBuf {
        self.cli().join("installed.json")
    }

    /// What the user chose, such as the language.
    pub fn settings_file(&self) -> PathBuf {
        self.cli().join("settings.json")
    }

    pub fn catalog_cache(&self) -> PathBuf {
        self.cli().join("catalog.json")
    }

    pub fn downloads(&self) -> PathBuf {
        self.cli().join("downloads")
    }

    pub fn log_file(&self) -> PathBuf {
        self.cli().join("fexarium.log")
    }

    pub fn lock_file(&self) -> PathBuf {
        self.cli().join("lock")
    }

    pub fn shortcuts_dir(&self) -> PathBuf {
        self.places.start_menu.join(SHORTCUTS)
    }

    pub fn shortcut(&self, name: &str) -> PathBuf {
        self.shortcuts_dir().join(format!("{name}.lnk"))
    }

    /// The text of the entry of the `PATH`, with variables when it can.
    pub fn path_entry_text(&self) -> String {
        match &self.places.portable_root {
            Some(root) => format!(r"{root}\bin"),
            None => self.bin().to_string_lossy().into_owned(),
        }
    }

    /// The data folder of an app: the family folder is the root, so in a sandbox it
    /// stays inside the sandbox.
    pub fn data_dir(&self, name: &str) -> PathBuf {
        self.root().join(name)
    }

    /// Where programs that are running go when fexarium removes itself.
    pub fn removed_dir(&self, pid: u32) -> PathBuf {
        self.temp().join(format!("fexarium-removed-{pid}"))
    }

    /// A path of `pending_removal`, relative to the root. `None` when it is not safe.
    pub fn from_relative(&self, relative: &str) -> Option<PathBuf> {
        let parts = names::safe_relative_path(relative)?;
        Some(
            parts
                .iter()
                .fold(self.places.root.clone(), |p, part| p.join(part)),
        )
    }

    /// Whether `path` is somewhere fexarium may remove: the root or below it, the folder
    /// of its shortcuts or below it, or below (not equal to) the temporary folder.
    pub fn is_inside(&self, path: &Path) -> bool {
        if path.components().any(|c| c == Component::ParentDir) {
            return false;
        }
        path.starts_with(self.root())
            || path.starts_with(self.shortcuts_dir())
            || (path.starts_with(self.temp()) && path != self.temp())
    }
}

/// The settings, seen from a `.shim` file: it is in `bin`, next to `cli`.
pub fn settings_beside(shim_file: &Path) -> Option<PathBuf> {
    let root = shim_file.parent()?.parent()?;
    Some(root.join("cli").join("settings.json"))
}

/// The relative path of a version folder, as `pending_removal` writes it.
pub fn relative_version(id: &str, version: Version) -> String {
    format!(r"apps\{id}\{version}")
}

/// The relative path of the folder of an app.
pub fn relative_app(id: &str) -> String {
    format!(r"apps\{id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(portable: Option<&str>) -> Layout {
        let base = PathBuf::from("base");
        Layout::new(Places {
            root: base.join("root"),
            start_menu: base.join("start"),
            temp: base.join("temp"),
            portable_root: portable.map(str::to_string),
        })
    }

    #[test]
    fn every_layout_path_is_inside_the_root_or_the_start_menu() {
        let l = layout(None);
        let v = Version::new(1, 2, 3);
        let all = [
            l.apps(),
            l.app_dir("a"),
            l.version_dir("a", v),
            l.staging_dir("a", v),
            l.current("a"),
            l.bin(),
            l.shim_exe("a"),
            l.shim_file("a"),
            l.cli(),
            l.state_file(),
            l.settings_file(),
            l.catalog_cache(),
            l.downloads(),
            l.log_file(),
            l.lock_file(),
            l.data_dir("A"),
        ];
        for path in all {
            assert!(path.starts_with(l.root()) && l.is_inside(&path), "{path:?}");
        }
        let shortcut = l.shortcut("A");
        assert!(shortcut.starts_with(l.shortcuts_dir()) && l.is_inside(&shortcut));
        assert!(l.is_inside(&l.removed_dir(7)));
    }

    #[test]
    fn the_places_themselves_and_what_climbs_out_are_not_removable() {
        let l = layout(None);
        let base = PathBuf::from("base");
        for path in [
            base.clone(),
            base.join("start"),
            base.join("start").join("Other.lnk"),
            base.join("temp"),
            l.root().join("..").join("x"),
            base.join("rootx"),
        ] {
            assert!(!l.is_inside(&path), "{path:?}");
        }
    }

    #[test]
    fn the_path_entry_uses_variables_only_for_the_real_root() {
        let real = layout(Some(r"%LOCALAPPDATA%\Fexarium"));
        assert_eq!(real.path_entry_text(), r"%LOCALAPPDATA%\Fexarium\bin");
        let sandbox = layout(None);
        assert_eq!(sandbox.path_entry_text(), sandbox.bin().to_string_lossy());
    }

    #[test]
    fn a_shim_finds_the_settings_next_to_its_folder() {
        let l = layout(None);
        assert_eq!(settings_beside(&l.shim_file("a")), Some(l.settings_file()));
    }

    #[test]
    fn a_relative_removal_stays_below_the_root() {
        let l = layout(None);
        let version = relative_version("a", Version::new(1, 0, 0));
        assert_eq!(
            l.from_relative(&version),
            Some(l.version_dir("a", Version::new(1, 0, 0)))
        );
        assert_eq!(l.from_relative(&relative_app("a")), Some(l.app_dir("a")));
        for bad in [r"..\x", r"C:\x", r"\x", ""] {
            assert_eq!(l.from_relative(bad), None, "{bad}");
        }
    }
}
