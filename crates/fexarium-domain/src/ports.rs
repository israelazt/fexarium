//! What the services need from the system, said by what they need and not by how Windows
//! gives it. The real adapters live in `fexarium-platform`; the tests use fakes.
//! Every error says what failed and the code of the system.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::user_path::PathValue;

/// Time.
pub trait Clock {
    /// Time since an arbitrary start; only differences mean something.
    fn monotonic(&self) -> Duration;
    /// Waits.
    fn sleep(&self, time: Duration);
    /// Seconds since 1970.
    fn unix_now(&self) -> u64;
}

/// What an address answers when its redirect is not followed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Redirect {
    To(String),
    NotFound,
    /// Any other status code.
    Other(u16),
}

/// What a download brought.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Downloaded {
    pub bytes: u64,
    pub sha256: [u8; 32],
}

/// Public addresses on the web. Nothing is cached here.
pub trait Web {
    /// Where `url` redirects, without following it.
    fn redirect_of(&self, url: &str) -> Result<Redirect, String>;
    /// A small text. `Ok(None)` when it is not there. Refuses more than `max_bytes`.
    fn text(&self, url: &str, max_bytes: u64) -> Result<Option<String>, String>;
    /// Streams `url` into `dest` while hashing it, following redirects. A failed
    /// download leaves no file. `progress(done, total)`.
    fn download(
        &self,
        url: &str,
        dest: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<Downloaded, String>;
}

/// The exclusive right to change what fexarium installed, until dropped.
pub trait LockGuard {}

/// Files and folders inside the places fexarium owns, and the zips it downloaded.
pub trait Files {
    /// `None` when there is no file.
    fn read_text(&self, path: &Path) -> Result<Option<String>, String>;
    /// The first `max` bytes of a file, or all of a shorter one.
    fn read_head(&self, path: &Path, max: usize) -> Result<Vec<u8>, String>;
    /// Replaces the whole file at once, creating the folders above it.
    fn write_atomic(&self, path: &Path, text: &str) -> Result<(), String>;
    fn exists(&self, path: &Path) -> bool;
    /// The names in a folder, sorted; none when there is no folder.
    fn list(&self, dir: &Path) -> Result<Vec<String>, String>;
    /// With the folders above; fine when it is there already.
    fn create_dir(&self, path: &Path) -> Result<(), String>;
    /// Never over something that is there.
    fn rename(&self, from: &Path, to: &Path) -> Result<(), String>;
    fn copy(&self, from: &Path, to: &Path) -> Result<(), String>;
    /// Puts a copy of `from` at `to` even if `to` is a running program.
    fn replace_in_use(&self, from: &Path, to: &Path) -> Result<(), String>;
    /// Removes a file or a real folder with everything inside; fine when there is
    /// nothing. Refuses outside the places of fexarium and refuses junctions.
    fn remove(&self, path: &Path) -> Result<(), String>;
    /// Unpacks a zip into an empty folder, or nothing at all if a name is not safe.
    /// The names written.
    fn extract_zip(&self, zip: &Path, dest: &Path) -> Result<Vec<String>, String>;
    /// Sends to the Recycle Bin.
    fn recycle(&self, path: &Path) -> Result<(), String>;
    /// Fails when another order holds it.
    fn lock(&self) -> Result<Box<dyn LockGuard>, String>;
}

/// What a shortcut of the Start menu says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutSpec {
    pub target: PathBuf,
    pub workdir: PathBuf,
    pub description: String,
}

/// The junction `current` and the shortcuts of the Start menu.
pub trait Links {
    /// Creates the junction, or moves the one that is there.
    fn point_junction(&self, link: &Path, target: &Path) -> Result<(), String>;
    /// `None` when there is no junction there.
    fn junction_target(&self, link: &Path) -> Result<Option<PathBuf>, String>;
    /// Removes the junction, never what it leads to; fine when there is none.
    fn remove_junction(&self, link: &Path) -> Result<(), String>;
    /// Creating the folders above it.
    fn write_shortcut(&self, lnk: &Path, shortcut: &ShortcutSpec) -> Result<(), String>;
    /// `None` when there is no shortcut there.
    fn shortcut_target(&self, lnk: &Path) -> Result<Option<PathBuf>, String>;
    fn remove_shortcut(&self, lnk: &Path) -> Result<(), String>;
}

/// The `PATH` of the user, read and written exactly.
pub trait UserPath {
    fn read(&self) -> Result<Option<PathValue>, String>;
    fn write(&self, value: &PathValue) -> Result<(), String>;
    /// Tells the running programs that the environment changed.
    fn announce(&self) -> Result<(), String>;
}

/// A process whose program is in a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    pub pid: u32,
    pub image: String,
}

/// What a program answered when asked whether it works.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOutput {
    pub code: i32,
    pub first_line: String,
}

/// Programs: who runs from a folder, closing them politely and the install check.
pub trait Programs {
    fn running_from(&self, folder: &Path) -> Result<Vec<Running>, String>;
    /// Asks their windows to close and waits; the ones still open. Never kills.
    fn close(&self, pids: &[u32], wait: Duration) -> Result<Vec<u32>, String>;
    /// Runs a program without a window. One that does not end in time is stopped and
    /// is an error.
    fn run_check(
        &self,
        exe: &Path,
        args: &[String],
        workdir: &Path,
        timeout: Duration,
    ) -> Result<CheckOutput, String>;
}

/// Facts of this machine.
pub trait Machine {
    fn os_build(&self) -> Result<u32, String>;
    fn is_elevated(&self) -> Result<bool, String>;
    /// The regional locale of the user, such as `es-MX`.
    fn locale(&self) -> Result<String, String>;
}

/// What the user should see while an order works; not part of its result.
pub trait Notices {
    fn warn(&self, text: &str);
    fn progress(&self, what: &str, done: u64, total: Option<u64>);
}
