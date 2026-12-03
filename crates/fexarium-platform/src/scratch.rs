//! A folder of one test inside the temporary one, with a space and an accent in its
//! name, removed at the end without following any link.

use std::path::PathBuf;

use fexarium_domain::layout::{Layout, Places};

pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(name: &str) -> Self {
        let folder = format!("fexarium prueba ñ {} {name}", std::process::id());
        let path = std::env::temp_dir().join(folder);
        std::fs::create_dir_all(&path).unwrap();
        // The temporary folder may be written with short names; the tests compare paths.
        Self(crate::paths::long_form(&path))
    }

    /// The places of fexarium inside this folder.
    pub fn layout(&self) -> Layout {
        Layout::new(Places {
            root: self.0.join("root"),
            start_menu: self.0.join("start"),
            temp: self.0.join("temp"),
            portable_root: None,
        })
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = crate::files::remove_tree(&self.0) {
            fexarium_domain::log_warn!("a test folder stayed: {error}");
        }
    }
}
