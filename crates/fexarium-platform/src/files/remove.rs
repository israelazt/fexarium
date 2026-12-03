//! Removing, without ever going through a link.

use std::fs::{self, Metadata};
use std::io::{Error, ErrorKind};
use std::os::windows::fs::MetadataExt;
use std::path::Path;

use fexarium_domain::layout::Layout;
use fexarium_domain::texts;

use super::retry::retrying;

const REPARSE_POINT: u32 = 0x400;
const DIRECTORY: u32 = 0x10;

fn is_link(found: &Metadata) -> bool {
    found.file_attributes() & REPARSE_POINT != 0
}

/// Whether there is a junction or another reparse point at `path`.
pub fn is_reparse(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|found| is_link(&found))
}

/// Refuses what is outside the places of fexarium, a link, or something reached through
/// a link below the root.
pub fn may_remove(layout: &Layout, path: &Path) -> Result<(), String> {
    let shown = path.to_string_lossy();
    if !layout.is_inside(path) {
        return Err(texts::refused_outside(&shown));
    }
    let through = path
        .ancestors()
        .skip(1)
        .take_while(|a| layout.is_inside(a) && *a != layout.root())
        .any(is_reparse);
    if through || is_reparse(path) {
        return Err(texts::refused_link(&shown));
    }
    Ok(())
}

/// Removes a file or a folder with everything inside. A link found inside is removed
/// itself; what it leads to is not touched. Fine when there is nothing.
pub fn remove_tree(path: &Path) -> Result<(), Error> {
    let found = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        found => found?,
    };
    let folder = found.file_attributes() & DIRECTORY != 0;
    if folder && !is_link(&found) {
        for entry in fs::read_dir(path)? {
            remove_tree(&entry?.path())?;
        }
    }
    retrying(|| {
        if folder {
            fs::remove_dir(path)
        } else {
            fs::remove_file(path)
        }
    })
}
