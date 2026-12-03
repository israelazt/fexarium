//! Installing: exactly what it creates, and nothing when anything goes wrong.

use std::collections::BTreeSet;
use std::path::PathBuf;

use fexarium_domain::ports::CheckOutput;
use fexarium_domain::shim::{ShimFile, Subsystem};

use super::*;
use crate::testing::{Fixture, Rig};

fn install(rig: &Rig, text: &str) -> Result<Outcome, String> {
    let target = Target::parse(text).unwrap();
    rig.services.install(&target, false, false)
}

fn published() -> Rig {
    let rig = Rig::new();
    rig.publish(&Fixture::new("app", "1.0.0"));
    rig
}

#[test]
fn installing_creates_exactly_its_folder_junction_shim_and_shortcut() {
    let rig = published();
    let before: BTreeSet<PathBuf> = rig.snapshot().tree.into_keys().collect();
    install(&rig, "app").unwrap();
    let layout = rig.layout();
    let after: BTreeSet<PathBuf> = rig.snapshot().tree.into_keys().collect();
    let version = layout.app_dir("app").join("1.0.0");
    let expected: BTreeSet<PathBuf> = [
        layout.app_dir("app"),
        version.clone(),
        version.join("fexarium.json"),
        version.join("app.exe"),
        layout.current("app"),
        layout.shim_exe("app"),
        layout.shim_file("app"),
        layout.shortcuts_dir(),
        layout.shortcut("APP"),
        layout.state_file(),
    ]
    .into();
    let new: BTreeSet<PathBuf> = after.difference(&before).cloned().collect();
    assert_eq!(new, expected);
    let world = rig.world.borrow();
    let shim = String::from_utf8_lossy(world.file(&layout.shim_file("app")).unwrap()).into_owned();
    let shim = ShimFile::parse(&shim).unwrap();
    assert_eq!(shim.kind, Subsystem::Window);
    assert_eq!(
        PathBuf::from(shim.target),
        layout.current("app").join("app.exe")
    );
    assert_eq!(
        world.shortcuts[&layout.shortcut("APP")].workdir,
        layout.current("app")
    );
    assert_eq!(world.warnings, Vec::<String>::new());
}

#[test]
fn a_wrong_sha_changes_nothing() {
    let rig = published();
    let url = rig
        .world
        .borrow()
        .pages
        .keys()
        .find(|u| u.ends_with(".zip"))
        .unwrap()
        .clone();
    rig.world
        .borrow_mut()
        .pages
        .insert(url, b"other bytes".to_vec());
    let before = rig.snapshot();
    assert!(install(&rig, "app").unwrap_err().contains("sha256"));
    assert_eq!(rig.snapshot(), before);
}

#[test]
fn a_failing_check_changes_nothing() {
    let rig = published();
    rig.world.borrow_mut().check_answer = Some(CheckOutput {
        code: 0,
        first_line: "app 9.9.9".into(),
    });
    let before = rig.snapshot();
    let error = install(&rig, "app").unwrap_err();
    assert!(
        error.contains("app 9.9.9") && error.contains("app 1.0.0"),
        "{error}"
    );
    assert_eq!(rig.snapshot(), before);
}

#[test]
fn a_zip_that_does_not_match_its_contract_changes_nothing() {
    let fixture = Fixture::new("app", "1.0.0");
    let mut other = Fixture::new("app", "1.0.0");
    other.shortcuts = vec!["Otra".into()];
    let mut without_program = fixture.files();
    without_program.pop();
    let mut not_a_program = fixture.files();
    not_a_program[1].1 = b"text".to_vec();
    for (files, why) in [
        (other.files(), "no es el de la etiqueta"),
        (without_program, "app.exe"),
        (not_a_program, "no es un programa"),
        (Vec::new(), "fexarium.json"),
    ] {
        let rig = Rig::new();
        rig.publish_files(&fixture, files);
        let before = rig.snapshot();
        let error = install(&rig, "app").unwrap_err();
        assert!(error.contains(why), "{why}: {error}");
        assert_eq!(rig.snapshot(), before, "{why}");
    }
}

#[test]
fn a_failure_at_each_step_leaves_everything_as_before() {
    let mut failures = 0;
    for step in 1.. {
        let rig = published();
        let before = rig.snapshot();
        rig.world.borrow_mut().fault = Some((String::new(), step));
        let result = install(&rig, "app");
        let reached = rig.world.borrow().fault.is_none();
        match result {
            Err(error) => {
                failures += 1;
                assert_eq!(rig.snapshot(), before, "step {step}: {error}");
            }
            // A step that only cleans or caches may fail without failing the order.
            Ok(_) => assert!(rig.services.state().unwrap().find("app").is_some()),
        }
        if !reached {
            break;
        }
    }
    assert!(failures >= 8, "only {failures} steps failed the order");
}

#[test]
fn a_dry_run_only_describes() {
    let rig = published();
    let before = rig.snapshot();
    let target = Target::parse("app").unwrap();
    let outcome = rig.services.install(&target, false, true).unwrap();
    assert!(
        outcome.to_text().contains("Activar app 1.0.0"),
        "{}",
        outcome.to_text()
    );
    assert_eq!(rig.snapshot(), before);
}

#[test]
fn a_repository_outside_the_family_needs_a_yes() {
    let rig = Rig::new();
    let mut fixture = Fixture::new("stranger", "1.0.0");
    fixture.repository = "x/stranger".into();
    rig.publish(&fixture);
    let target = Target::parse("x/stranger").unwrap();
    let error = rig.services.install(&target, false, false).unwrap_err();
    assert!(error.contains("--yes"), "{error}");
    assert_eq!(
        rig.world.borrow().requests.len(),
        1,
        "only the catalog was asked"
    );
    rig.services.install(&target, true, false).unwrap();
    assert!(
        !rig.services
            .state()
            .unwrap()
            .find("stranger")
            .unwrap()
            .from_catalog
    );
}

#[test]
fn an_elevated_or_second_order_is_refused() {
    let rig = published();
    rig.world.borrow_mut().elevated = true;
    assert!(install(&rig, "app").unwrap_err().contains("administrador"));
    rig.world.borrow_mut().elevated = false;
    rig.world.borrow_mut().locked = true;
    assert!(install(&rig, "app").unwrap_err().contains("en ejecución"));
}

#[test]
fn without_our_folder_in_the_path_the_user_is_told() {
    let rig = published();
    rig.world.borrow_mut().path = None;
    install(&rig, "app").unwrap();
    assert!(rig.world.borrow().warnings[0].contains("self install"));
    assert!(install(&rig, "app")
        .unwrap_err()
        .contains("ya está instalada"));
}
