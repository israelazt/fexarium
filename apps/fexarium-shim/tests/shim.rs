//! The compiled shim, copied as another command, in front of `cmd.exe`.
#![cfg(windows)]

use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn cmd() -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("cmd.exe")
}

fn run(shim: &Path, tail: &str) -> Output {
    Command::new(shim).raw_arg(tail).output().unwrap()
}

#[test]
fn the_shim_passes_arguments_and_exit_code() {
    let folder = std::env::temp_dir().join(format!("fexarium shim ñ {}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let shim = folder.join("eco.exe");
    fs::copy(env!("CARGO_BIN_EXE_fexarium-shim"), &shim).unwrap();
    let file = folder.join("eco.shim");
    fs::write(&file, format!("target={}\nkind=console\n", cmd().display())).unwrap();
    let left = run(&shim, "/c exit 7");
    let said = run(&shim, r#"/c echo "a  b" c^&d"#);
    let missing = folder.join("not there.exe");
    fs::write(
        &file,
        format!("target={}\nkind=console\n", missing.display()),
    )
    .unwrap();
    let broken = run(&shim, "");
    fs::remove_file(&file).unwrap();
    fs::remove_file(&shim).unwrap();
    fs::remove_dir(&folder).unwrap();
    assert_eq!(left.status.code(), Some(7));
    assert_eq!(
        String::from_utf8_lossy(&said.stdout).trim(),
        r#""a  b" c&d"#
    );
    assert_eq!(broken.status.code(), Some(1));
    let error = String::from_utf8_lossy(&broken.stderr);
    assert!(
        error.contains("doctor --fix") && error.contains("not there.exe"),
        "{error}"
    );
}
