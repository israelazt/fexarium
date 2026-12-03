//! Uninstalling: only what was installed, and the data only when asked.

use fexarium_domain::target::Target;

use crate::testing::{Fixture, Rig};

fn installed() -> Rig {
    let rig = Rig::new();
    rig.publish(&Fixture::new("app", "1.0.0"));
    let target = Target::parse("app").unwrap();
    rig.services.install(&target, false, false).unwrap();
    rig
}

#[test]
fn installing_and_uninstalling_leaves_only_the_state() {
    let rig = Rig::new();
    let before = rig.snapshot();
    rig.publish(&Fixture::new("app", "1.0.0"));
    let target = Target::parse("app").unwrap();
    rig.services.install(&target, false, false).unwrap();
    rig.services.uninstall("app", false, false, false).unwrap();
    let mut after = rig.snapshot();
    after.tree.remove(&rig.layout().state_file());
    assert_eq!(after, before);
    assert!(rig.services.state().unwrap().apps.is_empty());
}

#[test]
fn purge_sends_only_the_family_data_folders_to_the_recycle_bin() {
    let rig = installed();
    let data = rig.layout().data_dir("app-data");
    let other = rig.layout().data_dir("other-data");
    for folder in [&data, &other] {
        rig.world.borrow_mut().put_file(&folder.join("x"), b"x");
    }
    rig.services.uninstall("app", true, false, false).unwrap();
    assert_eq!(rig.world.borrow().recycled, [data]);
    assert!(rig.services.ports.files.exists(&other.join("x")));
}

#[test]
fn without_purge_the_data_stays() {
    let rig = installed();
    let data = rig.layout().data_dir("app-data").join("x");
    rig.world.borrow_mut().put_file(&data, b"x");
    rig.services
        .uninstall("o/app", false, false, false)
        .unwrap();
    assert!(rig.world.borrow().recycled.is_empty());
    assert!(rig.services.ports.files.exists(&data));
}

#[test]
fn a_shortcut_changed_by_the_user_is_left_alone() {
    let rig = installed();
    let lnk = rig.layout().shortcut("APP");
    if let Some(shortcut) = rig.world.borrow_mut().shortcuts.get_mut(&lnk) {
        shortcut.target = "elsewhere.exe".into();
    }
    rig.services.uninstall("app", false, false, false).unwrap();
    assert!(rig.services.ports.files.exists(&lnk));
    assert!(rig.world.borrow().warnings[0].contains("cambió fuera"));
}

#[test]
fn a_dry_run_and_a_missing_app_change_nothing() {
    let rig = installed();
    let before = rig.snapshot();
    let outcome = rig.services.uninstall("app", true, false, true).unwrap();
    assert!(
        outcome.to_text().contains("Papelera"),
        "{}",
        outcome.to_text()
    );
    assert!(rig
        .services
        .uninstall("nothing", false, false, false)
        .is_err());
    assert_eq!(rig.snapshot(), before);
}
