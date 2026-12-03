//! A published release: where its files are (decision D4, three public addresses and no
//! API), what the redirect of `releases/latest` says and the line of a `.sha256`.

use crate::texts;
use crate::version::Version;

/// One release of one repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub repository: String,
    pub tag: String,
    pub version: Version,
}

/// The only addresses this program asks for.
pub mod urls {
    const GITHUB: &str = "https://github.com";
    const RAW: &str = "https://raw.githubusercontent.com";
    /// Where the catalog of the family is published.
    const CATALOG: &str = "https://raw.githubusercontent.com/israelazt/fexarium/main/catalog.json";

    pub fn latest(repository: &str) -> String {
        format!("{GITHUB}/{repository}/releases/latest")
    }

    pub fn manifest(repository: &str, tag: &str) -> String {
        format!("{RAW}/{repository}/{}/fexarium.json", encode(tag))
    }

    pub fn asset(repository: &str, tag: &str, name: &str) -> String {
        format!(
            "{GITHUB}/{repository}/releases/download/{}/{}",
            encode(tag),
            encode(name)
        )
    }

    pub fn sha256(repository: &str, tag: &str, name: &str) -> String {
        format!("{}.sha256", asset(repository, tag, name))
    }

    pub fn catalog() -> String {
        CATALOG.to_string()
    }

    /// One part of a path: everything but the unreserved characters is escaped.
    fn encode(part: &str) -> String {
        part.bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-._~+".contains(&b) {
                    char::from(b).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect()
    }
}

/// The tag that `releases/latest` redirects to. `None` when the repository has no
/// releases (the redirect goes to the list of releases).
pub fn tag_from_latest(repository: &str, location: &str) -> Result<Option<String>, String> {
    let unexpected = || texts::unexpected_redirect(repository, location);
    let prefix = format!("https://github.com/{repository}/releases");
    let head = location.get(..prefix.len()).ok_or_else(unexpected)?;
    if !head.eq_ignore_ascii_case(&prefix) {
        return Err(unexpected());
    }
    let rest = &location[prefix.len()..];
    if rest.is_empty() {
        return Ok(None);
    }
    let encoded = rest.strip_prefix("/tag/").ok_or_else(unexpected)?;
    if encoded.is_empty() || encoded.contains(['/', '?', '#']) {
        return Err(unexpected());
    }
    decode(encoded).map(Some).ok_or_else(unexpected)
}

/// Undoes the `%XX` escapes of an address.
fn decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let high = char::from(rest.next()?).to_digit(16)?;
            let low = char::from(rest.next()?).to_digit(16)?;
            bytes.push(u8::try_from(high * 16 + low).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}

/// The hash of a `.sha256` file: one line with 64 hexadecimal digits, two spaces (or a
/// space and `*`) and the name of the file it is about.
pub fn parse_sha256_line(text: &str, expected_name: &str) -> Result<[u8; 32], String> {
    let line = text.strip_suffix('\n').unwrap_or(text);
    let line = line.strip_suffix('\r').unwrap_or(line);
    let bad = || texts::bad_sha256_file(expected_name);
    let (hex, rest) = line.split_once(' ').ok_or_else(bad)?;
    let name = rest.strip_prefix([' ', '*']).ok_or_else(bad)?;
    if name != expected_name {
        return Err(bad());
    }
    digest(hex).ok_or_else(bad)
}

fn digest(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 32];
    for (index, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPO: &str = "israelazt/spectrifex";
    const ZIP: &str = "spectrifex-0.0.1-windows-x86_64.zip";
    const HEX: &str = "0c9b096a56557f8cacc16e235b9e916adc287a81e7dd23891256a300987b2d2c";

    #[test]
    fn the_addresses_are_the_public_ones() {
        assert_eq!(
            urls::latest(REPO),
            format!("https://github.com/{REPO}/releases/latest")
        );
        assert_eq!(
            urls::manifest(REPO, "v0.0.1"),
            format!("https://raw.githubusercontent.com/{REPO}/v0.0.1/fexarium.json")
        );
        assert_eq!(
            urls::sha256(REPO, "v0.0.1", ZIP),
            format!("https://github.com/{REPO}/releases/download/v0.0.1/{ZIP}.sha256")
        );
        assert!(urls::asset(REPO, "v1", "a b#?.zip").ends_with("/v1/a%20b%23%3F.zip"));
    }

    #[test]
    fn the_latest_tag_comes_from_the_redirect() {
        let at = |tail: &str| tag_from_latest(REPO, &format!("https://github.com/{REPO}{tail}"));
        assert_eq!(
            at("/releases/tag/v0.0.1").unwrap().as_deref(),
            Some("v0.0.1")
        );
        assert_eq!(at("/releases/tag/v1%2Bx").unwrap().as_deref(), Some("v1+x"));
        for bad in [
            "/releases/tag/",
            "/releases/tag/a/b",
            "/releases/tag/%zz",
            "/releasesX",
            "/x",
        ] {
            assert!(at(bad).is_err(), "{bad}");
        }
        assert!(tag_from_latest(REPO, "https://example.com/releases/tag/v1").is_err());
        assert!(tag_from_latest(REPO, "").is_err());
    }

    #[test]
    fn a_repo_without_releases_says_so() {
        let location = "https://github.com/IsraelAZT/Spectrifex/releases";
        assert_eq!(tag_from_latest(REPO, location), Ok(None));
    }

    #[test]
    fn a_sha_line_is_read_with_or_without_a_final_newline() {
        for line in [
            format!("{HEX}  {ZIP}"),
            format!("{HEX}  {ZIP}\n"),
            format!("{HEX} *{ZIP}\r\n"),
            format!("{}  {ZIP}", HEX.to_uppercase()),
        ] {
            let hash = parse_sha256_line(&line, ZIP).unwrap();
            assert_eq!((hash[0], hash[31]), (0x0c, 0x2c), "{line}");
        }
    }

    #[test]
    fn a_sha_line_for_another_file_is_refused() {
        for line in [
            format!("{HEX}  other.zip"),
            format!("{HEX} {ZIP}"),
            format!("{}  {ZIP}", &HEX[1..]),
            format!("{}g  {ZIP}", &HEX[1..]),
            format!("{HEX}  {ZIP}\n{HEX}  {ZIP}"),
            String::new(),
        ] {
            assert!(parse_sha256_line(&line, ZIP).is_err(), "{line:?}");
        }
    }
}
