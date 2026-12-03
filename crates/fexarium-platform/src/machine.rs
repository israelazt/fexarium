//! Facts of this machine.

use std::ffi::c_void;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use fexarium_domain::ports::Machine;
use fexarium_domain::texts;

use crate::handle::Owned;
use crate::registry::read_text;

const INTERNATIONAL: &str = r"Control Panel\International";
const CURRENT_VERSION: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsMachine;

fn token() -> windows::core::Result<Owned> {
    let mut token = HANDLE::default();
    // SAFETY: the pseudo handle of this process is always valid; `token` is owned below.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }?;
    Ok(Owned(token))
}

fn elevation() -> windows::core::Result<bool> {
    let token = token()?;
    let mut found = TOKEN_ELEVATION::default();
    let mut used = 0u32;
    // SAFETY: the buffer is one TOKEN_ELEVATION and its size is passed.
    unsafe {
        GetTokenInformation(
            token.0,
            TokenElevation,
            Some(std::ptr::from_mut(&mut found).cast::<c_void>()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut used,
        )
    }?;
    Ok(found.TokenIsElevated != 0)
}

impl Machine for WindowsMachine {
    fn os_build(&self) -> Result<u32, String> {
        let found = read_text(HKEY_LOCAL_MACHINE, CURRENT_VERSION, "CurrentBuildNumber")?;
        found
            .and_then(|t| t.text.trim().parse().ok())
            .ok_or_else(|| texts::no_os_build().to_string())
    }

    fn locale(&self) -> Result<String, String> {
        let found = read_text(HKEY_CURRENT_USER, INTERNATIONAL, "LocaleName")?;
        Ok(found.map(|t| t.text).unwrap_or_default())
    }

    fn is_elevated(&self) -> Result<bool, String> {
        elevation().map_err(|e| texts::system_failed(texts::verb::ask_elevation(), &e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_build_is_at_least_19041_here() {
        assert!(WindowsMachine.os_build().unwrap() >= 19041);
        assert!(WindowsMachine.is_elevated().is_ok());
        assert!(WindowsMachine.locale().unwrap().contains('-'));
    }
}
