//! The rules of the shim (decision D8): what kind of program it stands for and what its
//! `.shim` file says.

use serde::{Deserialize, Serialize};

/// The subsystem of a program: whether a terminal waits for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subsystem {
    #[default]
    Console,
    Window,
}

impl Subsystem {
    fn word(self) -> &'static str {
        match self {
            Self::Console => "console",
            Self::Window => "window",
        }
    }

    fn from_word(word: &str) -> Option<Self> {
        [Self::Console, Self::Window]
            .into_iter()
            .find(|s| s.word() == word)
    }
}

/// How much of a program is enough to read its header.
pub const PE_HEAD: usize = 4096;

/// The subsystem of a PE file, read from its first bytes: 2 is a window program, 3 a
/// console one. `None` for anything else.
pub fn subsystem(head: &[u8]) -> Option<Subsystem> {
    if head.get(..2)? != b"MZ" {
        return None;
    }
    let start: [u8; 4] = head.get(0x3C..0x40)?.try_into().ok()?;
    let pe = usize::try_from(u32::from_le_bytes(start)).ok()?;
    if head.get(pe..pe.checked_add(4)?)? != b"PE\0\0" {
        return None;
    }
    // 4 bytes of signature, 20 of file header, 68 into the optional header.
    let at = pe.checked_add(24 + 68)?;
    let field: [u8; 2] = head.get(at..at.checked_add(2)?)?.try_into().ok()?;
    match u16::from_le_bytes(field) {
        2 => Some(Subsystem::Window),
        3 => Some(Subsystem::Console),
        _ => None,
    }
}

/// The `.shim` file next to a shim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShimFile {
    /// Absolute path of the program, through the junction `current`.
    pub target: String,
    pub kind: Subsystem,
}

impl ShimFile {
    pub fn to_text(&self) -> String {
        format!("target={}\nkind={}\n", self.target, self.kind.word())
    }

    pub fn parse(text: &str) -> Option<Self> {
        let value = |key: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
        };
        let target = value("target").filter(|t| !t.is_empty())?;
        Some(Self {
            target: target.to_string(),
            kind: Subsystem::from_word(value("kind")?)?,
        })
    }
}

/// What follows the program's name in a command line, exactly as written. The name ends
/// where the rules of the C runtime say: at the closing quote when it starts with one,
/// otherwise at the first space or tab.
pub fn command_line_tail(line: &str) -> &str {
    let after = match line.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"').map_or("", |(_, rest)| rest),
        None => line.find([' ', '\t']).map_or("", |at| &line[at..]),
    };
    after.trim_start_matches([' ', '\t'])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The smallest bytes that look like a program of the given subsystem.
    fn pe(subsystem: u16) -> Vec<u8> {
        let mut bytes = vec![0u8; 0x200];
        bytes[..2].copy_from_slice(b"MZ");
        bytes[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
        bytes[0x80 + 92..0x80 + 94].copy_from_slice(&subsystem.to_le_bytes());
        bytes
    }

    #[test]
    fn the_subsystem_of_a_program_is_read_from_its_header() {
        assert_eq!(subsystem(&pe(2)), Some(Subsystem::Window));
        assert_eq!(subsystem(&pe(3)), Some(Subsystem::Console));
        assert_eq!(subsystem(&pe(1)), None);
    }

    #[test]
    fn bytes_that_are_not_a_program_have_no_subsystem() {
        let mut far = pe(3);
        far[0x3C..0x40].copy_from_slice(&u32::MAX.to_le_bytes());
        let mut unsigned = pe(3);
        unsigned[0x80] = 0;
        for bytes in [&far[..], &unsigned, &pe(3)[..0x90], b"MZ", b"", &[0u8; 512]] {
            assert_eq!(subsystem(bytes), None);
        }
    }

    #[test]
    fn a_shim_file_reads_back_what_it_wrote() {
        let file = ShimFile {
            target: r"C:\a b=c\current\x.exe".into(),
            kind: Subsystem::Window,
        };
        assert_eq!(
            file.to_text(),
            "target=C:\\a b=c\\current\\x.exe\nkind=window\n"
        );
        assert_eq!(ShimFile::parse(&file.to_text()), Some(file.clone()));
        assert_eq!(
            ShimFile::parse(&file.to_text().replace('\n', "\r\n")),
            Some(file)
        );
        for bad in [
            "",
            "target=\nkind=window",
            "target=x",
            "kind=window",
            "target=x\nkind=y",
        ] {
            assert_eq!(ShimFile::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_tail_keeps_the_quotes_of_the_arguments() {
        let cases = [
            (r#""C:\a b\x.exe" "1 2" 3"#, r#""1 2" 3"#),
            (r"x.exe  a\ b", r"a\ b"),
            ("x.exe\t-n", "-n"),
            (r#""x.exe"-n"#, "-n"),
            ("x.exe", ""),
            (r#""x.exe"#, ""),
            ("", ""),
        ];
        for (line, tail) in cases {
            assert_eq!(command_line_tail(line), tail, "{line}");
        }
    }
}
