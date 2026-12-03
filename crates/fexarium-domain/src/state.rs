//! `cli\installed.json`: what fexarium installed. Only what is written here may be
//! overwritten or removed.

use serde::{Deserialize, Serialize};

use crate::manifest::Manifest;
use crate::names;
use crate::shim::Subsystem;
use crate::texts;
use crate::version::Version;

const SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub schema: u32,
    /// Exactly what `self install` added to the `PATH`; `null` when it was there already.
    pub path_entry: Option<String>,
    pub apps: Vec<InstalledApp>,
    /// Folders, relative to the root, still to be removed.
    pub pending_removal: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledApp {
    pub id: String,
    pub repository: String,
    pub from_catalog: bool,
    pub version: Version,
    /// The version `rollback` goes back to.
    pub previous: Option<Version>,
    pub installed_at_unix: u64,
    pub commands: Vec<InstalledCommand>,
    /// The `fexarium.json` of the active version.
    pub manifest: Manifest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledCommand {
    pub name: String,
    pub kind: Subsystem,
}

impl InstalledApp {
    /// An app just installed. The kind of each command is read from its program later.
    pub fn new(manifest: &Manifest, from_catalog: bool, now_unix: u64) -> Self {
        Self {
            id: manifest.id.clone(),
            repository: manifest.repository.clone(),
            from_catalog,
            version: manifest.version,
            previous: None,
            installed_at_unix: now_unix,
            commands: commands_of(manifest, &[]),
            manifest: manifest.clone(),
        }
    }

    /// The app with another version active; the one it had becomes the previous.
    pub fn moved_to(&self, manifest: &Manifest) -> Self {
        Self {
            version: manifest.version,
            previous: Some(self.version),
            commands: commands_of(manifest, &self.commands),
            manifest: manifest.clone(),
            ..self.clone()
        }
    }
}

/// The commands of a manifest, with the kinds already known.
fn commands_of(manifest: &Manifest, known: &[InstalledCommand]) -> Vec<InstalledCommand> {
    manifest
        .commands
        .iter()
        .map(|c| InstalledCommand {
            name: c.name.clone(),
            kind: known
                .iter()
                .find(|k| k.name == c.name)
                .map_or_else(Subsystem::default, |k| k.kind),
        })
        .collect()
}

impl Default for State {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            path_entry: None,
            apps: Vec::new(),
            pending_removal: Vec::new(),
        }
    }
}

impl State {
    /// The state of a file; nothing installed when there is no file.
    pub fn parse(text: Option<&str>) -> Result<Self, String> {
        let Some(text) = text else {
            return Ok(Self::default());
        };
        let state: Self =
            serde_json::from_str(text).map_err(|e| texts::bad_state(&e.to_string()))?;
        state.validate()?;
        Ok(state)
    }

    /// The names in the file become paths: a file edited by hand is checked again.
    fn validate(&self) -> Result<(), String> {
        if self.schema != SCHEMA {
            return Err(texts::bad_state(&format!("schema {}", self.schema)));
        }
        for app in &self.apps {
            app.manifest.validate().map_err(|e| texts::bad_state(&e))?;
            let commands = app
                .commands
                .iter()
                .all(|c| names::is_valid_command(&c.name));
            if !names::is_valid_id(&app.id) || app.id != app.manifest.id || !commands {
                return Err(texts::bad_state(&app.id));
            }
        }
        match self
            .pending_removal
            .iter()
            .find(|p| names::safe_relative_path(p).is_none())
        {
            Some(bad) => Err(texts::bad_state(bad)),
            None => Ok(()),
        }
    }

    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }

    pub fn find(&self, id: &str) -> Option<&InstalledApp> {
        self.apps.iter().find(|a| a.id == id)
    }

    /// The app that owns a command of `bin`.
    pub fn owner_of_command(&self, name: &str) -> Option<&InstalledApp> {
        self.apps
            .iter()
            .find(|a| a.commands.iter().any(|c| c.name.eq_ignore_ascii_case(name)))
    }

    /// The app that owns a shortcut of the Start menu.
    pub fn owner_of_shortcut(&self, name: &str) -> Option<&InstalledApp> {
        let wanted = name.to_lowercase();
        self.apps.iter().find(|a| {
            a.manifest
                .shortcuts
                .iter()
                .any(|s| s.name.to_lowercase() == wanted)
        })
    }

    /// Adds the app, or puts it where the one with its id was.
    pub fn put(&mut self, app: InstalledApp) {
        match self.apps.iter_mut().find(|a| a.id == app.id) {
            Some(found) => *found = app,
            None => self.apps.push(app),
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.apps.retain(|a| a.id != id);
    }

    pub fn remove_later(&mut self, relative: String) {
        if !self.pending_removal.contains(&relative) {
            self.pending_removal.push(relative);
        }
    }

    /// Takes back any pending removal of `relative` or of a folder that holds it: it is
    /// about to be used again.
    pub fn keep(&mut self, relative: &str) {
        self.pending_removal
            .retain(|pending| !holds(pending, relative));
    }

    /// Whether `relative`, or a folder that holds it, is still to be removed.
    pub fn waits_removal(&self, relative: &str) -> bool {
        self.pending_removal
            .iter()
            .any(|pending| holds(pending, relative))
    }
}

