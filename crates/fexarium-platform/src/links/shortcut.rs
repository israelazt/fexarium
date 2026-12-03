//! Shortcuts of the Start menu, through the shell.

use std::fs;
use std::path::{Path, PathBuf};

use windows::core::{Interface, PCWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink, SLGP_RAWPATH};

use fexarium_domain::ports::ShortcutSpec;
use fexarium_domain::texts;

use crate::paths::same_file;
use crate::wide::wide;

/// Characters of the longest target that is read back.
const TARGET: usize = 4096;

/// COM for this thread, released once.
struct Com;

impl Com {
    fn start() -> windows::core::Result<Self> {
        // SAFETY: matched by the `Drop` of what is returned only when it succeeds.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
        Ok(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: pairs the successful `CoInitializeEx` of `start`.
        unsafe { CoUninitialize() }
    }
}

fn shell_link() -> windows::core::Result<IShellLinkW> {
    // SAFETY: COM is started on this thread by the caller.
    unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
}

fn save(lnk: &Path, spec: &ShortcutSpec) -> windows::core::Result<()> {
    // Declared first, released last: the objects must go before COM does.
    let _com = Com::start()?;
    let link = shell_link()?;
    let (target, workdir) = (wide(&spec.target), wide(&spec.workdir));
    let (description, file) = (wide(&spec.description), wide(lnk));
    let persist: IPersistFile = link.cast()?;
    // SAFETY: every string is terminated and lives through its call.
    unsafe {
        link.SetPath(PCWSTR(target.as_ptr()))?;
        link.SetWorkingDirectory(PCWSTR(workdir.as_ptr()))?;
        link.SetDescription(PCWSTR(description.as_ptr()))?;
        persist.Save(PCWSTR(file.as_ptr()), true)
    }
}

fn load(lnk: &Path) -> windows::core::Result<PathBuf> {
    let _com = Com::start()?;
    let link = shell_link()?;
    let persist: IPersistFile = link.cast()?;
    let file = wide(lnk);
    let mut path = vec![0u16; TARGET];
    // SAFETY: `file` is terminated; the buffer carries its length and no find data is
    // asked for.
    unsafe {
        persist.Load(PCWSTR(file.as_ptr()), STGM_READ)?;
        link.GetPath(&mut path, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)?;
    }
    let end = path.iter().position(|&c| c == 0).unwrap_or(path.len());
    Ok(PathBuf::from(String::from_utf16_lossy(&path[..end])))
}

fn failed(what: &str, lnk: &Path, why: impl std::fmt::Display) -> String {
    texts::io_failed(what, &lnk.to_string_lossy(), &why.to_string())
}

/// Writes the shortcut and reads back where it leads.
pub fn write(lnk: &Path, spec: &ShortcutSpec) -> Result<(), String> {
    if let Some(parent) = lnk.parent() {
        fs::create_dir_all(parent).map_err(|e| failed(texts::verb::create(), parent, e))?;
    }
    save(lnk, spec).map_err(|e| failed(texts::verb::write_shortcut(), lnk, e))?;
    match read(lnk)? {
        // The shell may give a path back in its long form.
        Some(found) if same_file(&found, &spec.target) => Ok(()),
        _ => Err(failed(
            texts::verb::write_shortcut(),
            lnk,
            texts::not_as_asked(),
        )),
    }
}

pub fn read(lnk: &Path) -> Result<Option<PathBuf>, String> {
    if !lnk.is_file() {
        return Ok(None);
    }
    load(lnk)
        .map(Some)
        .map_err(|e| failed(texts::verb::read_shortcut(), lnk, e))
}

pub fn remove(lnk: &Path) -> Result<(), String> {
    if !lnk.is_file() {
        return Ok(());
    }
    fs::remove_file(lnk).map_err(|e| failed(texts::verb::remove_shortcut(), lnk, e))
}
