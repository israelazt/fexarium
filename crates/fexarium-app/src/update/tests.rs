//! Updating and going back.

use fexarium_domain::ports::{CheckOutput, Redirect, Running};
use fexarium_domain::release::urls;
use fexarium_domain::target::Target;
use fexarium_domain::version::Version;

use super::*;
use crate::testing::{Fixture, Rig};

fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn install(rig: &Rig, fixture: &Fixture) {
    rig.publish(fixture);
    let target = Target::parse(&fixture.id).unwrap();
    rig.services.install(&target, false, false).unwrap();
}

/// A rig with `app` 1.0.0 installed and `version` published as the latest.
fn with_update(version: &str) -> Rig {
    let rig = Rig::new();
    install(&rig, &Fixture::new("app", "1.0.0"));
    rig.publish(&Fixture::new("app", version));
    rig
}

fn update(rig: &Rig) -> Result<Outcome, String> {
    rig.services.update(Some("app"), false, false, false)
}

fn versions(rig: &Rig) -> (Version, Option<Version>) {
    let state = rig.services.state().unwrap();
    let app = state.find("app").unwrap();
    (app.version, app.previous)
}

fn open(rig: &Rig, id: &str) {
    let image = rig.layout().version_dir(id, v("1.0.0")).join("x.exe");
    rig.world.borrow_mut().running.push(Running {
        pid: 42,
        image: image.to_string_lossy().into_owned(),
    });
}

#[test]
fn an_update_moves_only_the_junction_and_keeps_one_previous_version() {
    let rig = with_update("1.1.0");
    rig.world.borrow_mut().changes.clear();
    update(&rig).unwrap();
    let written: Vec<String> = rig.world.borrow().changes.clone();
    for untouched in ["replace_in_use", "write_shortcut", "write_path"] {
        assert!(
            !written.iter().any(|c| c.starts_with(untouched)),
            "{written:?}"
        );
    }
    assert_eq!(versions(&rig), (v("1.1.0"), Some(v("1.0.0"))));
    rig.publish(&Fixture::new("app", "1.2.0"));
    update(&rig).unwrap();
    let files = &rig.services.ports.files;
    assert!(!files.exists(&rig.layout().version_dir("app", v("1.0.0"))));
    assert!(files.exists(&rig.layout().version_dir("app", v("1.1.0"))));
}

#[test]
fn nothing_newer_is_not_an_error() {
    let rig = Rig::new();
    install(&rig, &Fixture::new("app", "1.0.0"));
    let outcome = update(&rig).unwrap();
    assert!(outcome.to_text().contains("al día"));
    let rows = rig.services.update(None, true, false, false).unwrap();
    assert_eq!(rows.to_text(), "app  1.0.0 (al día)");
}

#[test]
fn checking_and_a_dry_run_download_nothing() {
    let rig = with_update("2.0.0");
    let before = rig.snapshot();
    let rows = rig.services.update(None, true, false, false).unwrap();
    assert_eq!(rows.to_text(), "app  1.0.0 → 2.0.0");
    let planned = rig.services.update(None, false, false, true).unwrap();
    assert!(planned.to_text().contains("Activar app 2.0.0"));
    assert_eq!(rig.snapshot(), before);
    assert!(!rig
        .world
        .borrow()
        .requests
        .iter()
        .any(|u| u.contains("2.0.0.zip")));
}

#[test]
fn an_open_app_is_not_updated_without_close() {
    let rig = with_update("1.1.0");
    open(&rig, "app");
    let before = rig.snapshot();
    let error = update(&rig).unwrap_err();
    assert!(
        error.contains("x.exe, pid 42") && error.contains("--close"),
        "{error}"
    );
    assert_eq!(rig.snapshot(), before);
    rig.world.borrow_mut().stubborn.insert(42);
    let error = rig
        .services
        .update(Some("app"), false, true, false)
        .unwrap_err();
    assert!(error.contains("sigue abierta"), "{error}");
    rig.world.borrow_mut().stubborn.clear();
    rig.services
        .update(Some("app"), false, true, false)
        .unwrap();
    assert_eq!(rig.world.borrow().closed, [42, 42]);
}

