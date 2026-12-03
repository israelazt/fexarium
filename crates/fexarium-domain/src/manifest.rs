//! The install contract (`fexarium.json`, schema 1): what an app says about itself, read
//! and checked. This is the truth of the contract; `MANIFEST.md` only explains it.

use serde::{Deserialize, Serialize};

use crate::description::Descriptions;
use crate::names;
use crate::texts;
use crate::version::Version;

/// The schema this program understands.
pub const SCHEMA: u32 = 1;

/// Longest `name` and `description`, in characters.
const NAME_MAX: usize = 64;
const DESCRIPTION_MAX: usize = 200;

/// The id of fexarium itself, the only app that may take its own command names.
pub const OWN_ID: &str = "fexarium";
const OWN_COMMANDS: [&str; 2] = [OWN_ID, "fexarium-shim"];

/// A checked `fexarium.json`. Unknown fields are ignored, so schema 1 can grow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub schema: u32,
    pub id: String,
    pub name: String,
    pub description: String,
    /// The description in other languages; optional.
    #[serde(default, skip_serializing_if = "Descriptions::is_empty")]
    pub descriptions: Descriptions,
    pub version: Version,
    /// `owner/repo` on GitHub.
    pub repository: String,
    pub license: String,
    pub targets: Targets,
    #[serde(default)]
    pub commands: Vec<Command>,
    #[serde(default)]
    pub shortcuts: Vec<Shortcut>,
    #[serde(default)]
    pub data_dirs: Vec<String>,
    pub check: Check,
}

/// The targets of a release. Version 1 of the CLI only knows Windows on x86_64.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Targets {
    #[serde(
        rename = "windows-x86_64",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub windows_x86_64: Option<PlatformTarget>,
}

/// What one platform downloads and runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformTarget {
    /// Name of the zip, with `{version}` in it.
    pub asset: String,
    /// The program the check runs, relative to the folder of the version.
    pub entry: String,
    /// Oldest build of Windows it runs on; 0 means any.
    #[serde(default)]
    pub min_os_build: u32,
}

/// A command the app adds to the terminal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub name: String,
    pub path: String,
}

/// An entry of the Start menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shortcut {
    pub name: String,
    pub target: String,
}

/// How to ask the installed program whether it works.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub args: Vec<String>,
    /// The first line it writes must be exactly this followed by the version.
    pub expect_prefix: String,
}

impl Manifest {
    /// Reads and checks a manifest. The schema is looked at first: a newer one may have
    /// changed everything else.
    pub fn parse(text: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| texts::bad_manifest(&e.to_string()))?;
        match value.get("schema").and_then(serde_json::Value::as_u64) {
            Some(schema) if schema > u64::from(SCHEMA) => return Err(texts::newer_schema(schema)),
            _ => {}
        }
        let manifest: Self =
            serde_json::from_value(value).map_err(|e| texts::bad_manifest(&e.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Every rule of the contract.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != SCHEMA {
            return Err(texts::bad_field("schema", &self.schema.to_string()));
        }
        self.validate_identity()?;
        self.validate_target()?;
        self.validate_commands()?;
        self.validate_shortcuts()?;
        self.validate_data_and_check()
    }

    fn validate_identity(&self) -> Result<(), String> {
        require(names::is_valid_id(&self.id), "id", &self.id)?;
        require(is_text(&self.name, NAME_MAX), "name", &self.name)?;
        require(
            is_text(&self.description, DESCRIPTION_MAX),
            "description",
            &self.description,
        )?;
        for other in self.descriptions.values() {
            require(is_text(other, DESCRIPTION_MAX), "descriptions", other)?;
        }
        require(
            names::is_valid_repository(&self.repository),
            "repository",
            &self.repository,
        )?;
        require(!self.license.trim().is_empty(), "license", &self.license)
    }

    fn validate_target(&self) -> Result<(), String> {
        let target = self.target()?;
        let asset = self.asset_name()?;
        let is_zip = target.asset.contains("{version}")
            && asset.ends_with(".zip")
            && names::safe_relative_path(&asset).is_some_and(|parts| parts.len() == 1);
        require(is_zip, "asset", &target.asset)?;
        require_program("entry", &target.entry)
    }

    fn validate_commands(&self) -> Result<(), String> {
        for (index, command) in self.commands.iter().enumerate() {
            let own = OWN_COMMANDS.contains(&command.name.as_str()) && self.id != OWN_ID;
            let valid = names::is_valid_command(&command.name) && !own;
            require(valid, "commands[].name", &command.name)?;
            let repeated = self.commands[..index]
                .iter()
                .any(|c| c.name == command.name);
            require(!repeated, "commands[].name", &command.name)?;
            require_program("commands[].path", &command.path)?;
        }
        Ok(())
    }

    fn validate_shortcuts(&self) -> Result<(), String> {
        for (index, shortcut) in self.shortcuts.iter().enumerate() {
            let name = &shortcut.name;
            require(
                names::is_valid_shortcut_name(name),
                "shortcuts[].name",
                name,
            )?;
            // Windows does not tell names apart by case.
            let repeated = self.shortcuts[..index]
                .iter()
                .any(|s| s.name.to_lowercase() == name.to_lowercase());
            require(!repeated, "shortcuts[].name", name)?;
            require_program("shortcuts[].target", &shortcut.target)?;
        }
        Ok(())
    }

    fn validate_data_and_check(&self) -> Result<(), String> {
        for dir in &self.data_dirs {
            if names::data_dir_name(dir).is_none() {
                return Err(texts::data_dir_outside(dir));
            }
        }
        let prefix = &self.check.expect_prefix;
        require(!prefix.is_empty(), "check.expect_prefix", prefix)
    }

    /// The Windows target, the only one this version installs.
    pub fn target(&self) -> Result<&PlatformTarget, String> {
        self.targets
            .windows_x86_64
            .as_ref()
            .ok_or_else(|| texts::no_windows_target().to_string())
    }

    /// The name of the zip of this version.
    pub fn asset_name(&self) -> Result<String, String> {
        Ok(self
            .target()?
            .asset
            .replace("{version}", &self.version.to_string()))
    }

    /// The line the check must write.
    pub fn check_line(&self) -> String {
        format!("{}{}", self.check.expect_prefix, self.version)
    }

    /// Equal as data: what matters of the contract, not how it was written.
    pub fn same_as(&self, other: &Self) -> bool {
        self == other
    }
}

fn is_text(text: &str, max: usize) -> bool {
    !text.trim().is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control)
}

fn require(holds: bool, field: &str, value: &str) -> Result<(), String> {
    if holds {
        Ok(())
    } else {
        Err(texts::bad_field(field, value))
    }
}

fn require_program(field: &str, path: &str) -> Result<(), String> {
    require(names::program_path(path).is_some(), field, path)
}

#[cfg(test)]
mod tests;
