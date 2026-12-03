//! On real files, in a folder of the test.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use zip::write::SimpleFileOptions;

use super::*;
use crate::scratch::Scratch;

fn junction(link: &Path, target: &Path) {
    let status = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([link, target])
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
}

fn put(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn zip_of(path: &Path, entries: &[(&str, &str)]) -> PathBuf {
    let mut writer = zip::ZipWriter::new(File::create(path).unwrap());
    for (name, text) in entries {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .unwrap();
        writer.write_all(text.as_bytes()).unwrap();
    }
    writer.finish().unwrap();
    path.to_path_buf()
}

#[test]
fn an_atomic_write_replaces_and_leaves_nothing_aside() {
    let scratch = Scratch::new("write");
    let files = LocalFiles::new(scratch.layout());
    let file = scratch.0.join("a").join("state.json");
    assert_eq!(files.read_text(&file).unwrap(), None);
    files.write_atomic(&file, "one").unwrap();
    files.write_atomic(&file, "two").unwrap();
    assert_eq!(files.read_text(&file).unwrap().unwrap(), "two");
    assert_eq!(files.list(file.parent().unwrap()).unwrap(), ["state.json"]);
    assert_eq!(files.read_head(&file, 2).unwrap(), b"tw");
}

#[test]
fn a_rename_never_lands_on_something() {
    let scratch = Scratch::new("rename");
    let files = LocalFiles::new(scratch.layout());
    let (a, b) = (scratch.0.join("a"), scratch.0.join("b"));
    put(&a, "a");
    put(&b, "b");
    assert!(files.rename(&a, &b).is_err());
    assert_eq!(fs::read_to_string(&b).unwrap(), "b");
    files.rename(&a, &scratch.0.join("c")).unwrap();
}

#[test]
fn remove_refuses_a_junction_and_a_path_outside_the_root() {
    let scratch = Scratch::new("remove");
    let layout = scratch.layout();
    let files = LocalFiles::new(layout.clone());
    let outside = scratch.0.join("outside");
    put(&outside.join("mine"), "mine");
    fs::create_dir_all(layout.app_dir("a1")).unwrap();
    let link = layout.current("a1");
    junction(&link, &outside);
    assert!(files.remove(&outside).unwrap_err().contains("fuera"));
    assert!(files.remove(&link).unwrap_err().contains("enlace"));
    assert!(files
        .remove(&link.join("mine"))
        .unwrap_err()
        .contains("enlace"));
    // A folder with a junction inside goes, and what the junction leads to stays.
    files.remove(&layout.app_dir("a1")).unwrap();
    assert!(!layout.app_dir("a1").exists());
    assert_eq!(fs::read_to_string(outside.join("mine")).unwrap(), "mine");
}

#[test]
fn a_zip_with_a_climbing_name_writes_nothing() {
    let scratch = Scratch::new("zip");
    let files = LocalFiles::new(scratch.layout());
    let dest = scratch.0.join("out");
    fs::create_dir(&dest).unwrap();
    let bad = zip_of(
        &scratch.0.join("bad.zip"),
        &[("a.txt", "a"), ("../b.txt", "b")],
    );
    assert!(files.extract_zip(&bad, &dest).is_err());
    assert!(files.list(&dest).unwrap().is_empty() && !scratch.0.join("b.txt").exists());
    let good = zip_of(
        &scratch.0.join("good.zip"),
        &[("a.txt", "a"), ("sub/b.txt", "bee")],
    );
    assert_eq!(
        files.extract_zip(&good, &dest).unwrap(),
        ["a.txt", "sub/b.txt"]
    );
    assert_eq!(
        fs::read_to_string(dest.join("sub").join("b.txt")).unwrap(),
        "bee"
    );
    assert!(files
        .extract_zip(&scratch.0.join("out/a.txt"), &dest)
        .is_err());
}

#[test]
fn replace_in_use_works_on_a_running_program() {
    let scratch = Scratch::new("running");
    let files = LocalFiles::new(scratch.layout());
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
    let program = scratch.0.join("ping.exe");
    fs::copy(system.join("PING.EXE"), &program).unwrap();
    let new = scratch.0.join("new.exe");
    put(&new, "new");
    let mut child = Command::new(&program)
        .args(["-n", "4", "127.0.0.1"])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let replaced = files.replace_in_use(&new, &program);
    let content = fs::read(&program);
    child.wait().unwrap();
    replaced.unwrap();
    assert_eq!(content.unwrap(), b"new");
    files.replace_in_use(&new, &program).unwrap();
    assert_eq!(files.list(&scratch.0).unwrap(), ["new.exe", "ping.exe"]);
}

#[test]
fn the_lock_is_exclusive() {
    let scratch = Scratch::new("lock");
    let files = LocalFiles::new(scratch.layout());
    let held = files.lock().unwrap();
    let error = files.lock().err().unwrap();
    assert!(error.contains("en ejecución"), "{error}");
    drop(held);
    assert!(files.lock().is_ok());
}