/// Whether `relative` is the folder `outer` or something inside it.
fn holds(outer: &str, relative: &str) -> bool {
    relative
        .strip_prefix(outer)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WRITTEN: &str = r#"{
  "schema": 1,
  "path_entry": "%LOCALAPPDATA%\\Fexarium\\bin",
  "apps": [
    {
      "id": "spectrifex",
      "repository": "israelazt/spectrifex",
      "from_catalog": true,
      "version": "0.0.1",
      "previous": null,
      "installed_at_unix": 1764500000,
      "commands": [
        {
          "name": "spectrifex",
          "kind": "window"
        }
      ],
      "manifest": {
        "schema": 1,
        "id": "spectrifex",
        "name": "Spectrifex",
        "description": "d",
        "version": "0.0.1",
        "repository": "israelazt/spectrifex",
        "license": "MIT",
        "targets": {
          "windows-x86_64": {
            "asset": "spectrifex-{version}-windows-x86_64.zip",
            "entry": "spectrifex.exe",
            "min_os_build": 19041
          }
        },
        "commands": [
          {
            "name": "spectrifex",
            "path": "spectrifex.exe"
          }
        ],
        "shortcuts": [
          {
            "name": "Spectrifex",
            "target": "spectrifex.exe"
          }
        ],
        "data_dirs": [
          "%LOCALAPPDATA%\\Fexarium\\Spectrifex"
        ],
        "check": {
          "args": [
            "--version"
          ],
          "expect_prefix": "spectrifex "
        }
      }
    }
  ],
  "pending_removal": [
    "apps\\fexarium\\0.0.1"
  ]
}
"#;

    fn written() -> State {
        State::parse(Some(&WRITTEN.replace("\r\n", "\n"))).unwrap()
    }

    #[test]
    fn the_state_json_names_are_stable() {
        assert_eq!(written().to_json(), WRITTEN.replace("\r\n", "\n"));
    }

    #[test]
    fn no_file_means_nothing_installed() {
        assert_eq!(State::parse(None).unwrap(), State::default());
    }

    #[test]
    fn a_state_edited_into_something_unsafe_is_refused() {
        let edits = [
            ("\"schema\": 1,\n  \"path", "\"schema\": 2,\n  \"path"),
            (
                r#""name": "spectrifex",
          "kind""#,
                r#""name": "..",
          "kind""#,
            ),
            (r#""apps\\fexarium\\0.0.1""#, r#""..\\x""#),
            (
                r#""id": "spectrifex",
      "repository""#,
                r#""id": "other",
      "repository""#,
            ),
        ];
        let good = WRITTEN.replace("\r\n", "\n");
        for (from, to) in edits {
            let from = from.replace("\r\n", "\n");
            assert!(good.contains(&from), "{from}");
            let bad = good.replace(&from, &to.replace("\r\n", "\n"));
            assert!(State::parse(Some(&bad)).is_err(), "{to}");
        }
    }

    #[test]
    fn commands_and_shortcuts_know_their_owner_ignoring_case() {
        let state = written();
        assert_eq!(
            state.owner_of_command("Spectrifex").unwrap().id,
            "spectrifex"
        );
        assert_eq!(
            state.owner_of_shortcut("SPECTRIFEX").unwrap().id,
            "spectrifex"
        );
        assert!(state.owner_of_command("other").is_none());
    }

    #[test]
    fn a_folder_used_again_is_no_longer_pending() {
        let mut state = State::default();
        for pending in [r"apps\a", r"apps\a\1.0.0", r"apps\ab", r"apps\b\1.0.0"] {
            state.remove_later(pending.to_string());
        }
        state.keep(r"apps\a\1.0.0");
        assert_eq!(state.pending_removal, [r"apps\ab", r"apps\b\1.0.0"]);
    }

    #[test]
    fn a_folder_waits_removal_only_by_itself_or_by_one_that_holds_it() {
        let mut state = State::default();
        state.remove_later(r"apps\ap".into());
        state.remove_later(r"apps\b\1.0.1".into());
        assert!(state.waits_removal(r"apps\ap\1.0.0"));
        assert!(state.waits_removal(r"apps\b\1.0.1"));
        assert!(!state.waits_removal(r"apps\app\1.0.0"));
        assert!(!state.waits_removal(r"apps\b\1.0.10"));
    }
}
