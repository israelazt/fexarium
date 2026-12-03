//! The version of an app: strictly `x.y.z`, compared as numbers (decision D19).

use std::fmt;

use serde::{de, Deserialize, Deserializer, Serialize, Serializer};

use crate::texts;

/// `major.minor.patch`; the order of the fields is the order of the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Three numbers without signs, spaces, leading zeros or suffixes.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut parts = text.split('.').map(number);
        match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some(Some(major)), Some(Some(minor)), Some(Some(patch)), None) => {
                Ok(Self::new(major, minor, patch))
            }
            _ => Err(texts::bad_version(text)),
        }
    }

    /// The tag of its release: `v1.2.3`.
    pub fn tag(self) -> String {
        format!("v{self}")
    }

    /// The version of a tag, or `None` when the tag is not `v` and a version.
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::parse(tag.strip_prefix('v')?).ok()
    }
}

fn number(part: &str) -> Option<u32> {
    let digits = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let leading_zero = part.len() > 1 && part.starts_with('0');
    (digits && !leading_zero).then(|| part.parse().ok())?
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn version_compares_as_numbers_not_as_text() {
        assert!(version("0.10.0") > version("0.9.0"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert!(version("1.2.10") > version("1.2.9"));
    }

    #[test]
    fn only_three_plain_numbers_are_a_version() {
        for bad in [
            "1.0",
            "1.0.0.0",
            "01.0.0",
            "1.0.0-beta",
            "1.0.0+1",
            "v1.0.0",
            " 1.0.0",
            "1.0.0 ",
            "1..0",
            "+1.0.0",
            "",
            "1.0.99999999999",
        ] {
            let error = Version::parse(bad).unwrap_err();
            assert!(error.contains(bad), "{bad}: {error}");
        }
        assert_eq!(version("0.0.0").to_string(), "0.0.0");
    }

    #[test]
    fn a_tag_is_the_version_after_a_v() {
        assert_eq!(version("1.2.3").tag(), "v1.2.3");
        assert_eq!(Version::from_tag("v1.2.3"), Some(version("1.2.3")));
        for bad in ["1.2.3", "V1.2.3", "v1.2", "release-1"] {
            assert_eq!(Version::from_tag(bad), None, "{bad}");
        }
    }
}
