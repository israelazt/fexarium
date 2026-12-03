//! Windows may write the same folder in two ways: with short names (`PROGRA~1`) or long.

use std::fs;
use std::path::{Path, PathBuf};

/// What `canonicalize` puts before a path of Windows.
const VERBATIM: &str = r"\\?\";

/// The long form of a path that exists, without the verbatim prefix; any other path as is.
pub fn long_form(path: &Path) -> PathBuf {
    let Ok(real) = fs::canonicalize(path) else {
        return path.to_path_buf();
    };
    match real.to_str().and_then(|text| text.strip_prefix(VERBATIM)) {
        // Only a path of a drive reads the same without the prefix.
        Some(plain) if plain.get(1..2) == Some(":") => PathBuf::from(plain),
        _ => real,
    }
}

/// The real folder of the running program, even when it was started through a junction.
pub fn own_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| {
        fexarium_domain::texts::system_failed(
            fexarium_domain::texts::verb::ask_own_program(),
            &e.to_string(),
        )
    })?;
    let real = long_form(&exe);
    Ok(real.parent().unwrap_or(&real).to_path_buf())
}

/// Whether two paths name the same file, however they are written.
pub fn same_file(a: &Path, b: &Path) -> bool {
    a == b || long_form(a) == long_form(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_file_is_known_however_it_is_written() {
        let temp = std::env::temp_dir();
        assert!(same_file(&temp, &temp.join(".")));
        assert!(!long_form(&temp).to_string_lossy().starts_with(VERBATIM));
        let missing = temp.join("fexarium no such file");
        assert_eq!(long_form(&missing), missing);
    }
}
