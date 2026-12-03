//! The files and folders of fexarium.

mod recycle;
mod remove;
mod retry;
#[cfg(test)]
mod tests;
mod unzip;

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{Error, ErrorKind, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MOVE_FILE_FLAGS,
};

use fexarium_domain::layout::Layout;
use fexarium_domain::ports::{Files, LockGuard};
use fexarium_domain::texts;

use crate::wide::wide;
pub(crate) use remove::{is_reparse, remove_tree};
pub(crate) use retry::retrying;

const ERROR_SHARING_VIOLATION: i32 = 32;

pub struct LocalFiles {
    layout: Layout,
}

/// The lock file, open without sharing it until dropped.
struct Held(#[allow(dead_code)] File);

impl LockGuard for Held {}

fn failed(what: &str, path: &Path) -> impl Fn(Error) -> String {
    let (what, path) = (what.to_string(), path.to_string_lossy().into_owned());
    move |error| texts::io_failed(&what, &path, &error.to_string())
}

/// `MoveFileExW`, with its failure as an error of the standard library.
fn move_file(from: &Path, to: &Path, flags: MOVE_FILE_FLAGS) -> Result<(), Error> {
    let (from, to) = (wide(from), wide(to));
    retrying(|| {
        // SAFETY: both strings are terminated and live through the call.
        unsafe { MoveFileExW(PCWSTR(from.as_ptr()), PCWSTR(to.as_ptr()), flags) }
            .map_err(|e| Error::from_raw_os_error(e.code().0 & 0xFFFF))
    })
}

/// `path` with `suffix` after its whole name.
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(suffix);
    PathBuf::from(name)
}

/// Removes the copies of `to` that earlier replacements could not.
fn sweep_old(to: &Path) {
    let (Some(parent), Some(name)) = (to.parent(), to.file_name()) else {
        return;
    };
    let prefix = format!("{}.old-", name.to_string_lossy());
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(&prefix) {
            // One that still runs stays for the next time.
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Moves the program that is there out of the way; Windows allows it even while it runs.
fn set_aside(to: &Path) -> Result<PathBuf, String> {
    let aside = (1u32..)
        .map(|n| beside(to, &format!(".old-{n}")))
        .find(|p| !p.exists())
        .ok_or_else(|| texts::io_failed(texts::verb::set_aside(), &to.to_string_lossy(), ""))?;
    move_file(to, &aside, MOVE_FILE_FLAGS(0)).map_err(failed(texts::verb::set_aside(), to))?;
    Ok(aside)
}

impl LocalFiles {
    pub fn new(layout: Layout) -> Self {
        Self { layout }
    }
}

impl Files for LocalFiles {
    fn read_text(&self, path: &Path) -> Result<Option<String>, String> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(failed(texts::verb::read(), path)(error)),
        }
    }

    fn read_head(&self, path: &Path, max: usize) -> Result<Vec<u8>, String> {
        let mut head = Vec::new();
        File::open(path)
            .and_then(|file| file.take(max as u64).read_to_end(&mut head))
            .map_err(failed(texts::verb::read(), path))?;
        Ok(head)
    }

    fn write_atomic(&self, path: &Path, text: &str) -> Result<(), String> {
        let said = failed(texts::verb::write(), path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(&said)?;
        }
        let part = beside(path, ".tmp");
        let written = File::create(&part)
            .and_then(|mut file| {
                file.write_all(text.as_bytes())?;
                file.sync_all()
            })
            .and_then(|()| {
                move_file(
                    &part,
                    path,
                    MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
                )
            });
        if written.is_err() {
            let _ = fs::remove_file(&part);
        }
        written.map_err(said)
    }

    fn exists(&self, path: &Path) -> bool {
        fs::symlink_metadata(path).is_ok()
    }

    fn list(&self, dir: &Path) -> Result<Vec<String>, String> {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(failed(texts::verb::list(), dir)(error)),
        };
        let mut names = entries
            .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(failed(texts::verb::list(), dir))?;
        names.sort();
        Ok(names)
    }

    fn create_dir(&self, path: &Path) -> Result<(), String> {
        fs::create_dir_all(path).map_err(failed(texts::verb::create(), path))
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), String> {
        move_file(from, to, MOVE_FILE_FLAGS(0)).map_err(failed(texts::verb::move_to(), to))
    }

    fn copy(&self, from: &Path, to: &Path) -> Result<(), String> {
        retrying(|| fs::copy(from, to))
            .map(|_| ())
            .map_err(failed(texts::verb::copy_to(), to))
    }

    fn replace_in_use(&self, from: &Path, to: &Path) -> Result<(), String> {
        sweep_old(to);
        if !self.exists(to) {
            return self.copy(from, to);
        }
        let aside = set_aside(to)?;
        if let Err(error) = self.copy(from, to) {
            move_file(&aside, to, MOVEFILE_REPLACE_EXISTING)
                .map_err(failed(texts::verb::put_back(), to))?;
            return Err(error);
        }
        // It stays when the old program still runs; the next replacement removes it.
        let _ = fs::remove_file(&aside);
        Ok(())
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        if !self.exists(path) {
            return Ok(());
        }
        remove::may_remove(&self.layout, path)?;
        remove_tree(path).map_err(failed(texts::verb::remove(), path))
    }

    fn extract_zip(&self, zip: &Path, dest: &Path) -> Result<Vec<String>, String> {
        unzip::extract(zip, dest)
    }

    fn recycle(&self, path: &Path) -> Result<(), String> {
        remove::may_remove(&self.layout, path)?;
        recycle::recycle(path)
    }

    fn lock(&self) -> Result<Box<dyn LockGuard>, String> {
        let path = self.layout.lock_file();
        let said = failed(texts::verb::open(), &path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(&said)?;
        }
        let opened = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(&path);
        match opened {
            Ok(file) => Ok(Box::new(Held(file))),
            Err(error) if error.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => {
                Err(texts::another_order().to_string())
            }
            Err(error) => Err(said(error)),
        }
    }
}
