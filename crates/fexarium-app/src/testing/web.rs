//! The fake of the web: pages and redirects the test publishes.

use std::path::Path;

use fexarium_domain::ports::{Downloaded, Redirect, Web};

use super::world::Shared;

/// Not SHA-256: a stand-in that changes when the bytes do.
fn fake_digest(bytes: &[u8]) -> [u8; 32] {
    let mut digest = [0u8; 32];
    let mut sum = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        sum = (sum ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    }
    digest[..8].copy_from_slice(&sum.to_le_bytes());
    digest
}

/// The digest the fake download reports, written as a `.sha256` file does.
pub fn fake_sha_hex(bytes: &[u8]) -> String {
    fake_digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub struct FakeWeb(pub Shared);

impl FakeWeb {
    fn ask(&self, url: &str) -> Result<(), String> {
        let mut world = self.0.borrow_mut();
        world.requests.push(url.to_string());
        if world.offline {
            return Err("sin conexión a internet".into());
        }
        Ok(())
    }
}

impl Web for FakeWeb {
    fn redirect_of(&self, url: &str) -> Result<Redirect, String> {
        self.ask(url)?;
        let found = self.0.borrow().redirects.get(url).cloned();
        Ok(found.unwrap_or(Redirect::NotFound))
    }

    fn text(&self, url: &str, max_bytes: u64) -> Result<Option<String>, String> {
        self.ask(url)?;
        let world = self.0.borrow();
        let Some(page) = world.pages.get(url) else {
            return Ok(None);
        };
        if page.len() as u64 > max_bytes {
            return Err("demasiado grande".into());
        }
        Ok(Some(String::from_utf8_lossy(page).into_owned()))
    }

    fn download(
        &self,
        url: &str,
        dest: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<Downloaded, String> {
        self.ask(url)?;
        let mut world = self.0.borrow_mut();
        world.change("download", dest)?;
        let page = world.pages.get(url).cloned().ok_or("no existe")?;
        world.put_file(dest, &page);
        let bytes = page.len() as u64;
        progress(bytes, Some(bytes));
        Ok(Downloaded {
            bytes,
            sha256: fake_digest(&page),
        })
    }
}
