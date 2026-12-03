//! The WinHTTP session and the handles that hang from it.

use std::ffi::c_void;

use windows::core::{Error, PCWSTR};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpOpen, WinHttpSetOption, WinHttpSetTimeouts,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2,
    WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3, WINHTTP_OPTION_SECURE_PROTOCOLS,
};

use super::failure::failed;
use crate::wide::wide;

/// Milliseconds to resolve and to connect.
const CONNECT_MS: i32 = 15_000;
/// Milliseconds without receiving (or sending) anything.
const SILENCE_MS: i32 = 60_000;

/// A WinHTTP handle (session, connection or request), closed once.
pub struct Handle(pub *mut c_void);

impl Handle {
    /// WinHTTP answers a null handle on failure and leaves the code in the thread.
    pub fn new(raw: *mut c_void) -> Result<Self, String> {
        if raw.is_null() {
            Err(failed(&Error::from_thread()))
        } else {
            Ok(Self(raw))
        }
    }

    pub fn set_option(&self, option: u32, value: u32) -> Result<(), String> {
        // SAFETY: the handle is open and the option takes the four bytes passed.
        unsafe { WinHttpSetOption(Some(self.0), option, Some(&value.to_le_bytes())) }
            .map_err(|e| failed(&e))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle is not null, came from WinHTTP and is closed only here.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// A synchronous session: the proxy of the system, TLS 1.2 or 1.3.
pub fn open_session() -> Result<Handle, String> {
    let agent = wide(concat!("fexarium/", env!("CARGO_PKG_VERSION")));
    // SAFETY: `agent` is a terminated string that lives through the call.
    let raw = unsafe {
        WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    };
    let session = Handle::new(raw)?;
    let both = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3;
    if let Err(error) = session.set_option(WINHTTP_OPTION_SECURE_PROTOCOLS, both) {
        // A Windows that does not know TLS 1.3 refuses the pair.
        fexarium_domain::log_warn!("TLS 1.3 is not available: {error}");
        session.set_option(
            WINHTTP_OPTION_SECURE_PROTOCOLS,
            WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2,
        )?;
    }
    // SAFETY: the session is open; the four values are milliseconds.
    unsafe { WinHttpSetTimeouts(session.0, CONNECT_MS, CONNECT_MS, SILENCE_MS, SILENCE_MS) }
        .map_err(|e| failed(&e))?;
    Ok(session)
}
