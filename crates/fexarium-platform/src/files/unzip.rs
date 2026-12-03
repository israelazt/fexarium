//! Unpacking a release. Every name is checked before the first byte is written.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use zip::ZipArchive;

use fexarium_domain::names;
use fexarium_domain::texts;

/// The most a package may unpack to.
const MOST_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MOST_ENTRIES: usize = 10_000;

fn broken(zip: &Path, why: impl std::fmt::Display) -> String {
    texts::bad_zip(&zip.to_string_lossy(), &why.to_string())
}

fn open(zip: &Path) -> Result<ZipArchive<File>, String> {
    let file = File::open(zip).map_err(|e| broken(zip, e))?;
    ZipArchive::new(file).map_err(|e| broken(zip, e))
}

/// The names and the sizes the zip declares are all acceptable.
fn check(zip: &Path, archive: &mut ZipArchive<File>) -> Result<(), String> {
    if archive.len() > MOST_ENTRIES {
        return Err(broken(zip, texts::zip_too_big()));
    }
    let mut total = 0u64;
    for index in 0..archive.len() {
        let entry = archive.by_index_raw(index).map_err(|e| broken(zip, e))?;
        let name = entry.name().map_err(|e| broken(zip, e))?.into_owned();
        if !names::zip_entry_is_safe(&name) {
            return Err(texts::dangerous_name(&name));
        }
        total = total.saturating_add(entry.size());
    }
    if total > MOST_BYTES {
        return Err(broken(zip, texts::zip_too_big()));
    }
    Ok(())
}

/// Into an empty folder. The files written, as the zip names them.
pub fn extract(zip: &Path, dest: &Path) -> Result<Vec<String>, String> {
    let mut archive = open(zip)?;
    check(zip, &mut archive)?;
    let mut written = Vec::new();
    let mut left = MOST_BYTES;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| broken(zip, e))?;
        let name = entry.name().map_err(|e| broken(zip, e))?.into_owned();
        let is_folder = entry.is_dir();
        let target = target(dest, &name)?;
        if is_folder {
            fs::create_dir_all(&target).map_err(|e| broken(zip, e))?;
            continue;
        }
        left -= write(&mut entry, &target, left).map_err(|e| broken(zip, e))?;
        written.push(name);
    }
    Ok(written)
}

fn target(dest: &Path, name: &str) -> Result<std::path::PathBuf, String> {
    let parts = names::safe_relative_path(name.strip_suffix('/').unwrap_or(name))
        .ok_or_else(|| texts::dangerous_name(name))?;
    Ok(parts
        .iter()
        .fold(dest.to_path_buf(), |p, part| p.join(part)))
}

/// A new file, never more than `most` bytes whatever the zip declared.
fn write(from: &mut impl Read, target: &Path, most: u64) -> Result<u64, String> {
    let said = |e: io::Error| e.to_string();
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(said)?;
    }
    let mut file = File::create_new(target).map_err(said)?;
    let copied = io::copy(&mut from.take(most + 1), &mut file).map_err(said)?;
    if copied > most {
        return Err(texts::zip_too_big().to_string());
    }
    Ok(copied)
}
