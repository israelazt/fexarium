//! Looking changes nothing.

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
fn list_does_not_touch_the_network() {
    let rig = installed();
    rig.world.borrow_mut().requests.clear();
    let text = rig.services.list().unwrap().to_text();
    assert_eq!(text, "app  1.0.0  o/app");
    assert!(rig.world.borrow().requests.is_empty());
}

#[test]
fn search_says_what_is_installed() {
    let rig = installed();
    let text = rig.services.search("").unwrap().to_text();
    assert!(text.contains("app  La app app [instalada 1.0.0]"), "{text}");
    assert!(rig
        .services
        .search("zzz")
        .unwrap()
        .to_text()
        .contains("1 h"));
}

#[test]
fn info_of_an_installed_app_needs_no_network_and_of_another_downloads_no_zip() {
    let rig = installed();
    rig.publish(&Fixture::new("other", "2.0.0"));
    rig.world.borrow_mut().requests.clear();
    let info = rig.services.info(&Target::parse("app").unwrap()).unwrap();
    assert!(info.to_text().contains("app 1.0.0 (instalada)"));
    assert!(rig.world.borrow().requests.is_empty());
    let info = rig.services.info(&Target::parse("other").unwrap()).unwrap();
    assert!(info.to_text().contains("other 2.0.0 (sin instalar)"));
    assert!(!rig
        .world
        .borrow()
        .requests
        .iter()
        .any(|u| u.ends_with(".zip")));
}
