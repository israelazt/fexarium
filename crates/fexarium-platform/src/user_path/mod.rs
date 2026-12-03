//! The `PATH` of the user, in the registry, read and written exactly.

#[cfg(test)]
mod tests;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{ERROR_SUCCESS, LPARAM, WPARAM};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE,
    REG_EXPAND_SZ, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};

use fexarium_domain::ports::UserPath;
use fexarium_domain::texts;
use fexarium_domain::user_path::PathValue;

use crate::registry::read_text;
use crate::wide::wide;

/// Milliseconds a window has to hear that the environment changed.
const HEAR_MS: u32 = 5000;

/// A value of `HKEY_CURRENT_USER`.
pub struct RegistryUserPath {
    subkey: String,
    value: String,
    announces: bool,
}

impl RegistryUserPath {
    /// The real `PATH` of the user.
    pub fn real() -> Self {
        Self {
            subkey: "Environment".into(),
            value: "Path".into(),
            announces: true,
        }
    }

    /// The `PATH` of the sandbox (decision D11).
    pub fn sandbox() -> Self {
        Self::scratch(r"Software\FexariumTest\Sandbox", "Path")
    }

    /// A value of a scratch branch: nobody is told when it changes.
    pub fn scratch(subkey: &str, value: &str) -> Self {
        Self {
            subkey: subkey.into(),
            value: value.into(),
            announces: false,
        }
    }

    fn failed(&self, what: &str, code: u32) -> String {
        texts::registry_failed(what, &self.subkey, &self.value, code)
    }
}

/// A key open for writing, closed once.
struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: the key was opened by RegCreateKeyExW and is closed only here.
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

impl RegistryUserPath {
    fn open(&self) -> Result<Key, String> {
        let subkey = wide(&self.subkey);
        let mut key = HKEY::default();
        // SAFETY: `subkey` is terminated and `key` receives the handle.
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut key,
                None,
            )
        };
        if status == ERROR_SUCCESS {
            Ok(Key(key))
        } else {
            Err(self.failed(texts::verb::open(), status.0))
        }
    }
}

impl UserPath for RegistryUserPath {
    fn read(&self) -> Result<Option<PathValue>, String> {
        let found = read_text(HKEY_CURRENT_USER, &self.subkey, &self.value)?;
        Ok(found.map(|t| PathValue {
            expand: t.expand,
            text: t.text,
        }))
    }

    fn write(&self, value: &PathValue) -> Result<(), String> {
        let key = self.open()?;
        let name = wide(&self.value);
        let bytes: Vec<u8> = value
            .text
            .encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect();
        let kind = if value.expand { REG_EXPAND_SZ } else { REG_SZ };
        // SAFETY: the key is open for writing, `name` is terminated and the data carries
        // its length.
        let status =
            unsafe { RegSetValueExW(key.0, PCWSTR(name.as_ptr()), None, kind, Some(&bytes)) };
        if status == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(self.failed(texts::verb::write(), status.0))
        }
    }

    fn announce(&self) -> Result<(), String> {
        if !self.announces {
            return Ok(());
        }
        let what = wide("Environment");
        let mut answer = 0usize;
        // SAFETY: `what` is terminated and lives through the call, which waits for it to
        // be read by each window or gives up.
        let sent = unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(what.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                HEAR_MS,
                Some(&mut answer),
            )
        };
        if sent.0 == 0 {
            Err(texts::not_announced().to_string())
        } else {
            Ok(())
        }
    }
}
