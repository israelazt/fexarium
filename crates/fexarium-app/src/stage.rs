//! Bringing a release to the machine and proving it works before anything points at it
//! (decision D6): hash, contract, files and check.

use std::path::{Path, PathBuf};
use std::time::Duration;

use fexarium_domain::manifest::Manifest;
use fexarium_domain::names;
use fexarium_domain::release::{parse_sha256_line, urls};
use fexarium_domain::shim::{subsystem, Subsystem, PE_HEAD};
use fexarium_domain::texts;

use crate::resolve::Resolved;
use crate::services::Services;

const CHECK_TIME: Duration = Duration::from_secs(10);
/// The largest `.sha256` that is read.
const SHA_MAX: u64 = 4096;

/// The kind of program behind each command.
pub type Kinds = Vec<(String, Subsystem)>;

impl Services {
    /// Downloads, unpacks and checks a release into its staging folder. When it fails
    /// nothing of it is left.
    pub fn prepare(&self, resolved: &Resolved) -> Result<Kinds, String> {
        let manifest = &resolved.manifest;
        let staging = self.layout.staging_dir(&manifest.id, manifest.version);
        let zip = self.layout.downloads().join(manifest.asset_name()?);
        let result = self
            .fetch(resolved, &zip)
            .and_then(|()| self.unpack(&zip, &staging))
            .and_then(|()| self.verify(manifest, &staging));
        self.discard_file(&zip);
        if result.is_err() {
            self.discard_staging(&manifest.id, &staging);
        }
        result
    }

    /// The zip, with the hash its release publishes.
    fn fetch(&self, resolved: &Resolved, zip: &Path) -> Result<(), String> {
        let release = &resolved.release;
        let name = resolved.manifest.asset_name()?;
        let (repository, tag) = (&release.repository, &release.tag);
        let sha_url = urls::sha256(repository, tag, &name);
        let line = self.ports.web.text(&sha_url, SHA_MAX)?;
        let expected =
            parse_sha256_line(&line.ok_or_else(|| texts::not_published(&sha_url))?, &name)?;

        self.ports.files.create_dir(&self.layout.downloads())?;
        let part = part_of(zip);
        let label = format!("{} {}", resolved.manifest.id, release.version);
        let got = self.ports.web.download(
            &urls::asset(repository, tag, &name),
            &part,
            &mut |done, total| self.ports.notices.progress(&label, done, total),
        )?;
        if got.sha256 != expected {
            self.discard_file(&part);
            return Err(texts::wrong_sha256(&name));
        }
        self.ports.files.remove(zip)?;
        self.ports.files.rename(&part, zip)
    }

    fn unpack(&self, zip: &Path, staging: &Path) -> Result<(), String> {
        self.ports.files.remove(staging)?;
        self.ports.files.create_dir(staging)?;
        self.ports.files.extract_zip(zip, staging).map(|_| ())
    }

    /// The folder holds what the contract says, and its program answers the check.
    pub fn verify(&self, manifest: &Manifest, folder: &Path) -> Result<Kinds, String> {
        let inner = self.ports.files.read_text(&folder.join("fexarium.json"))?;
        let inner = Manifest::parse(&inner.ok_or(texts::zip_without_manifest())?)?;
        if !inner.same_as(manifest) {
            return Err(texts::zip_manifest_differs().to_string());
        }
        let entry = self.program_in(folder, &manifest.target()?.entry)?;
        for shortcut in &manifest.shortcuts {
            self.program_in(folder, &shortcut.target)?;
        }
        let mut kinds = Kinds::new();
        for command in &manifest.commands {
            let program = self.program_in(folder, &command.path)?;
            let head = self.ports.files.read_head(&program, PE_HEAD)?;
            let kind = subsystem(&head).ok_or_else(|| texts::not_a_program(&command.path))?;
            kinds.push((command.name.clone(), kind));
        }
        self.check(manifest, &entry, folder)?;
        Ok(kinds)
    }

    fn check(&self, manifest: &Manifest, entry: &Path, folder: &Path) -> Result<(), String> {
        let answer =
            self.ports
                .programs
                .run_check(entry, &manifest.check.args, folder, CHECK_TIME)?;
        let wanted = manifest.check_line();
        if answer.code != 0 || answer.first_line.trim() != wanted {
            return Err(texts::check_failed(
                answer.code,
                &answer.first_line,
                &wanted,
            ));
        }
        Ok(())
    }

    fn program_in(&self, folder: &Path, relative: &str) -> Result<PathBuf, String> {
        let parts =
            names::program_path(relative).ok_or_else(|| texts::bad_field("path", relative))?;
        let path = parts
            .iter()
            .fold(folder.to_path_buf(), |p, part| p.join(part));
        if !self.ports.files.exists(&path) {
            return Err(texts::missing_in_zip(relative));
        }
        Ok(path)
    }

    fn discard_file(&self, path: &Path) {
        for path in [path.to_path_buf(), part_of(path)] {
            if let Err(error) = self.ports.files.remove(&path) {
                self.warn(&error);
            }
        }
    }

    /// Removes a staging folder and, if nothing else is there, the folder of the app.
    pub fn discard_staging(&self, id: &str, staging: &Path) {
        if let Err(error) = self.ports.files.remove(staging) {
            self.warn(&error);
        }
        self.remove_if_empty(&self.layout.app_dir(id));
    }
}

/// The name of a download while it arrives.
fn part_of(zip: &Path) -> PathBuf {
    let mut name = zip.as_os_str().to_owned();
    if !name.to_string_lossy().ends_with(".part") {
        name.push(".part");
    }
    PathBuf::from(name)
}
