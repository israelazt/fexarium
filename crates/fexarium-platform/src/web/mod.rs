//! The web through WinHTTP: the proxy and the certificates of the system.

mod address;
mod failure;
mod request;
mod session;
#[cfg(test)]
mod tests;

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use fexarium_domain::ports::{Downloaded, Redirect, Web};
use fexarium_domain::texts;

use crate::sha256::Sha256;
use request::{send, Answer};
use session::{open_session, Handle};

pub struct WinHttpWeb {
    session: Handle,
}

impl WinHttpWeb {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            session: open_session()?,
        })
    }
}

/// The answer, if it is the page itself; `None` when it is not there.
fn page(answer: Answer) -> Result<Option<Answer>, String> {
    match answer.status()? {
        200 => Ok(Some(answer)),
        404 => Ok(None),
        code => Err(texts::server_answered(code)),
    }
}

fn save(
    answer: &Answer,
    dest: &Path,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<Downloaded, String> {
    let written = |e: std::io::Error| texts::not_written(&dest.to_string_lossy(), &e.to_string());
    let mut file = File::create(dest).map_err(written)?;
    let mut hash = Sha256::new()?;
    let (mut bytes, expected) = (0u64, answer.length());
    answer.read_body(&mut |block| {
        hash.add(block)?;
        file.write_all(block).map_err(written)?;
        bytes += block.len() as u64;
        progress(bytes, expected);
        Ok(())
    })?;
    file.sync_all().map_err(written)?;
    Ok(Downloaded {
        bytes,
        sha256: hash.finish()?,
    })
}

impl Web for WinHttpWeb {
    fn redirect_of(&self, url: &str) -> Result<Redirect, String> {
        let answer = send(&self.session, url, false)?;
        Ok(match (answer.status()?, answer.location()) {
            (301 | 302 | 303 | 307 | 308, Some(location)) => Redirect::To(location),
            (404, _) => Redirect::NotFound,
            (code, _) => Redirect::Other(code),
        })
    }

    fn text(&self, url: &str, max_bytes: u64) -> Result<Option<String>, String> {
        let Some(answer) = page(send(&self.session, url, true)?)? else {
            return Ok(None);
        };
        let mut body = Vec::new();
        answer.read_body(&mut |block| {
            body.extend_from_slice(block);
            if body.len() as u64 > max_bytes {
                return Err(texts::answer_too_large(url));
            }
            Ok(())
        })?;
        String::from_utf8(body)
            .map(Some)
            .map_err(|_| texts::answer_not_text(url))
    }

    fn download(
        &self,
        url: &str,
        dest: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<Downloaded, String> {
        let answer =
            page(send(&self.session, url, true)?)?.ok_or_else(|| texts::not_published(url))?;
        let result = save(&answer, dest, progress);
        if result.is_err() {
            if let Err(error) = fs::remove_file(dest) {
                fexarium_domain::log_warn!("a half download stayed: {error}");
            }
        }
        result
    }
}
