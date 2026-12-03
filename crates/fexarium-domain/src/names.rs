//! Which names and paths an app may use: ids, commands, shortcuts, repositories, data
//! folders and paths inside a package. Nothing that passes here can leave its folder.

/// Folders of fexarium itself, which no app may take.
const RESERVED: [&str; 3] = ["apps", "bin", "cli"];

/// The only parent a data folder of an app may have (the guarantee of `--purge`).
const DATA_PARENT: &str = r"%LOCALAPPDATA%\Fexarium\";

/// Characters Windows does not accept in a file name.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

pub fn is_reserved(name: &str) -> bool {
    RESERVED.iter().any(|r| r.eq_ignore_ascii_case(name))
}

/// `[a-z0-9-]`, between `min` and `max` bytes.
fn is_slug(text: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// `^[a-z][a-z0-9-]{1,31}$` and not a reserved folder.
pub fn is_valid_id(id: &str) -> bool {
    is_slug(id, 2, 32) && id.starts_with(|c: char| c.is_ascii_lowercase()) && !is_reserved(id)
}

/// `^[a-z0-9][a-z0-9-]{0,31}$`.
pub fn is_valid_command(name: &str) -> bool {
    is_slug(name, 1, 32) && !name.starts_with('-')
}

/// A name that can be a `.lnk` file as it is.
pub fn is_valid_shortcut_name(name: &str) -> bool {
    (1..=64).contains(&name.chars().count()) && is_file_name(name)
}

/// A single part of a path that Windows takes literally. A trailing dot or space is
/// refused because Windows drops it, which would turn `.. ` into `..`.
fn is_file_name(part: &str) -> bool {
    !part.is_empty()
        && !part.ends_with(['.', ' '])
        && !part
            .chars()
            .any(|c| c.is_control() || FORBIDDEN.contains(&c))
}

/// The parts of a relative path that stays below where it starts, or `None`.
pub fn safe_relative_path(path: &str) -> Option<Vec<String>> {
    path.split(['/', '\\'])
        .map(|part| is_file_name(part).then(|| part.to_string()))
        .collect()
}

/// Whether a name inside a zip can be written below the folder it is extracted to.
/// Folders end in `/`.
pub fn zip_entry_is_safe(name: &str) -> bool {
    safe_relative_path(name.strip_suffix('/').unwrap_or(name)).is_some()
}

/// A safe relative path that ends in a program.
pub fn program_path(path: &str) -> Option<Vec<String>> {
    let parts = safe_relative_path(path)?;
    let last = parts.last()?.to_ascii_lowercase();
    (last.len() > 4 && last.ends_with(".exe")).then_some(parts)
}

/// `owner/repo`, each of `[A-Za-z0-9._-]{1,100}` and without `..`.
pub fn is_valid_repository(repository: &str) -> bool {
    let part = |p: &str| {
        (1..=100).contains(&p.len())
            && p != "."
            && !p.contains("..")
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    repository
        .split_once('/')
        .is_some_and(|(owner, repo)| part(owner) && part(repo))
}

/// The folder name of a data folder: exactly `%LOCALAPPDATA%\Fexarium\<Name>`.
pub fn data_dir_name(dir: &str) -> Option<&str> {
    let name = dir.strip_prefix(DATA_PARENT)?;
    let fine = (1..=64).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" ._-".contains(&b))
        && is_file_name(name)
        && !is_reserved(name);
    fine.then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_a_short_lowercase_word_that_is_not_ours() {
        for good in ["spectrifex", "a1", "x-y", &"a".repeat(32)] {
            assert!(is_valid_id(good), "{good}");
        }
        for bad in [
            "",
            "a",
            "Spec",
            "1ab",
            "-ab",
            "a_b",
            "apps",
            "bin",
            "cli",
            &"a".repeat(33),
        ] {
            assert!(!is_valid_id(bad), "{bad}");
        }
    }

    #[test]
    fn a_command_may_start_with_a_digit_but_not_with_a_dash() {
        assert!(is_valid_command("7z") && is_valid_command("a") && is_valid_command("bin"));
        for bad in ["", "-x", "A", "a b", "a.exe", &"a".repeat(33)] {
            assert!(!is_valid_command(bad), "{bad}");
        }
    }

    #[test]
    fn a_shortcut_name_is_a_file_name() {
        assert!(is_valid_shortcut_name("Spectrifex Vídeo (beta)"));
        for bad in [
            "",
            "a\\b",
            "a/b",
            "a:b",
            "a*",
            "a?",
            "a\"",
            "a<",
            "a>",
            "a|",
            "a\t",
            "a.",
            "a ",
            &"a".repeat(65),
        ] {
            assert!(!is_valid_shortcut_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_relative_path_cannot_climb_out() {
        for bad in [
            "..\\x.exe",
            "a/../../x.exe",
            "C:x.exe",
            "\\x.exe",
            "/x.exe",
            "a//b.exe",
            "./x.exe",
            "a\\.\\x.exe",
            ".. \\x.exe",
            "x.exe.",
            "a\0b.exe",
            "",
            "a\\",
        ] {
            assert_eq!(safe_relative_path(bad), None, "{bad:?}");
        }
        assert_eq!(
            safe_relative_path("tools/x y\\z.exe").unwrap(),
            ["tools", "x y", "z.exe"]
        );
    }

    #[test]
    fn zip_slip_names_are_refused() {
        for bad in [
            "../x",
            "a/../../x",
            "/x",
            "C:/x",
            "a\\..\\x",
            "a\0",
            "",
            "/",
            "a//",
        ] {
            assert!(!zip_entry_is_safe(bad), "{bad:?}");
        }
        for good in ["x.exe", "a/b.txt", "a/", "a/b/"] {
            assert!(zip_entry_is_safe(good), "{good}");
        }
    }

    #[test]
    fn a_program_path_ends_in_exe() {
        assert!(program_path("bin\\App.EXE").is_some());
        for bad in ["a.dll", "a", ".exe", "a.exe\\b"] {
            assert_eq!(program_path(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_repository_is_an_owner_and_a_name() {
        assert!(is_valid_repository("israelazt/spectrifex") && is_valid_repository("A.b_c/d-e"));
        for bad in [
            "a", "a/", "/b", "a/b/c", "a/..", "../b", "a b/c", "a/b?x", "./b",
        ] {
            assert!(!is_valid_repository(bad), "{bad}");
        }
    }

    #[test]
    fn a_data_folder_hangs_directly_from_the_family_folder() {
        assert_eq!(
            data_dir_name(r"%LOCALAPPDATA%\Fexarium\Spectrifex"),
            Some("Spectrifex")
        );
        for bad in [
            r"%LOCALAPPDATA%\Fexarium",
            r"%LOCALAPPDATA%\Fexarium\",
            r"%LOCALAPPDATA%\Fexarium\a\b",
            r"%LOCALAPPDATA%\Fexarium\..",
            r"%LOCALAPPDATA%\Fexarium\Apps",
            r"%LOCALAPPDATA%\Fexarium\CLI",
            r"%LOCALAPPDATA%\Fexarium\x.",
            r"%LOCALAPPDATA%\Other\x",
            r"%APPDATA%\Fexarium\x",
            r"C:\Users\u",
        ] {
            assert_eq!(data_dir_name(bad), None, "{bad}");
        }
    }
}
