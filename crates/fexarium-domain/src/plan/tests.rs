//! One test for each refusal and one for each plan, comparing the whole list of changes.

use serde_json::{json, Value};

use super::*;
use crate::manifest::Manifest;
use crate::shim::Subsystem;
use crate::state::{InstalledApp, State};
use crate::version::Version;

/// A manifest with the commands and shortcuts named, each running `<name>.exe`.
fn manifest(id: &str, version: &str, commands: &[&str], shortcuts: &[&str]) -> Manifest {
    let programs = |names: &[&str], field: &str| -> Vec<Value> {
        names
            .iter()
            .map(|n| json!({ "name": n, field: format!("{n}.exe") }))
            .collect()
    };
    let text = json!({
        "schema": 1, "id": id, "name": "N", "description": "d", "version": version,
        "repository": format!("o/{id}"), "license": "MIT",
        "targets": { "windows-x86_64": {
            "asset": "a-{version}.zip", "entry": "a.exe", "min_os_build": 100 } },
        "commands": programs(commands, "path"),
        "shortcuts": programs(shortcuts, "target"),
        "data_dirs": [format!(r"%LOCALAPPDATA%\Fexarium\{id}")],
        "check": { "args": [], "expect_prefix": "a " }
    });
    Manifest::parse(&text.to_string()).unwrap()
}

fn app(version: &str) -> Manifest {
    manifest("app", version, &["app"], &["App"])
}

fn cli(version: &str) -> Manifest {
    manifest("fexarium", version, &["fexarium"], &[])
}

/// A state with `app` at each of the versions, updating one after another.
fn state_with(versions: &[&str]) -> State {
    let mut installed = InstalledApp::new(&app(versions[0]), true, 5);
    for version in &versions[1..] {
        installed = installed.moved_to(&app(version));
    }
    let mut state = State::default();
    state.put(installed);
    state
}

fn install_on(
    state: &State,
    manifest: &Manifest,
    existing: &Existing,
    os_build: u32,
) -> Result<Plan, Refusal> {
    let request = InstallRequest {
        manifest,
        from_catalog: true,
        existing,
        os_build,
        now_unix: 5,
    };
    plan_install(state, &request)
}

fn install(state: &State, manifest: &Manifest) -> Result<Plan, Refusal> {
    install_on(state, manifest, &Existing::default(), 100)
}

fn update_to(state: &State, manifest: &Manifest) -> Result<Plan, Refusal> {
    let existing = Existing::default();
    let request = UpdateRequest {
        manifest,
        existing: &existing,
        os_build: 100,
    };
    plan_update(state, &request)
}

fn rollback(state: &State, previous: &Manifest) -> Result<Plan, Refusal> {
    let existing = Existing::default();
    let request = RollbackRequest {
        id: "app",
        previous,
        existing: &existing,
    };
    plan_rollback(state, &request)
}

fn self_install(state: &State, manifest: &Manifest, ready: bool) -> Result<Plan, Refusal> {
    let existing = Existing::default();
    let request = SelfInstallRequest {
        manifest,
        existing: &existing,
        path_entry: "BIN",
        path_has_entry: ready,
        shim_ok: ready,
        now_unix: 5,
    };
    plan_self_install(state, &request)
}

fn self_installed() -> State {
    self_install(&State::default(), &cli("1.0.0"), false)
        .unwrap()
        .state
}

fn why(plan: Result<Plan, Refusal>) -> String {
    plan.expect_err("it was not refused").0
}

fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn extract(version: &str) -> Change {
    Change::Extract {
        id: "app".into(),
        version: v(version),
    }
}

fn activate(version: &str) -> Change {
    Change::Activate {
        id: "app".into(),
        version: v(version),
    }
}

fn shim(command: &str) -> Change {
    Change::WriteShim {
        id: "app".into(),
        command: command.into(),
        target: format!("{command}.exe"),
    }
}

fn shortcut(name: &str) -> Change {
    Change::WriteShortcut {
        id: "app".into(),
        name: name.into(),
        target: format!("{name}.exe"),
        description: "d".into(),
    }
}

fn no_shim(id: &str, command: &str) -> Change {
    Change::RemoveShim {
        id: id.into(),
        command: command.into(),
    }
}

fn no_shortcut(name: &str) -> Change {
    Change::RemoveShortcut {
        id: "app".into(),
        name: name.into(),
    }
}

fn folder(relative: &str) -> Change {
    Change::RemoveFolder {
        relative: relative.into(),
    }
}

#[test]
fn installing_writes_the_version_the_junction_its_commands_and_shortcuts() {
    let plan = install(&State::default(), &app("1.0.0")).unwrap();
    let expected = [
        extract("1.0.0"),
        activate("1.0.0"),
        shim("app"),
        shortcut("App"),
        Change::SaveState,
    ];
    assert_eq!(plan.changes, expected);
    assert_eq!(plan.state, state_with(&["1.0.0"]));
}

#[test]
fn an_installed_app_is_not_installed_again() {
    let error = why(install(&state_with(&["1.0.0"]), &app("2.0.0")));
    assert!(error.contains("ya está instalada (1.0.0)"), "{error}");
    assert!(error.contains("fexarium update app"), "{error}");
}

