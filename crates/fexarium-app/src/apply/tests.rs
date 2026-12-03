//! The journal on its own: leftovers and what was changed outside.

use fexarium_domain::target::Target;

use crate::testing::{Fixture, Rig};

fn install(rig: &Rig) -> Result<(), String> {
    rig.publish(&Fixture::new("app", "1.0.0"));
    let target = Target::parse("app").unwrap();
    rig.services.install(&target, false, false).map(|_| ())
}

#[test]
fn a_folder_nobody_registered_is_not_overwritten() {
    let rig = Rig::new();
    let left = rig.layout().app_dir("app").join("1.0.0").join("mine.txt");
    rig.world.borrow_mut().put_file(&left, b"mine");
    let before = rig.snapshot();
    assert!(install(&rig).unwrap_err().contains("no está registrada"));
    assert_eq!(rig.snapshot(), before);
}

#[test]
fn a_folder_waiting_to_be_removed_gives_way() {
    let rig = Rig::new();
    let left = rig.layout().app_dir("app").join("1.0.0").join("old.txt");
    rig.world.borrow_mut().put_file(&left, b"old");
    rig.world
        .borrow_mut()
        .stuck
        .insert(rig.layout().app_dir("app").join("1.0.0"));
    let mut state = rig.services.state().unwrap();
    state.remove_later(r"apps\app\1.0.0".into());
    rig.services.save_state(&state).unwrap();
    // It cannot be removed while it is stuck, so the install fails and keeps it pending.
    assert!(install(&rig).is_err());
    rig.world.borrow_mut().stuck.clear();
    install(&rig).unwrap();
    assert!(!rig.services.ports.files.exists(&left));
    assert!(rig.services.state().unwrap().pending_removal.is_empty());
}
