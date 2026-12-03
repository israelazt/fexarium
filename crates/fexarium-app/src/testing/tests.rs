//! Each fake records what it was asked.

use std::time::Duration;

use fexarium_domain::ports::{Redirect, Running, ShortcutSpec};
use fexarium_domain::user_path::PathValue;

use super::*;

#[test]
fn the_web_records_requests_and_downloads_into_the_pretend_disk() {
    let rig = Rig::new();
    let ports = &rig.services.ports;
    rig.world
        .borrow_mut()
        .pages
        .insert("u".into(), b"abc".to_vec());
    assert_eq!(ports.web.redirect_of("x"), Ok(Redirect::NotFound));
    assert_eq!(ports.web.text("u", 10), Ok(Some("abc".into())));
    assert!(ports.web.text("u", 2).is_err());
    let dest = rig.layout().downloads().join("a");
    let got = ports.web.download("u", &dest, &mut |_, _| {}).unwrap();
    assert_eq!((got.bytes, ports.files.exists(&dest)), (3, true));
    assert_eq!(rig.world.borrow().requests.len(), 4);
    assert_eq!(fake_sha_hex(b"abc").len(), 64);
}

#[test]
fn files_are_read_through_junctions_and_changes_are_recorded() {
    let rig = Rig::new();
    let (ports, layout) = (&rig.services.ports, rig.layout().clone());
    let version = layout.app_dir("a").join("1.0.0");
    ports.files.write_atomic(&version.join("f"), "x").unwrap();
    let current = layout.current("a");
    ports.links.point_junction(&current, &version).unwrap();
    assert_eq!(
        ports.files.read_text(&current.join("f")),
        Ok(Some("x".into()))
    );
    assert!(
        ports.files.remove(&current).is_err(),
        "a junction is not removed as a folder"
    );
    assert!(
        ports.files.remove(&rig.services.host.exe_dir).is_err(),
        "outside the places"
    );
    ports.links.remove_junction(&current).unwrap();
    assert!(ports.files.exists(&version.join("f")));
    assert!(rig
        .world
        .borrow()
        .changes
        .iter()
        .any(|c| c.starts_with("point_junction")));
}

#[test]
fn a_change_can_be_made_to_fail_once() {
    let rig = Rig::new();
    let files = &rig.services.ports.files;
    let path = rig.layout().cli().join("x");
    rig.world.borrow_mut().fault = Some(("write_atomic".into(), 2));
    assert!(files.write_atomic(&path, "1").is_ok());
    assert!(files.write_atomic(&path, "2").is_err());
    assert!(files.write_atomic(&path, "3").is_ok());
}

#[test]
fn shortcuts_the_path_the_lock_and_the_notices_are_kept() {
    let rig = Rig::new();
    let ports = &rig.services.ports;
    let lnk = rig.layout().shortcut("A");
    let spec = ShortcutSpec {
        target: "t".into(),
        workdir: "w".into(),
        description: "d".into(),
    };
    ports.links.write_shortcut(&lnk, &spec).unwrap();
    assert_eq!(ports.links.shortcut_target(&lnk), Ok(Some("t".into())));
    let value = PathValue {
        expand: false,
        text: "z".into(),
    };
    ports.user_path.write(&value).unwrap();
    ports.user_path.announce().unwrap();
    assert_eq!(ports.user_path.read(), Ok(Some(value)));
    let held = ports.files.lock().unwrap();
    assert!(ports.files.lock().is_err());
    drop(held);
    assert!(ports.files.lock().is_ok());
    ports.notices.warn("ojo");
    assert_eq!(
        (
            rig.world.borrow().announced,
            rig.world.borrow().warnings.len()
        ),
        (1, 1)
    );
}

#[test]
fn programs_the_machine_and_the_clock_answer_what_the_world_says() {
    let rig = Rig::new();
    let ports = &rig.services.ports;
    let folder = rig.layout().app_dir("a");
    rig.world.borrow_mut().running.push(Running {
        pid: 7,
        image: folder.join("x.exe").to_string_lossy().into_owned(),
    });
    assert_eq!(ports.programs.running_from(&folder).unwrap().len(), 1);
    assert_eq!(ports.programs.close(&[7], Duration::ZERO), Ok(vec![]));
    assert_eq!(rig.world.borrow().closed, [7]);
    assert_eq!(ports.machine.os_build(), Ok(26200));
    assert_eq!(ports.clock.unix_now(), 1_000_000);
}
