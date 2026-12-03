//! Fexarium installing and uninstalling itself.

use fexarium_domain::target::Target;
use fexarium_domain::user_path::PathValue;

use super::*;
use crate::testing::{program, Fixture, Rig};

const CONTRACT: &str = include_str!("../../../../fexarium.json");

/// A rig that runs from an unpacked package, with a `PATH` that does not have us.
fn unpacked() -> Rig {
    let rig = Rig::new();
    let mut world = rig.world.borrow_mut();
    for file in PACKAGE_FILES {
        let path = rig.services.host.exe_dir.join(file);
        let bytes = match file {
            "fexarium.json" => CONTRACT.as_bytes().to_vec(),
            "fexarium.exe" => program(3),
            other => other.as_bytes().to_vec(),
        };
        world.put_file(&path, &bytes);
    }
    world.path = Some(PathValue {
        expand: true,
        text: "a;b".into(),
    });
    drop(world);
    rig
}

fn version_dir(rig: &Rig) -> std::path::PathBuf {
    let version = Manifest::parse(CONTRACT).unwrap().version;
    rig.layout().version_dir(OWN_ID, version)
}

fn path_text(rig: &Rig) -> String {
    rig.world.borrow().path.clone().unwrap().text
}

#[test]
fn the_package_list_is_the_one_the_packaging_script_uses() {
    let script = include_str!("../../../../tools/package_files.txt");
    let listed: Vec<&str> = script.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(listed, PACKAGE_FILES);
}

#[test]
fn self_install_puts_the_package_the_shim_and_the_path() {
    let rig = unpacked();
    rig.services.self_install().unwrap();
    let files = &rig.services.ports.files;
    for file in PACKAGE_FILES {
        assert!(files.exists(&version_dir(&rig).join(file)), "{file}");
    }
    assert!(files.exists(&rig.layout().shim_exe("fexarium")));
    assert_eq!(
        path_text(&rig),
        format!("a;b;{}", rig.layout().path_entry_text())
    );
    assert_eq!(rig.world.borrow().announced, 1);
}

#[test]
fn self_install_twice_changes_nothing() {
    let rig = unpacked();
    rig.services.self_install().unwrap();
    let before = rig.snapshot();
    let outcome = rig.services.self_install().unwrap();
    assert!(matches!(outcome, Outcome::NothingToDo(_)), "{outcome:?}");
    assert_eq!(rig.snapshot(), before);
}

#[test]
fn self_install_again_repairs_the_shim_and_the_path() {
    let rig = unpacked();
    rig.services.self_install().unwrap();
    let before = rig.snapshot();
    let shim = rig.layout().shim_file("fexarium");
    rig.world.borrow_mut().tree.remove(&shim);
    rig.world.borrow_mut().path = Some(PathValue {
        expand: true,
        text: "a;b".into(),
    });
    rig.services.self_install().unwrap();
    assert_eq!(rig.snapshot(), before);
}

#[test]
fn self_install_from_inside_the_root_is_refused() {
    let mut rig = unpacked();
    rig.services.host.exe_dir = version_dir(&rig);
    assert!(rig
        .services
        .self_install()
        .unwrap_err()
        .contains("desde fuera"));
}

#[test]
fn a_failed_self_install_changes_nothing() {
    for step in 1.. {
        let rig = unpacked();
        let before = rig.snapshot();
        rig.world.borrow_mut().fault = Some((String::new(), step));
        let result = rig.services.self_install();
        let reached = rig.world.borrow().fault.is_none();
        if let Err(error) = result {
            assert_eq!(rig.snapshot(), before, "step {step}: {error}");
        }
        if !reached {
            break;
        }
    }
}

fn with_an_app() -> Rig {
    let rig = unpacked();
    rig.services.self_install().unwrap();
    rig.publish(&Fixture::new("app", "1.0.0"));
    let target = Target::parse("app").unwrap();
    rig.services.install(&target, false, false).unwrap();
    rig
}

#[test]
fn self_uninstall_without_all_names_the_installed_apps() {
    let rig = with_an_app();
    let before = rig.snapshot();
    let error = rig
        .services
        .self_uninstall(false, false, false)
        .unwrap_err();
    assert!(error.contains("app") && error.contains("--all"), "{error}");
    assert_eq!(rig.snapshot(), before);
}

#[test]
fn self_uninstall_removes_only_our_path_entry() {
    let rig = unpacked();
    rig.services.self_install().unwrap();
    rig.services.self_uninstall(false, false, false).unwrap();
    assert_eq!(path_text(&rig), "a;b");
}

#[test]
fn self_uninstall_with_all_leaves_nothing_of_the_root() {
    let rig = with_an_app();
    rig.services.self_uninstall(true, false, false).unwrap();
    assert!(!rig.services.ports.files.exists(rig.layout().root()));
    assert!(!rig
        .services
        .ports
        .files
        .exists(&rig.layout().shortcuts_dir()));
}

#[test]
fn the_running_program_and_its_shim_are_moved_out() {
    let mut rig = unpacked();
    rig.services.self_install().unwrap();
    rig.services.host.exe_dir = version_dir(&rig);
    let outcome = rig.services.self_uninstall(false, false, false).unwrap();
    let aside = rig.layout().removed_dir(1);
    let files = &rig.services.ports.files;
    assert!(files.exists(&aside.join("running.exe")) && files.exists(&aside.join("fexarium.exe")));
    assert!(!files.exists(rig.layout().root()));
    assert!(
        outcome.to_text().contains("fexarium-removed-1"),
        "{}",
        outcome.to_text()
    );
}

#[test]
fn what_cannot_be_removed_is_named() {
    let rig = unpacked();
    rig.services.self_install().unwrap();
    rig.world.borrow_mut().stuck.insert(rig.layout().bin());
    let outcome = rig.services.self_uninstall(false, false, false).unwrap();
    assert!(outcome.to_text().contains("Queda"), "{}", outcome.to_text());
}
