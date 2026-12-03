//! The catalog and what a release must say of itself.

use fexarium_domain::ports::Redirect;
use fexarium_domain::release::urls;
use fexarium_domain::target::Target;

use super::*;
use crate::testing::{Fixture, Rig};

fn resolve(rig: &Rig, text: &str) -> Result<Resolved, String> {
    rig.services.resolve(&Target::parse(text).unwrap())
}

#[test]
fn a_catalog_name_resolves_to_its_latest_release() {
    let rig = Rig::new();
    rig.publish(&Fixture::new("app", "1.2.0"));
    let found = resolve(&rig, "app").unwrap();
    assert_eq!(
        (found.release.tag.as_str(), found.from_catalog),
        ("v1.2.0", true)
    );
    assert_eq!(found.release.repository, "o/app");
    assert!(resolve(&rig, "O/App").unwrap().from_catalog);
    assert!(resolve(&rig, "unknown").unwrap_err().contains("catálogo"));
}

#[test]
fn a_catalog_is_fresh_for_an_hour() {
    assert!(catalog_is_fresh(100, 100) && catalog_is_fresh(100, 3699));
    assert!(!catalog_is_fresh(100, 3700) && !catalog_is_fresh(100, 99));
}

#[test]
fn a_stale_catalog_is_refreshed_and_an_offline_one_is_used_with_a_warning() {
    let rig = Rig::new();
    rig.services.catalog().unwrap();
    rig.services.catalog().unwrap();
    assert_eq!(rig.world.borrow().requests, [urls::catalog()]);
    rig.world.borrow_mut().now_unix += 3600;
    rig.services.catalog().unwrap();
    assert_eq!(rig.world.borrow().requests.len(), 2);
    rig.world.borrow_mut().now_unix += 7200;
    rig.world.borrow_mut().offline = true;
    assert!(rig.services.catalog().unwrap().find("app").is_some());
    assert_eq!(rig.world.borrow().warnings.len(), 1);
}

#[test]
fn without_a_network_or_a_saved_one_the_catalog_inside_is_used() {
    let rig = Rig::new();
    rig.world.borrow_mut().offline = true;
    assert!(rig.services.catalog().unwrap().find("spectrifex").is_some());
}

#[test]
fn a_manifest_with_another_version_than_its_tag_is_refused() {
    let rig = Rig::new();
    let mut fixture = Fixture::new("app", "1.0.0");
    fixture.tag = "v2.0.0".into();
    rig.publish(&fixture);
    assert!(resolve(&rig, "app@2.0.0").unwrap_err().contains("version"));
}

#[test]
fn a_repo_whose_id_is_not_the_catalog_name_is_refused() {
    let rig = Rig::new();
    let mut fixture = Fixture::new("impostor", "1.0.0");
    fixture.repository = "o/app".into();
    rig.publish(&fixture);
    assert!(resolve(&rig, "app").unwrap_err().contains("impostor"));
}

#[test]
fn what_a_repository_does_not_have_is_said() {
    let rig = Rig::new();
    let latest = urls::latest("o/app");
    assert!(resolve(&rig, "app").unwrap_err().contains("no existe"));
    let none = Redirect::To("https://github.com/o/app/releases".into());
    rig.world
        .borrow_mut()
        .redirects
        .insert(latest.clone(), none);
    assert!(resolve(&rig, "app")
        .unwrap_err()
        .contains("no tiene versiones"));
    rig.world
        .borrow_mut()
        .redirects
        .insert(latest.clone(), Redirect::Other(503));
    assert!(resolve(&rig, "app").unwrap_err().contains("503"));
    let odd = Redirect::To("https://github.com/o/app/releases/tag/beta".into());
    rig.world.borrow_mut().redirects.insert(latest, odd);
    assert!(resolve(&rig, "app").unwrap_err().contains("beta"));
    assert!(resolve(&rig, "app@9.0.0")
        .unwrap_err()
        .contains("fexarium.json"));
}
