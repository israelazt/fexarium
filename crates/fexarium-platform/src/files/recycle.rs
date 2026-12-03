//! The Recycle Bin: the only way data of an app ever leaves.

use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::UI::Shell::{
    SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE,
    SHFILEOPSTRUCTW,
};

use fexarium_domain::texts;

use crate::wide::wide;

pub fn recycle(path: &Path) -> Result<(), String> {
    let shown = path.to_string_lossy();
    if !path.is_absolute() {
        return Err(texts::refused_outside(&shown));
    }
    // A list of paths: each ends in a zero and the list in another.
    let mut from = wide(path);
    from.push(0);
    let flags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI;
    let mut operation = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: u16::try_from(flags.0).map_err(|e| e.to_string())?,
        ..Default::default()
    };
    // SAFETY: `operation` is complete and `from` is doubly terminated and outlives it.
    let code = unsafe { SHFileOperationW(&mut operation) };
    if code != 0 || operation.fAnyOperationsAborted.as_bool() {
        return Err(texts::io_failed(
            texts::verb::recycle(),
            &shown,
            &code.to_string(),
        ));
    }
    Ok(())
}
