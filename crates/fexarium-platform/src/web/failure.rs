//! What a failure of WinHTTP means to the user.

use windows::core::Error;
use windows::Win32::Networking::WinHttp::{
    ERROR_WINHTTP_CANNOT_CONNECT, ERROR_WINHTTP_NAME_NOT_RESOLVED, ERROR_WINHTTP_TIMEOUT,
};

use fexarium_domain::texts;

pub fn failed(error: &Error) -> String {
    // The Win32 code travels in the low half of the HRESULT.
    let code = (error.code().0 as u32) & 0xFFFF;
    let offline = [
        ERROR_WINHTTP_NAME_NOT_RESOLVED,
        ERROR_WINHTTP_CANNOT_CONNECT,
        ERROR_WINHTTP_TIMEOUT,
    ];
    if offline.contains(&code) {
        texts::offline(code)
    } else {
        texts::network_failed(code)
    }
}
