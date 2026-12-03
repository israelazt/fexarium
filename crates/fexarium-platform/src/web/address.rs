//! The addresses the adapter accepts: `https`, and plain `http` only to this machine.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub secure: bool,
    pub host: String,
    pub port: u16,
    /// With its query.
    pub path: String,
}

const LOOPBACK: &str = "127.0.0.1";

impl Address {
    pub fn parse(url: &str) -> Result<Self, String> {
        let refused = || fexarium_domain::texts::bad_address(url);
        let (secure, rest) = match url.strip_prefix("https://") {
            Some(rest) => (true, rest),
            None => (false, url.strip_prefix("http://").ok_or_else(refused)?),
        };
        let slash = rest.find('/').unwrap_or(rest.len());
        let (authority, path) = rest.split_at(slash);
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, port.parse().map_err(|_| refused())?),
            None => (authority, if secure { 443 } else { 80 }),
        };
        if host.is_empty() || host.contains('@') || (!secure && host != LOOPBACK) {
            return Err(refused());
        }
        Ok(Self {
            secure,
            host: host.to_string(),
            port,
            path: if path.is_empty() { "/" } else { path }.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_http_is_only_for_this_machine() {
        let web = Address::parse("https://github.com/o/r?x=1").unwrap();
        assert_eq!((web.port, web.path.as_str()), (443, "/o/r?x=1"));
        assert_eq!(Address::parse("http://127.0.0.1:81").unwrap().port, 81);
        for bad in [
            "http://github.com/a",
            "ftp://127.0.0.1/",
            "https://user@host/",
            "https:///a",
            "http://127.0.0.1:x/",
        ] {
            assert!(Address::parse(bad).is_err(), "{bad}");
        }
    }
}