#[test]
fn a_failed_update_changes_nothing() {
    for step in 1.. {
        let rig = with_update("1.1.0");
        let before = rig.snapshot();
        rig.world.borrow_mut().fault = Some((String::new(), step));
        let result = update(&rig);
        let reached = rig.world.borrow().fault.is_none();
        if let Err(error) = result {
            assert_eq!(rig.snapshot(), before, "step {step}: {error}");
        }
        if !reached {
            break;
        }
    }
}

#[test]
fn rollback_swaps_current_and_previous() {
    let rig = with_update("1.1.0");
    update(&rig).unwrap();
    rig.services.rollback("app", false).unwrap();
    assert_eq!(versions(&rig), (v("1.0.0"), Some(v("1.1.0"))));
    let junction = rig
        .services
        .ports
        .links
        .junction_target(&rig.layout().current("app"));
    assert_eq!(
        junction.unwrap(),
        Some(rig.layout().version_dir("app", v("1.0.0")))
    );
    let downloads = rig.world.borrow().requests.len();
    update(&rig).unwrap();
    assert_eq!(versions(&rig), (v("1.1.0"), Some(v("1.0.0"))));
    let asked = &rig.world.borrow().requests[downloads..];
    assert!(!asked.iter().any(|u| u.ends_with(".zip")), "{asked:?}");
}

#[test]
fn an_old_version_that_no_longer_answers_is_not_activated() {
    let rig = with_update("1.1.0");
    update(&rig).unwrap();
    rig.world.borrow_mut().check_answer = Some(CheckOutput {
        code: 1,
        first_line: String::new(),
    });
    let before = rig.snapshot();
    assert!(rig.services.rollback("app", false).is_err());
    assert_eq!(rig.snapshot(), before);
}

fn cli(version: &str) -> (Fixture, Vec<(String, Vec<u8>)>) {
    let mut fixture = Fixture::new("fexarium", version);
    fixture.repository = "israelazt/fexarium".into();
    fixture.shortcuts.clear();
    fixture.subsystem = 3;
    let mut files = fixture.files();
    files.push((SHIM_EXE.into(), format!("shim {version}").into_bytes()));
    (fixture, files)
}

#[test]
fn updating_fexarium_rewrites_every_shim() {
    let rig = Rig::new();
    let (fixture, files) = cli("1.0.0");
    rig.publish_files(&fixture, files);
    rig.services
        .install(&Target::parse("fexarium").unwrap(), false, false)
        .unwrap();
    install(&rig, &Fixture::new("app", "1.0.0"));
    let (fixture, files) = cli("1.1.0");
    rig.publish_files(&fixture, files);
    rig.services.update(None, false, false, false).unwrap();
    let world = rig.world.borrow();
    for command in ["app", "fexarium"] {
        let shim = world.file(&rig.layout().shim_exe(command));
        assert_eq!(shim, Some(b"shim 1.1.0".as_slice()), "{command}");
    }
}

#[test]
fn pending_removals_are_retried() {
    let rig = with_update("1.1.0");
    update(&rig).unwrap();
    let oldest = rig.layout().version_dir("app", v("1.0.0"));
    rig.world.borrow_mut().stuck.insert(oldest.clone());
    rig.publish(&Fixture::new("app", "1.2.0"));
    update(&rig).unwrap();
    assert_eq!(
        rig.services.state().unwrap().pending_removal,
        [r"apps\app\1.0.0"]
    );
    rig.world.borrow_mut().stuck.clear();
    update(&rig).unwrap();
    assert!(rig.services.state().unwrap().pending_removal.is_empty());
    assert!(!rig.services.ports.files.exists(&oldest));
}

#[test]
fn one_app_that_cannot_be_updated_does_not_stop_the_others() {
    let rig = with_update("1.1.0");
    install(&rig, &Fixture::new("other", "1.0.0"));
    rig.world
        .borrow_mut()
        .redirects
        .insert(urls::latest("o/other"), Redirect::NotFound);
    let error = rig.services.update(None, false, false, false).unwrap_err();
    assert!(
        error.contains("app actualizada a 1.1.0") && error.contains("other:"),
        "{error}"
    );
}
