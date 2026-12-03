//! The doctor on a healthy machine and on a damaged one.

use fexarium_domain::target::Target;
use fexarium_domain::version::Version;

use crate::outcome::{Finding, Outcome};
use crate::testing::{Fixture, Rig};

fn installed() -> Rig {
    let rig = Rig::new();
    rig.publish(&Fixture::new("app", "1.0.0"));
    let target = Target::parse("app").unwrap();
    rig.services.install(&target, false, false).unwrap();
    rig
}

fn doctor(rig: &Rig, fix: bool) -> Vec<Finding> {
    match rig.services.doctor(fix).unwrap() {
        Outcome::Health(findings) => findings,
        other => panic!("{other:?}"),
    }
}

#[test]
fn doctor_on_a_healthy_install_finds_nothing() {
    assert_eq!(doctor(&installed(), false), []);
}

#[test]
fn doctor_finds_a_missing_shim_and_fix_writes_it_again() {
    let rig = installed();
    let healthy = rig.snapshot();
    let file = rig.layout().shim_file("app");
    rig.world.borrow_mut().tree.remove(&file);
    let found = doctor(&rig, false);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].what.contains("app") && !found[0].fixed);
    assert!(doctor(&rig, true)[0].fixed);
    assert_eq!(rig.snapshot(), healthy);
}

#[test]
fn a_lost_junction_and_shortcut_are_made_again_from_the_state() {
    let rig = installed();
    let healthy = rig.snapshot();
    {
        let mut world = rig.world.borrow_mut();
        world.tree.remove(&rig.layout().current("app"));
        world.tree.remove(&rig.layout().shortcut("APP"));
        world.shortcuts.clear();
    }
    let found = doctor(&rig, true);
    assert!(
        found.len() >= 2 && found.iter().all(|f| f.fixed),
        "{found:?}"
    );
    assert_eq!(rig.snapshot(), healthy);
}

#[test]
fn leftovers_are_removed_but_a_folder_of_a_stranger_is_only_named() {
    let rig = installed();
    let layout = rig.layout().clone();
    let stranger = layout.version_dir("stranger", Version::new(1, 0, 0));
    let leftovers = [
        layout.staging_dir("app", Version::new(2, 0, 0)),
        layout.version_dir("app", Version::new(0, 9, 0)),
        layout.downloads().join("app.zip.part"),
    ];
    for path in leftovers.iter().chain([&stranger]) {
        rig.world.borrow_mut().put_file(&path.join("x"), b"x");
    }
    let found = doctor(&rig, true);
    assert_eq!(found.len(), 4, "{found:?}");
    assert_eq!(found.iter().filter(|f| f.fixed).count(), 3);
    let files = &rig.services.ports.files;
    assert!(leftovers.iter().all(|p| !files.exists(p)));
    assert!(files.exists(&stranger));
}

#[test]
fn what_waits_to_be_removed_is_retried_by_the_fix() {
    let rig = installed();
    let old = rig.layout().version_dir("app", Version::new(0, 9, 0));
    rig.world.borrow_mut().put_file(&old.join("x"), b"x");
    let mut state = rig.services.state().unwrap();
    state.remove_later(r"apps\app\0.9.0".into());
    rig.services.save_state(&state).unwrap();
    rig.world.borrow_mut().stuck.insert(old);
    assert!(!doctor(&rig, true)[0].fixed);
    rig.world.borrow_mut().stuck.clear();
    assert!(doctor(&rig, true)[0].fixed);
    assert!(rig.services.state().unwrap().pending_removal.is_empty());
}
