//! Reading a text value of the registry exactly: its type and its units.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY, REG_EXPAND_SZ, REG_VALUE_TYPE, RRF_NOEXPAND, RRF_RT_REG_EXPAND_SZ,
    RRF_RT_REG_SZ,
};

use fexarium_domain::texts;

use crate::wide::wide;

/// A `REG_SZ` or a `REG_EXPAND_SZ` as it is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub expand: bool,
    pub text: String,
}

/// `None` when there is no key or no value. Another type of value, or a text that is not
/// valid UTF-16, is an error: it could not be written back as it was.
pub fn read_text(hive: HKEY, subkey: &str, value: &str) -> Result<Option<Text>, String> {
    let (key, name) = (wide(subkey), wide(value));
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND;
    let failed = |code: u32| texts::registry_failed(texts::verb::read(), subkey, value, code);
    let mut size = 0u32;
    loop {
        let mut units = vec![0u16; size as usize / 2 + 1];
        let mut kind = REG_VALUE_TYPE(0);
        let mut room = u32::try_from(units.len() * 2).map_err(|_| failed(0))?;
        // SAFETY: the names are terminated and `room` is the size in bytes of `units`.
        let status = unsafe {
            RegGetValueW(
                hive,
                PCWSTR(key.as_ptr()),
                PCWSTR(name.as_ptr()),
                flags,
                Some(&mut kind),
                Some(units.as_mut_ptr().cast()),
                Some(&mut room),
            )
        };
        match status {
            ERROR_SUCCESS => {
                units.truncate(room as usize / 2);
                while units.last() == Some(&0) {
                    units.pop();
                }
                let text = String::from_utf16(&units).map_err(|_| failed(0))?;
                let expand = kind == REG_EXPAND_SZ;
                return Ok(Some(Text { expand, text }));
            }
            ERROR_FILE_NOT_FOUND => return Ok(None),
            // It did not fit: `room` now says what is needed.
            ERROR_MORE_DATA if room > size => size = room,
            other => return Err(failed(other.0)),
        }
    }
}