#[test]
fn an_older_windows_is_refused() {
    let error = why(install_on(
        &State::default(),
        &app("1.0.0"),
        &Existing::default(),
        99,
    ));
    assert!(error.contains("99"), "{error}");
}

#[test]
fn a_command_or_shortcut_of_another_app_is_refused() {
    let state = state_with(&["1.0.0"]);
    let command = manifest("other", "1.0.0", &["app"], &[]);
    assert!(why(install(&state, &command)).contains("ya es de app"));
    let link = manifest("other", "1.0.0", &[], &["APP"]);
    assert!(why(install(&state, &link)).contains("ya es de app"));
}

#[test]
fn a_file_nobody_registered_is_not_touched() {
    let taken = |bin: &str, link: &str| Existing {
        bin: vec![bin.into()],
        shortcuts: vec![link.into()],
    };
    for existing in [
        taken("App.EXE", "x"),
        taken("app.shim", "x"),
        taken("x", "app.lnk"),
    ] {
        let error = why(install_on(&State::default(), &app("1.0.0"), &existing, 100));
        assert!(error.contains("no lo toco"), "{error}");
    }
}

#[test]
fn updating_moves_to_the_new_version_and_keeps_one_previous() {
    let plan = update_to(&state_with(&["1.0.0", "1.1.0"]), &app("1.2.0")).unwrap();
    let expected = [
        extract("1.2.0"),
        activate("1.2.0"),
        Change::SaveState,
        folder(r"apps\app\1.0.0"),
    ];
    assert_eq!(plan.changes, expected);
    let app = plan.state.find("app").unwrap();
    assert_eq!((app.version, app.previous), (v("1.2.0"), Some(v("1.1.0"))));
}

#[test]
fn updating_writes_only_what_changed() {
    let new = manifest("app", "2.0.0", &["more"], &["App"]);
    let plan = update_to(&state_with(&["1.0.0"]), &new).unwrap();
    let expected = [
        extract("2.0.0"),
        activate("2.0.0"),
        no_shim("app", "app"),
        shim("more"),
        Change::SaveState,
    ];
    assert_eq!(plan.changes, expected);
}

#[test]
fn updating_to_the_version_left_by_a_rollback_downloads_nothing() {
    let state = state_with(&["1.0.0", "2.0.0", "1.0.0"]);
    let plan = update_to(&state, &app("2.0.0")).unwrap();
    assert_eq!(plan.changes, [activate("2.0.0"), Change::SaveState]);
}

#[test]
fn an_update_that_is_not_newer_is_refused() {
    let state = state_with(&["1.0.0"]);
    assert!(why(update_to(&state, &app("1.0.0"))).contains("al día"));
    assert!(why(update_to(&state, &app("0.9.0"))).contains("al día"));
    let nothing = State::default();
    assert!(why(update_to(&nothing, &app("1.0.0"))).contains("no está instalada"));
}

#[test]
fn rolling_back_swaps_the_current_and_the_previous_version() {
    let plan = rollback(&state_with(&["1.0.0", "2.0.0"]), &app("1.0.0")).unwrap();
    assert_eq!(plan.changes, [activate("1.0.0"), Change::SaveState]);
    let app = plan.state.find("app").unwrap();
    assert_eq!((app.version, app.previous), (v("1.0.0"), Some(v("2.0.0"))));
}

#[test]
fn there_is_no_rollback_without_a_good_previous_version() {
    let alone = state_with(&["1.0.0"]);
    assert!(why(rollback(&alone, &app("1.0.0"))).contains("anterior"));
    let two = state_with(&["1.0.0", "2.0.0"]);
    assert!(why(rollback(&two, &app("1.5.0"))).contains("no se puede volver atrás"));
    assert!(why(rollback(&State::default(), &app("1.0.0"))).contains("no está instalada"));
}

#[test]
fn uninstalling_takes_everything_away_and_purge_recycles_the_data_last() {
    let plan = plan_uninstall(&state_with(&["1.0.0", "2.0.0"]), "app", true).unwrap();
    let expected = [
        no_shortcut("App"),
        no_shim("app", "app"),
        Change::RemoveJunction { id: "app".into() },
        Change::SaveState,
        folder(r"apps\app\2.0.0"),
        folder(r"apps\app\1.0.0"),
        folder(r"apps\app"),
        Change::RecycleData { name: "app".into() },
    ];
    assert_eq!(plan.changes, expected);
    assert_eq!(plan.state, State::default());
    let kept = plan_uninstall(&state_with(&["1.0.0"]), "app", false).unwrap();
    assert_eq!(kept.changes.last(), Some(&folder(r"apps\app")));
}

#[test]
fn uninstall_refuses_what_is_not_there_and_fexarium_itself() {
    let nothing = State::default();
    assert!(why(plan_uninstall(&nothing, "app", false)).contains("no está instalada"));
    assert!(why(plan_uninstall(&nothing, "fexarium", false)).contains("self uninstall"));
}

