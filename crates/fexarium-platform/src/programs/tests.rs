//! With programs of Windows, in a folder of the test.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Instant;

use fexarium_domain::ports::Links;

use super::*;
use crate::scratch::Scratch;
use crate::WindowsLinks;

fn system(program: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join(program)
}

fn check(program: &str, args: &[&str], seconds: u64) -> Result<CheckOutput, String> {
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    let time = Duration::from_secs(seconds);
    WindowsPrograms.run_check(&system(program), &args, &std::env::temp_dir(), time)
}

#[test]
fn run_check_reads_the_first_line_and_the_exit_code() {
    let answer = check("cmd.exe", &["/c", "echo fexarium 9.9.9"], 10).unwrap();
    assert_eq!(
        (answer.code, answer.first_line.trim()),
        (0, "fexarium 9.9.9")
    );
    let answer = check("cmd.exe", &["/c", "exit 3"], 10).unwrap();
    assert_eq!((answer.code, answer.first_line.as_str()), (3, ""));
}

#[test]
fn a_check_that_hangs_is_stopped() {
    let started = Instant::now();
    let error = check("PING.EXE", &["-n", "30", "127.0.0.1"], 1).unwrap_err();
    assert!(error.contains("1 s"), "{error}");
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn running_from_finds_a_program_started_through_a_junction() {
    let scratch = Scratch::new("programs");
    let app = scratch.0.join("app");
    let version = app.join("1.0.0");
    fs::create_dir_all(&version).unwrap();
    fs::copy(system("PING.EXE"), version.join("ping.exe")).unwrap();
    let current = app.join("current");
    WindowsLinks.point_junction(&current, &version).unwrap();
    let mut child = Command::new(current.join("ping.exe"))
        .args(["-n", "30", "127.0.0.1"])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let found = WindowsPrograms.running_from(&app);
    let elsewhere = WindowsPrograms.running_from(&scratch.0.join("other"));
    // A program of ours, with no window: it is not asked to close, and it is left.
    let left = WindowsPrograms.close(&[child.id()], Duration::from_millis(100));
    let pid = child.id();
    child.kill().unwrap();
    child.wait().unwrap();
    WindowsLinks.remove_junction(&current).unwrap();
    assert!(found.unwrap().iter().any(|r| r.pid == pid));
    assert_eq!(elsewhere.unwrap(), []);
    assert_eq!(left.unwrap(), [pid]);
}
