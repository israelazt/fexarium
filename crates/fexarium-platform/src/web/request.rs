//! One request and its answer.

use windows::core::PCWSTR;
use windows::Win32::Networking::WinHttp::{
    WinHttpConnect, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData,
    WinHttpReceiveResponse, WinHttpSendRequest, WINHTTP_FLAG_SECURE, WINHTTP_OPEN_REQUEST_FLAGS,
    WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_LOCATION,
    WINHTTP_QUERY_STATUS_CODE,
};

use fexarium_domain::texts;

use super::address::Address;
use super::failure::failed;
use super::session::Handle;
use crate::wide::wide;

const BLOCK: usize = 64 * 1024;
/// Characters of the longest header that is read.
const HEADER: usize = 4096;

/// An answered request. The connection must outlive it, so it travels along (fields are
/// dropped in order: the request first).
pub struct Answer {
    request: Handle,
    _connection: Handle,
}

fn open(session: &Handle, address: &Address) -> Result<Answer, String> {
    let (host, path, verb) = (wide(&address.host), wide(&address.path), wide("GET"));
    // SAFETY: the session is open and `host` is a terminated string.
    let raw = unsafe { WinHttpConnect(session.0, PCWSTR(host.as_ptr()), address.port, 0) };
    let connection = Handle::new(raw)?;
    let flags = if address.secure {
        WINHTTP_FLAG_SECURE
    } else {
        WINHTTP_OPEN_REQUEST_FLAGS(0)
    };
    // SAFETY: the strings are terminated and live through the call; no accept types.
    let raw = unsafe {
        WinHttpOpenRequest(
            connection.0,
            PCWSTR(verb.as_ptr()),
            PCWSTR(path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            flags,
        )
    };
    Ok(Answer {
        request: Handle::new(raw)?,
        _connection: connection,
    })
}

/// Sends a GET and waits for the headers. Without `follow` a redirect is the answer.
pub fn send(session: &Handle, url: &str, follow: bool) -> Result<Answer, String> {
    let answer = open(session, &Address::parse(url)?)?;
    if !follow {
        answer.request.set_option(
            WINHTTP_OPTION_REDIRECT_POLICY,
            WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
        )?;
    }
    // SAFETY: the request is open; no extra headers and no body.
    unsafe { WinHttpSendRequest(answer.request.0, None, None, 0, 0, 0) }.map_err(|e| failed(&e))?;
    // SAFETY: the request was sent; the reserved argument is null.
    unsafe { WinHttpReceiveResponse(answer.request.0, std::ptr::null_mut()) }
        .map_err(|e| failed(&e))?;
    Ok(answer)
}

impl Answer {
    pub fn status(&self) -> Result<u16, String> {
        let mut code = 0u32;
        let mut size = 4u32;
        // SAFETY: with the number flag the buffer is one u32, and `size` says so.
        unsafe {
            WinHttpQueryHeaders(
                self.request.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                Some(std::ptr::from_mut(&mut code).cast()),
                &mut size,
                std::ptr::null_mut(),
            )
        }
        .map_err(|e| failed(&e))?;
        u16::try_from(code).map_err(|_| texts::server_answered(u16::MAX))
    }

    /// A text header, or `None` when the answer does not carry it.
    fn header(&self, which: u32) -> Option<String> {
        let mut buffer = vec![0u16; HEADER];
        let mut bytes = u32::try_from(HEADER * 2).ok()?;
        // SAFETY: `bytes` is the size in bytes of `buffer`.
        unsafe {
            WinHttpQueryHeaders(
                self.request.0,
                which,
                PCWSTR::null(),
                Some(buffer.as_mut_ptr().cast()),
                &mut bytes,
                std::ptr::null_mut(),
            )
        }
        .ok()?;
        let length = usize::try_from(bytes).ok()? / 2;
        Some(String::from_utf16_lossy(buffer.get(..length)?))
    }

    pub fn location(&self) -> Option<String> {
        self.header(WINHTTP_QUERY_LOCATION)
    }

    pub fn length(&self) -> Option<u64> {
        self.header(WINHTTP_QUERY_CONTENT_LENGTH)?
            .trim()
            .parse()
            .ok()
    }

    /// Hands the body to `take` block by block. A body shorter than announced is an
    /// error: the connection was cut.
    pub fn read_body(
        &self,
        take: &mut dyn FnMut(&[u8]) -> Result<(), String>,
    ) -> Result<(), String> {
        let expected = self.length();
        let mut block = vec![0u8; BLOCK];
        let mut total = 0u64;
        loop {
            let read = self.read_block(&mut block)?;
            if read == 0 {
                break;
            }
            total += read as u64;
            take(block.get(..read).ok_or_else(texts::download_cut_off)?)?;
        }
        match expected {
            Some(expected) if expected != total => Err(texts::download_cut_off().to_string()),
            _ => Ok(()),
        }
    }

    fn read_block(&self, block: &mut [u8]) -> Result<usize, String> {
        let length =
            u32::try_from(block.len()).map_err(|_| texts::download_cut_off().to_string())?;
        let mut read = 0u32;
        // SAFETY: the length passed is the length of `block`.
        unsafe { WinHttpReadData(self.request.0, block.as_mut_ptr().cast(), length, &mut read) }
            .map_err(|e| failed(&e))?;
        usize::try_from(read).map_err(|_| texts::download_cut_off().to_string())
    }
}
