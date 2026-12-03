//! The rules of the contract, one test each.

use serde_json::{json, Value};

use super::*;

const SPECTRIFEX: &str = include_str!("../../tests/fixtures/spectrifex-0.0.1.json");

fn base() -> Value {
    serde_json::from_str(SPECTRIFEX).unwrap()
}

fn parse(value: &Value) -> Result<Manifest, String> {
    Manifest::parse(&value.to_string())
}

/// Changes one field (a JSON pointer) of a good manifest and says what happens.
fn with(pointer: &str, new: Value) -> Result<Manifest, String> {
    let mut value = base();
    *value.pointer_mut(pointer).expect(pointer) = new;
    parse(&value)
}

fn refused(pointer: &str, new: &Value, field: &str) {
    let error = with(pointer, new.clone()).expect_err(&format!("{pointer} = {new} passed"));
    assert!(error.contains(field), "{pointer} = {new}: {error}");
}

#[test]
fn the_spectrifex_release_manifest_is_valid() {
    let manifest = Manifest::parse(SPECTRIFEX).unwrap();
    assert_eq!(manifest.id, "spectrifex");
    assert_eq!(manifest.version, Version::new(0, 0, 1));
    assert_eq!(
        manifest.asset_name().unwrap(),
        "spectrifex-0.0.1-windows-x86_64.zip"
    );
    assert_eq!(manifest.check_line(), "spectrifex 0.0.1");
    assert_eq!(manifest.target().unwrap().min_os_build, 19041);
}

#[test]
fn the_cli_manifest_of_this_repo_is_valid() {
    let manifest = Manifest::parse(include_str!("../../../../fexarium.json")).unwrap();
    assert_eq!(manifest.id, OWN_ID);
}

#[test]
fn a_newer_schema_asks_to_update_fexarium() {
    let error = parse(&json!({ "schema": 2, "anything": [] })).unwrap_err();
    assert!(
        error.contains("schema 2") && error.contains("fexarium update fexarium"),
        "{error}"
    );
    refused("/schema", &json!(0), "schema");
}

#[test]
fn broken_json_is_an_error_not_a_panic() {
    for bad in ["", "{", "[]", "null", "{\"schema\":1}"] {
        assert!(Manifest::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn unknown_fields_are_ignored() {
    let mut value = base();
    value["future"] = json!({ "a": 1 });
    value["targets"]["linux-x86_64"] = json!("whatever");
    value["targets"]["windows-x86_64"]["extra"] = json!(true);
    assert!(parse(&value)
        .unwrap()
        .same_as(&Manifest::parse(SPECTRIFEX).unwrap()));
}

#[test]
fn a_manifest_that_changes_one_value_is_not_the_same() {
    let other = with("/description", json!("otra")).unwrap();
    assert!(!other.same_as(&Manifest::parse(SPECTRIFEX).unwrap()));
}

#[test]
fn a_bad_id_is_refused() {
    refused("/id", &json!("Spec"), "«Spec»");
    refused("/id", &json!("bin"), "id");
}

#[test]
fn name_description_and_license_must_say_something_short() {
    refused("/name", &json!(""), "name");
    refused("/name", &json!("a".repeat(65)), "name");
    refused("/description", &json!("a\nb"), "description");
    refused("/description", &json!("a".repeat(201)), "description");
    refused("/license", &json!(" "), "license");
}

#[test]
fn a_version_that_is_not_x_y_z_is_refused() {
    refused("/version", &json!("1.0.0-beta"), "1.0.0-beta");
}

#[test]
fn a_bad_repository_is_refused() {
    refused("/repository", &json!("a/b/c"), "repository");
}

#[test]
fn there_must_be_a_version_for_windows() {
    let error = with("/targets", json!({ "linux-x86_64": {} })).unwrap_err();
    assert!(error.contains("windows-x86_64"), "{error}");
}

#[test]
fn the_asset_is_a_zip_name_with_the_version() {
    for bad in [
        "a.zip",
        "a-{version}.7z",
        "d/a-{version}.zip",
        "..\\a-{version}.zip",
    ] {
        refused("/targets/windows-x86_64/asset", &json!(bad), "asset");
    }
}

#[test]
fn everything_that_runs_is_a_program_inside_the_package() {
    for bad in ["..\\x.exe", "C:\\x.exe", "x.cmd"] {
        refused("/targets/windows-x86_64/entry", &json!(bad), "entry");
        refused("/commands/0/path", &json!(bad), "commands[].path");
        refused("/shortcuts/0/target", &json!(bad), "shortcuts[].target");
    }
}

#[test]
fn commands_have_good_names_and_do_not_repeat() {
    refused("/commands/0/name", &json!("A b"), "commands[].name");
    let twice = json!([{ "name": "a", "path": "a.exe" }, { "name": "a", "path": "b.exe" }]);
    refused("/commands", &twice, "commands[].name");
}

#[test]
fn only_fexarium_may_take_its_own_command_names() {
    refused("/commands/0/name", &json!("fexarium"), "commands[].name");
    refused(
        "/commands/0/name",
        &json!("fexarium-shim"),
        "commands[].name",
    );
}

#[test]
fn shortcuts_have_good_names_and_do_not_repeat_by_case() {
    refused("/shortcuts/0/name", &json!("a?"), "shortcuts[].name");
    let twice = json!([{ "name": "A", "target": "a.exe" }, { "name": "a", "target": "a.exe" }]);
    refused("/shortcuts", &twice, "shortcuts[].name");
}

#[test]
fn a_data_dir_outside_the_family_folder_is_refused() {
    let error = with("/data_dirs", json!(["%LOCALAPPDATA%\\Otra"])).unwrap_err();
    assert!(
        error.contains(r"fuera de %LOCALAPPDATA%\Fexarium"),
        "{error}"
    );
}

#[test]
fn the_check_expects_something() {
    refused("/check/expect_prefix", &json!(""), "check.expect_prefix");
    assert!(with("/check/args", json!([])).is_ok());
}
