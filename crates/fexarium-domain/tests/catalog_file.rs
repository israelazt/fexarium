//! Guard: the catalog published at the root of the repository is always valid.

use fexarium_domain::catalog::Catalog;

#[test]
fn the_catalog_file_of_this_repo_is_valid() {
    let catalog = Catalog::parse(include_str!("../../../catalog.json")).unwrap();
    assert!(catalog.find("fexarium").is_some());
    assert!(catalog.find("spectrifex").is_some());
}
