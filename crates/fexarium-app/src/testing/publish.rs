//! Releases published on the pretend web, as GitHub would serve them.

use serde_json::{json, Value};

use fexarium_domain::ports::Redirect;
use fexarium_domain::release::urls;

use super::{fake_sha_hex, Rig};

/// A release of an app with one command and one shortcut, both `<id>.exe`.
pub struct Fixture {
    pub id: String,
    pub version: String,
    pub tag: String,
    pub repository: String,
    pub commands: Vec<String>,
    pub shortcuts: Vec<String>,
    /// The subsystem of its programs: 2 window, 3 console.
    pub subsystem: u16,
    /// The name of its data folder; `<id>-data` when `None`.
    pub data: Option<String>,
}

/// The smallest bytes that read as a program.
pub fn program(subsystem: u16) -> Vec<u8> {
    let mut bytes = vec![0u8; 0x200];
    bytes[..2].copy_from_slice(b"MZ");
    bytes[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
    bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
    bytes[0x80 + 92..0x80 + 94].copy_from_slice(&subsystem.to_le_bytes());
    bytes
}

impl Fixture {
    pub fn new(id: &str, version: &str) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            tag: format!("v{version}"),
            repository: format!("o/{id}"),
            commands: vec![id.into()],
            shortcuts: vec![id.to_uppercase()],
            subsystem: 2,
            data: None,
        }
    }

    pub fn manifest(&self) -> String {
        let entry = format!("{}.exe", self.id);
        let commands: Vec<Value> = self
            .commands
            .iter()
            .map(|c| json!({ "name": c, "path": entry }))
            .collect();
        let shortcuts: Vec<Value> = self
            .shortcuts
            .iter()
            .map(|s| json!({ "name": s, "target": entry }))
            .collect();
        json!({
            "schema": 1, "id": self.id, "name": self.id, "description": "d",
            "version": self.version, "repository": self.repository, "license": "MIT",
            "targets": { "windows-x86_64": {
                "asset": format!("{}-{{version}}.zip", self.id),
                "entry": entry, "min_os_build": 19041 } },
            "commands": commands, "shortcuts": shortcuts,
            "data_dirs": [format!(r"%LOCALAPPDATA%\Fexarium\{}", self.data_folder())],
            "check": { "args": ["--version"], "expect_prefix": format!("{} ", self.id) }
        })
        .to_string()
    }

    fn data_folder(&self) -> String {
        let own = || format!("{}-data", self.id);
        self.data.clone().unwrap_or_else(own)
    }

    /// What the zip of this release holds.
    pub fn files(&self) -> Vec<(String, Vec<u8>)> {
        vec![
            ("fexarium.json".into(), self.manifest().into_bytes()),
            (format!("{}.exe", self.id), program(self.subsystem)),
        ]
    }

    pub fn asset(&self) -> String {
        format!("{}-{}.zip", self.id, self.version)
    }
}

impl Rig {
    /// Publishes the release and makes it the latest of its repository.
    pub fn publish(&self, fixture: &Fixture) {
        self.publish_files(fixture, fixture.files());
    }

    pub fn publish_files(&self, fixture: &Fixture, files: Vec<(String, Vec<u8>)>) {
        let (repository, tag, name) = (&fixture.repository, &fixture.tag, fixture.asset());
        let zip = format!("zip of {repository} {tag}").into_bytes();
        let sha = format!("{}  {name}\n", fake_sha_hex(&zip));
        let mut world = self.world.borrow_mut();
        let location = format!("https://github.com/{repository}/releases/tag/{tag}");
        world
            .redirects
            .insert(urls::latest(repository), Redirect::To(location));
        let pages = [
            (
                urls::manifest(repository, tag),
                fixture.manifest().into_bytes(),
            ),
            (urls::asset(repository, tag, &name), zip.clone()),
            (urls::sha256(repository, tag, &name), sha.into_bytes()),
        ];
        world.pages.extend(pages);
        world.zips.insert(zip, files);
    }
}

/// The catalog the pretend web publishes.
pub fn catalog_page() -> Vec<u8> {
    let apps: Vec<Value> = [("app", "o/app"), ("other", "o/other"), ("fexarium", "israelazt/fexarium")]
        .iter()
        .map(|(id, repository)| json!({ "id": id, "repository": repository, "description": format!("La app {id}") }))
        .collect();
    json!({ "schema": 1, "apps": apps })
        .to_string()
        .into_bytes()
}
