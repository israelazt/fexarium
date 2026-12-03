//! Where fexarium writes: the real places of the user, or all of it inside a folder of
//! tests (decision D11).

use std::fs;
use std::path::{Path, PathBuf};

use windows::core::{GUID, PWSTR};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    FOLDERID_LocalAppData, FOLDERID_Programs, SHGetKnownFolderPath, KF_FLAG_DEFAULT,
};

use fexarium_domain::layout::Places;
use fexarium_domain::texts;

use crate::paths::long_form;

/// The folder of the family, and how it is written in the `PATH` of the user.
const FAMILY: &str = "Fexarium";
const PORTABLE: &str = r"%LOCALAPPDATA%\Fexarium";

/// A string the shell allocated, freed once.
struct ShellText(PWSTR);

impl Drop for ShellText {
    fn drop(&mut self) {
        // SAFETY: the shell allocated it with the COM allocator and it is freed only here.
        unsafe { CoTaskMemFree(Some(self.0 .0.cast_const().cast())) }
    }
}

fn known(folder: &GUID, name: &str) -> Result<PathBuf, String> {
    let failed = |why: String| texts::system_failed(&texts::find_folder(name), &why);
    // SAFETY: the identifier is a constant of the shell; the string returned is owned.
    let found = unsafe { SHGetKnownFolderPath(folder, KF_FLAG_DEFAULT, None) }
        .map(ShellText)
        .map_err(|e| failed(e.to_string()))?;
    // SAFETY: on success the string is terminated and lives until `found` drops.
    let text = unsafe { found.0.to_string() }.map_err(|e| failed(e.to_string()))?;
    Ok(PathBuf::from(text))
}

pub fn real_places() -> Result<Places, String> {
    Ok(Places {
        root: known(&FOLDERID_LocalAppData, "LocalAppData")?.join(FAMILY),
        start_menu: known(&FOLDERID_Programs, "Programs")?,
        temp: std::env::temp_dir(),
        portable_root: Some(PORTABLE.to_string()),
    })
}

/// Everything inside `dir`, which is created.
pub fn sandbox_places(dir: &Path) -> Result<Places, String> {
    let failed = |e: std::io::Error| {
        texts::io_failed(
            texts::verb::create(),
            &dir.to_string_lossy(),
            &e.to_string(),
        )
    };
    fs::create_dir_all(dir).map_err(failed)?;
    let dir = long_form(&std::path::absolute(dir).map_err(failed)?);
    Ok(Places {
        root: dir.join("root"),
        start_menu: dir.join("start"),
        temp: dir.join("temp"),
        portable_root: None,
    })
}

#[cfg(test)]
mod tests {
    use fexarium_domain::layout::Layout;

    use super::*;
    use crate::scratch::Scratch;

    #[test]
    fn the_sandbox_puts_everything_under_its_folder() {
        let scratch = Scratch::new("sandbox");
        let dir = scratch.0.join("box");
        let layout = Layout::new(sandbox_places(&dir).unwrap());
        for path in [
            layout.root().to_path_buf(),
            layout.bin(),
            layout.state_file(),
            layout.shortcuts_dir(),
            layout.temp().to_path_buf(),
            layout.data_dir("App"),
            PathBuf::from(layout.path_entry_text()),
        ] {
            assert!(path.starts_with(&dir), "{}", path.display());
        }
    }

    #[test]
    fn the_real_places_are_those_of_the_user() {
        let places = real_places().unwrap();
        assert!(places.root.ends_with(FAMILY) && places.root.is_absolute());
        assert!(places.start_menu.is_absolute());
        let layout = Layout::new(places);
        assert_eq!(layout.path_entry_text(), r"%LOCALAPPDATA%\Fexarium\bin");
    }
}
