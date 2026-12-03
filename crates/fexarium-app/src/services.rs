//! What the services work with: the ports, the places and the facts of this run. Also
//! the few things every order needs from them (the state, the files already there).

use std::path::PathBuf;

use fexarium_domain::layout::Layout;
use fexarium_domain::plan::Existing;
use fexarium_domain::ports::{Clock, Files, Links, Machine, Notices, Programs, UserPath, Web};
use fexarium_domain::state::State;
use fexarium_domain::user_path::PathEntry;

/// One adapter for each port.
pub struct Ports {
    pub web: Box<dyn Web>,
    pub files: Box<dyn Files>,
    pub links: Box<dyn Links>,
    pub user_path: Box<dyn UserPath>,
    pub programs: Box<dyn Programs>,
    pub machine: Box<dyn Machine>,
    pub clock: Box<dyn Clock>,
    pub notices: Box<dyn Notices>,
}

/// Facts of the process that runs the order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    /// The folder of the program that runs, with the shim next to it.
    pub exe_dir: PathBuf,
    pub pid: u32,
}

pub struct Services {
    pub ports: Ports,
    pub layout: Layout,
    pub host: Host,
}

impl Services {
    pub fn state(&self) -> Result<State, String> {
        let text = self.ports.files.read_text(&self.layout.state_file())?;
        State::parse(text.as_deref())
    }

    pub fn save_state(&self, state: &State) -> Result<(), String> {
        self.ports
            .files
            .write_atomic(&self.layout.state_file(), &state.to_json())
    }

    /// The names in `bin` and in the folder of the shortcuts.
    pub fn existing(&self) -> Result<Existing, String> {
        Ok(Existing {
            bin: self.ports.files.list(&self.layout.bin())?,
            shortcuts: self.ports.files.list(&self.layout.shortcuts_dir())?,
        })
    }

    /// The entry of the `PATH` written `text`, in both its forms.
    pub fn path_entry_of(&self, text: &str) -> PathEntry {
        PathEntry {
            text: text.to_string(),
            expanded: self.layout.bin().to_string_lossy().into_owned(),
        }
    }

    pub fn path_entry(&self) -> PathEntry {
        self.path_entry_of(&self.layout.path_entry_text())
    }

    pub fn warn(&self, text: &str) {
        self.ports.notices.warn(text);
    }
}