#[test]
fn a_data_folder_that_is_not_ours_stops_a_purge() {
    let mut state = state_with(&["1.0.0"]);
    state.apps[0].manifest.data_dirs = vec![r"C:\Users".into()];
    assert!(why(plan_uninstall(&state, "app", true)).contains("fuera de"));
    assert!(plan_uninstall(&state, "app", false).is_ok());
}

#[test]
fn self_install_puts_the_cli_and_its_path_entry() {
    let plan = self_install(&State::default(), &cli("1.0.0"), false).unwrap();
    let id = || "fexarium".to_string();
    let expected = [
        Change::Extract {
            id: id(),
            version: v("1.0.0"),
        },
        Change::Activate {
            id: id(),
            version: v("1.0.0"),
        },
        Change::WriteShim {
            id: id(),
            command: id(),
            target: "fexarium.exe".into(),
        },
        Change::AddToPath {
            entry: "BIN".into(),
        },
        Change::SaveState,
    ];
    assert_eq!(plan.changes, expected);
    assert_eq!(plan.state.path_entry.as_deref(), Some("BIN"));
}

#[test]
fn self_install_again_only_repairs_what_is_missing() {
    let done = self_installed();
    let nothing = self_install(&done, &cli("1.0.0"), true).unwrap();
    assert_eq!(nothing.changes, []);
    let repair = self_install(&done, &cli("1.0.0"), false).unwrap();
    assert_eq!(repair.changes.len(), 2, "{:?}", repair.changes);
}

#[test]
fn self_install_refuses_another_version_or_another_app() {
    let done = self_installed();
    assert!(why(self_install(&done, &cli("2.0.0"), true)).contains("update fexarium"));
    let wrong = self_install(&State::default(), &app("1.0.0"), true);
    assert!(why(wrong).contains("no de fexarium"));
}

#[test]
fn self_uninstall_takes_the_cli_and_only_what_it_added() {
    let plan = plan_self_uninstall(&self_installed(), false).unwrap();
    let expected = [
        no_shim("fexarium", "fexarium"),
        Change::RemoveJunction {
            id: "fexarium".into(),
        },
        Change::RemoveFromPath {
            entry: "BIN".into(),
        },
        Change::SaveState,
        folder("bin"),
        folder("apps"),
        folder("cli"),
    ];
    assert_eq!(plan.changes, expected);
}

#[test]
fn self_uninstall_names_the_apps_that_stay() {
    let mut state = self_installed();
    state.put(InstalledApp::new(&app("1.0.0"), true, 0));
    assert!(why(plan_self_uninstall(&state, false)).contains("(app)"));
    assert!(plan_self_uninstall(&state, true).is_ok());
    assert!(why(plan_self_uninstall(&State::default(), false)).contains("self install"));
}

#[test]
fn final_changes_come_after_saving_the_state() {
    let plans = [
        install(&State::default(), &app("1.0.0")),
        update_to(&state_with(&["1.0.0", "1.1.0"]), &app("2.0.0")),
        rollback(&state_with(&["1.0.0", "2.0.0"]), &app("1.0.0")),
        plan_uninstall(&state_with(&["1.0.0"]), "app", true),
        plan_self_uninstall(&self_installed(), false),
    ];
    for plan in plans {
        let changes = plan.unwrap().changes;
        let saved = changes
            .iter()
            .position(|c| *c == Change::SaveState)
            .unwrap();
        assert!(
            changes[..saved].iter().all(|c| !c.is_final()),
            "{changes:?}"
        );
        assert!(
            changes[saved + 1..].iter().all(Change::is_final),
            "{changes:?}"
        );
    }
}

#[test]
fn a_command_whose_program_changed_kind_gets_its_shim_again() {
    let mut plan = update_to(&state_with(&["1.0.0"]), &app("2.0.0")).unwrap();
    plan.set_kind("app", "app", Subsystem::Window);
    assert_eq!(plan.changes[2], shim("app"));
    assert_eq!(plan.changes[3], Change::SaveState);
    let mut same = update_to(&state_with(&["1.0.0"]), &app("2.0.0")).unwrap();
    same.set_kind("app", "app", Subsystem::Console);
    assert_eq!(same.changes.len(), 3);
}

#[test]
fn a_new_shim_program_reaches_every_command_once() {
    let mut state = state_with(&["1.0.0"]);
    state.put(InstalledApp::new(&cli("1.0.0"), true, 0));
    let mut plan = update_to(&state, &manifest("app", "2.0.0", &["more"], &[])).unwrap();
    plan.rewrite_every_shim();
    let shims: Vec<&Change> = plan
        .changes
        .iter()
        .filter(|c| matches!(c, Change::WriteShim { .. }))
        .collect();
    assert_eq!(shims.len(), 2, "{shims:?}");
    assert_eq!(
        plan.changes.iter().rposition(|c| c == &Change::SaveState),
        Some(plan.changes.len() - 1)
    );
}

#[test]
fn an_update_from_another_repository_is_refused() {
    let state = state_with(&["1.0.0"]);
    let mut stranger = app("2.0.0");
    stranger.repository = "x/app".into();
    assert!(why(update_to(&state, &stranger)).contains("x/app"));
}
