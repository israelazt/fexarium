//! Probe: what WinHTTP and BCrypt really do against GitHub, before any adapter
//! is written. It reads public addresses of a published release and writes only
//! in a folder of its own inside the temporary one, which it removes.
//!
//! `cargo run -p fexarium-platform --example probe_web`

#[cfg(windows)]
fn main() {
    if let Err(error) = probe::run() {
        eprintln!("probe failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("this probe only runs on Windows");
}

#[cfg(windows)]
mod probe {
    use std::ffi::c_void;
    use std::fs;
    use std::io::Write;
    use std::path::Path;
    use std::process::Command;
    use std::time::Instant;

    use windows::core::{Error, PCWSTR};
    use windows::Win32::Networking::WinHttp::*;
    use windows::Win32::Security::Cryptography::*;

    const BLOCK: usize = 64 * 1024;
    const REPOS: [&str; 3] = ["spectrifex", "purifex", "nope-xyz"];
    const BASE: &str = "https://github.com/israelazt/spectrifex/releases/download/v0.0.1";
    const ZIP: &str = "spectrifex-0.0.1-windows-x86_64.zip";
    const MANIFEST: &str =
        "https://raw.githubusercontent.com/israelazt/spectrifex/v0.0.1/fexarium.json";

    /// A WinHTTP handle (session, connection or request), closed once.
    struct Handle(*mut c_void);

    impl Handle {
        /// WinHTTP answers a null handle on failure and leaves the code in the thread.
        fn new(raw: *mut c_void, what: &str) -> Result<Self, String> {
            if raw.is_null() {
                Err(format!("{what}: {}", Error::from_thread()))
            } else {
                Ok(Self(raw))
            }
        }
    }

    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: the handle is not null, came from WinHTTP and is closed only here.
            let _ = unsafe { WinHttpCloseHandle(self.0) };
        }
    }

    /// An answered request. The connection must outlive it, so it travels along
    /// (fields are dropped in order: the request first).
    struct Answer {
        request: Handle,
        _connection: Handle,
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open_session(flags: u32) -> Result<Handle, String> {
        let agent = wide("fexarium-probe");
        // SAFETY: `agent` is a terminated string that lives through the call.
        let raw = unsafe {
            WinHttpOpen(
                PCWSTR(agent.as_ptr()),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                flags,
            )
        };
        Handle::new(raw, "WinHttpOpen")
    }

    fn set_option(handle: &Handle, option: u32, value: u32) -> Result<(), String> {
        // SAFETY: the handle is open and the option takes the four bytes passed.
        unsafe { WinHttpSetOption(Some(handle.0), option, Some(&value.to_le_bytes())) }
            .map_err(|e| format!("WinHttpSetOption({option}): {e}"))
    }

    /// A synchronous session limited to TLS 1.2 and 1.3.
    fn tls_session() -> Result<Handle, String> {
        let session = open_session(0)?;
        set_option(
            &session,
            WINHTTP_OPTION_SECURE_PROTOCOLS,
            WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3,
        )?;
        Ok(session)
    }

    /// `https://host/path` into its two halves.
    fn split(url: &str) -> Result<(&str, &str), String> {
        let rest = url.strip_prefix("https://").ok_or("only https")?;
        let slash = rest.find('/').ok_or("the address has no path")?;
        Ok(rest.split_at(slash))
    }

    fn open_request(session: &Handle, url: &str) -> Result<Answer, String> {
        let (host, path) = split(url)?;
        let (host, path, verb) = (wide(host), wide(path), wide("GET"));
        // SAFETY: the session is open and `host` is a terminated string.
        let raw = unsafe { WinHttpConnect(session.0, PCWSTR(host.as_ptr()), 443, 0) };
        let connection = Handle::new(raw, "WinHttpConnect")?;
        // SAFETY: the strings are terminated and live through the call; no accept types.
        let raw = unsafe {
            WinHttpOpenRequest(
                connection.0,
                PCWSTR(verb.as_ptr()),
                PCWSTR(path.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            )
        };
        let request = Handle::new(raw, "WinHttpOpenRequest")?;
        Ok(Answer {
            request,
            _connection: connection,
        })
    }

    fn send(session: &Handle, url: &str, follow: bool) -> Result<Answer, String> {
        let answer = open_request(session, url)?;
        if !follow {
            set_option(
                &answer.request,
                WINHTTP_OPTION_REDIRECT_POLICY,
                WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
            )?;
        }
        // SAFETY: the request is open; no extra headers and no body.
        unsafe { WinHttpSendRequest(answer.request.0, None, None, 0, 0, 0) }
            .map_err(|e| format!("WinHttpSendRequest: {e}"))?;
        // SAFETY: the request was sent; the reserved argument is null.
        unsafe { WinHttpReceiveResponse(answer.request.0, std::ptr::null_mut()) }
            .map_err(|e| format!("WinHttpReceiveResponse: {e}"))?;
        Ok(answer)
    }

    fn status(answer: &Answer) -> Result<u32, String> {
        let mut code = 0u32;
        let mut size = 4u32;
        // SAFETY: with the number flag the buffer is one u32, and `size` says so.
        unsafe {
            WinHttpQueryHeaders(
                answer.request.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                Some(std::ptr::from_mut(&mut code).cast()),
                &mut size,
                std::ptr::null_mut(),
            )
        }
        .map_err(|e| format!("status code: {e}"))?;
        Ok(code)
    }

    /// A text header, or `None` when the answer does not carry it.
    fn header(answer: &Answer, which: u32) -> Option<String> {
        let mut buffer = vec![0u16; 4096];
        let mut bytes = 8192u32;
        // SAFETY: `bytes` is the size in bytes of `buffer`.
        unsafe {
            WinHttpQueryHeaders(
                answer.request.0,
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

    /// Hands the body to `take` block by block.
    fn read_body(
        answer: &Answer,
        take: &mut dyn FnMut(&[u8]) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut block = vec![0u8; BLOCK];
        loop {
            let mut read = 0u32;
            // SAFETY: the length passed is the length of `block`.
            unsafe {
                WinHttpReadData(
                    answer.request.0,
                    block.as_mut_ptr().cast(),
                    BLOCK as u32,
                    &mut read,
                )
            }
            .map_err(|e| format!("WinHttpReadData: {e}"))?;
            if read == 0 {
                return Ok(());
            }
            take(block.get(..read as usize).ok_or("read past the block")?)?;
        }
    }

    fn text(session: &Handle, url: &str) -> Result<(u32, String), String> {
        let answer = send(session, url, true)?;
        let mut body = Vec::new();
        read_body(&answer, &mut |block| {
            body.extend_from_slice(block);
            Ok(())
        })?;
        Ok((
            status(&answer)?,
            String::from_utf8_lossy(&body).into_owned(),
        ))
    }

    /// A running SHA-256 of BCrypt, destroyed once.
    struct Sha256(BCRYPT_HASH_HANDLE);

    impl Sha256 {
        fn new() -> Result<Self, String> {
            let mut hash = BCRYPT_HASH_HANDLE::default();
            // SAFETY: the pseudo handle of SHA-256 needs no opening; BCrypt owns the object.
            unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut hash, None, None, 0) }
                .ok()
                .map_err(|e| format!("BCryptCreateHash: {e}"))?;
            Ok(Self(hash))
        }

        fn add(&mut self, data: &[u8]) -> Result<(), String> {
            // SAFETY: the hash is open and the slice carries its own length.
            unsafe { BCryptHashData(self.0, data, 0) }
                .ok()
                .map_err(|e| format!("BCryptHashData: {e}"))
        }

        fn finish(self) -> Result<String, String> {
            let mut digest = [0u8; 32];
            // SAFETY: SHA-256 writes exactly the 32 bytes of `digest`.
            unsafe { BCryptFinishHash(self.0, &mut digest, 0) }
                .ok()
                .map_err(|e| format!("BCryptFinishHash: {e}"))?;
            Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
        }
    }

    impl Drop for Sha256 {
        fn drop(&mut self) {
            // SAFETY: the handle came from BCryptCreateHash and is destroyed only here.
            let _ = unsafe { BCryptDestroyHash(self.0) };
        }
    }

    fn redirects(session: &Handle) -> Result<(), String> {
        for repo in REPOS {
            let url = format!("https://github.com/israelazt/{repo}/releases/latest");
            let started = Instant::now();
            let answer = send(session, &url, false)?;
            let blocked = started.elapsed().as_millis();
            let location = header(&answer, WINHTTP_QUERY_LOCATION);
            println!(
                "{repo}: {} after {blocked} ms, Location: {}",
                status(&answer)?,
                location.as_deref().unwrap_or("(none)")
            );
        }
        Ok(())
    }

    fn download(session: &Handle, url: &str, to: &Path) -> Result<(u64, String), String> {
        let answer = send(session, url, true)?;
        let code = status(&answer)?;
        if code != 200 {
            return Err(format!("download answered {code}"));
        }
        let mut file = fs::File::create(to).map_err(|e| e.to_string())?;
        let mut hash = Sha256::new()?;
        let mut total = 0u64;
        read_body(&answer, &mut |block| {
            hash.add(block)?;
            total += block.len() as u64;
            file.write_all(block).map_err(|e| e.to_string())
        })?;
        Ok((total, hash.finish()?))
    }

    fn timed_download(session: &Handle, folder: &Path) -> Result<(), String> {
        let url = format!("{BASE}/{ZIP}");
        let started = Instant::now();
        let (bytes, hash) = download(session, &url, &folder.join(ZIP))?;
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        let speed = bytes as f64 / 1e6 / (ms / 1000.0);
        println!("WinHTTP: {bytes} bytes in {ms:.0} ms ({speed:.1} MB/s), sha256 {hash}");

        let (code, line) = text(session, &format!("{url}.sha256"))?;
        let expected = line.split_whitespace().next().unwrap_or("");
        println!(".sha256 ({code}): {}", line.trim_end());
        if !expected.eq_ignore_ascii_case(&hash) {
            return Err("sha256 does not match".into());
        }
        println!("sha256 ok");
        curl(&url, &folder.join("curl.zip"))
    }

    fn curl(url: &str, to: &Path) -> Result<(), String> {
        let started = Instant::now();
        let status = Command::new("curl.exe")
            .arg("-sLo")
            .arg(to)
            .arg(url)
            .status()
            .map_err(|e| format!("curl.exe: {e}"))?;
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        let bytes = fs::metadata(to).map_err(|e| e.to_string())?.len();
        println!("curl.exe: {bytes} bytes in {ms:.0} ms ({status})");
        Ok(())
    }

    fn all(session: &Handle) -> Result<(), String> {
        redirects(session)?;
        let (code, manifest) = text(session, MANIFEST)?;
        println!("manifest: {code}, {} bytes", manifest.len());
        let folder =
            std::env::temp_dir().join(format!("fexarium-probe-web-{}", std::process::id()));
        fs::create_dir(&folder).map_err(|e| e.to_string())?;
        let result = timed_download(session, &folder);
        fs::remove_dir_all(&folder).map_err(|e| e.to_string())?;
        result
    }

    /// Everything, once with each way of asking for modern TLS. `SECURE_DEFAULTS`
    /// carries the bit of `WINHTTP_FLAG_ASYNC` and its documentation asks for a
    /// callback; the times show whether the calls block without one.
    pub fn run() -> Result<(), String> {
        println!(
            "SECURE_DEFAULTS = 0x{WINHTTP_FLAG_SECURE_DEFAULTS:08x}, ASYNC = 0x{WINHTTP_FLAG_ASYNC:08x}"
        );
        println!("--- WINHTTP_FLAG_SECURE_DEFAULTS");
        all(&open_session(WINHTTP_FLAG_SECURE_DEFAULTS)?)?;
        println!("--- WINHTTP_OPTION_SECURE_PROTOCOLS (TLS 1.2 and 1.3)");
        all(&tls_session()?)
    }
}
