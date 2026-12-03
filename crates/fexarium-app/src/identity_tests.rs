//! An app never becomes another one, nor reaches into it.

use fexarium_domain::target::Target;

use crate::testing::{Fixture, Rig};

fn target(text: &str) -> Target {
    Target::parse(text).unwrap()
}

/// A release of a repository outside the catalog.
fn stranger(id: &str, version: &str) -> Fixture {
    let mut fixture = Fixture::new(id, version);
    fixture.repository = "x/stranger".into();
    fixture
}

fn install(rig: &Rig, fixture: &Fixture, name: &str, yes: bool) -> Result<(), String> {
    rig.publish(fixture);
    rig.services.install(&target(name), yes, false).map(|_| ())
}

#[test]
fn a_release_cannot_turn_into_another_installed_app() {
    let rig = Rig::new();
    install(&rig, &Fixture::new("app", "1.0.0"), "app", false).unwrap();
    install(&rig, &stranger("third", "1.0.0"), "x/stranger", true).unwrap();
    rig.publish(&stranger("app", "9.0.0"));
    let before = rig.snapshot();
    let error = rig
        .services
        .update(Some("third"), false, false, false)
        .unwrap_err();
    assert!(error.contains("id"), "{error}");
    assert_eq!(rig.snapshot(), before);
    let checked = rig.services.update(Some("third"), true, false, false);
    assert!(checked.is_err());
}

#[test]
fn a_repository_outside_the_family_cannot_take_a_name_of_the_catalog() {
    for taken in ["app", "fexarium"] {
        let rig = Rig::new();
        let mut fixture = stranger(taken, "1.0.0");
        fixture.commands = Vec::new();
        let error = install(&rig, &fixture, "x/stranger", true).unwrap_err();
        assert!(error.contains(taken), "{error}");
        assert_eq!(rig.services.state().unwrap().apps.len(), 0);
    }
}

#[test]
fn purge_keeps_a_data_folder_that_another_app_also_uses() {
    let rig = Rig::new();
    install(&rig, &Fixture::new("app", "1.0.0"), "app", false).unwrap();
    let mut sharing = stranger("third", "1.0.0");
    sharing.data = Some("app-data".into());
    install(&rig, &sharing, "x/stranger", true).unwrap();
    let folder = rig.layout().data_dir("app-data");
    rig.world.borrow_mut().put_file(&folder.join("x"), b"1");
    rig.services.uninstall("third", true, false, false).unwrap();
    assert!(rig.services.ports.files.exists(&folder));
    assert!(rig
        .world
        .borrow()
        .warnings
        .iter()
        .any(|w| w.contains("app-data")));
    rig.services.uninstall("app", true, false, false).unwrap();
    assert!(!rig.services.ports.files.exists(&folder));
}
