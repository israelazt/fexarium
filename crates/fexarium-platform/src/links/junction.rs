//! Junctions: a folder that leads to another, made without being administrator.

use std::ffi::{c_void, OsString};
use std::fs;
use std::io::ErrorKind;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use windows::core::PCWSTR;
use windows::Win32::Foundation::GENERIC_WRITE;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::Ioctl::{FSCTL_GET_REPARSE_POINT, FSCTL_SET_REPARSE_POINT};
use windows::Win32::System::IO::DeviceIoControl;

use fexarium_domain::texts;

use super::reparse::{mount_point, target_of};
use crate::files::{is_reparse, retrying};
use crate::handle::Owned;
use crate::wide::wide;

/// The largest reparse data the system hands back.
const REPARSE_MAX: u32 = 16 * 1024;

fn failed(what: &str, path: &Path, why: impl std::fmt::Display) -> String {
    texts::io_failed(what, &path.to_string_lossy(), &why.to_string())
}

/// The reparse point itself, not what it leads to.
fn open(path: &Path, access: u32) -> Result<Owned, String> {
    let name = wide(path);
    // SAFETY: `name` is terminated and lives through the call.
    let handle = unsafe {
        CreateFileW(
            PCWSTR(name.as_ptr()),
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            None,
        )
    };
    handle
        .map(Owned)
        .map_err(|e| failed(texts::verb::open(), path, e))
}

fn set_target(link: &Path, target: &Path) -> Result<(), String> {
    let units: Vec<u16> = target.as_os_str().encode_wide().collect();
    let data = mount_point(&units)
        .ok_or_else(|| failed(texts::verb::link(), link, texts::path_too_long()))?;
    let size = u32::try_from(data.len()).map_err(|e| failed(texts::verb::link(), link, e))?;
    let handle = open(link, GENERIC_WRITE.0)?;
    // SAFETY: the input is `data`, as long as `size`; there is no output.
    unsafe {
        DeviceIoControl(
            handle.0,
            FSCTL_SET_REPARSE_POINT,
            Some(data.as_ptr().cast::<c_void>()),
            size,
            None,
            0,
            None,
            None,
        )
    }
    .map_err(|e| failed(texts::verb::link(), link, e))
}

pub fn read(link: &Path) -> Result<Option<PathBuf>, String> {
    if !is_reparse(link) {
        return Ok(None);
    }
    let handle = open(link, 0)?;
    let mut data = vec![0u8; REPARSE_MAX as usize];
    let mut returned = 0u32;
    // SAFETY: the output is `data`, as long as the size passed.
    unsafe {
        DeviceIoControl(
            handle.0,
            FSCTL_GET_REPARSE_POINT,
            None,
            0,
            Some(data.as_mut_ptr().cast::<c_void>()),
            REPARSE_MAX,
            Some(&mut returned),
            None,
        )
    }
    .map_err(|e| failed(texts::verb::read_link(), link, e))?;
    let found = data.get(..returned as usize).and_then(target_of);
    Ok(found.map(|units| PathBuf::from(OsString::from_wide(&units))))
}

/// Removes the junction itself. Anything else that is there is left.
pub fn remove(link: &Path) -> Result<(), String> {
    match fs::symlink_metadata(link) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        _ if !is_reparse(link) => Err(texts::not_a_link(&link.to_string_lossy())),
        _ => retrying(|| fs::remove_dir(link))
            .map_err(|e| failed(texts::verb::remove_link(), link, e)),
    }
}

/// A new junction at a path where nothing is.
fn create(link: &Path, target: &Path) -> Result<(), String> {
    fs::create_dir(link).map_err(|e| failed(texts::verb::create(), link, e))?;
    let made = set_target(link, target);
    if made.is_err() {
        // The folder is empty and ours.
        let _ = fs::remove_dir(link);
    }
    made
}

/// Creates or moves the junction: the new one is made aside and takes the place of the
/// old, and what it leads to is read back.
pub fn point(link: &Path, target: &Path) -> Result<(), String> {
    if !target.is_absolute() || !target.is_dir() {
        return Err(failed(
            texts::verb::link_to(),
            target,
            texts::not_a_folder(),
        ));
    }
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent).map_err(|e| failed(texts::verb::create(), parent, e))?;
    }
    let mut name = link.as_os_str().to_owned();
    name.push(".new");
    let next = PathBuf::from(name);
    remove(&next)?;
    create(&next, target)?;
    let moved = remove(link).and_then(|()| {
        retrying(|| fs::rename(&next, link)).map_err(|e| failed(texts::verb::place_link(), link, e))
    });
    if let Err(error) = moved {
        remove(&next)?;
        return Err(error);
    }
    match read(link)? {
        Some(found) if found == target => Ok(()),
        _ => Err(failed(texts::verb::link(), link, texts::not_as_asked())),
    }
}
