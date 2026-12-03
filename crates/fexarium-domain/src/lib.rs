//! The rules and the data of Fexarium. No Windows, no threads, no disk, no
//! network: the system is reached only through the traits in [`ports`].
//! See `ARCHITECTURE.md`.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod description;
pub mod layout;
pub mod log;
pub mod manifest;
pub mod names;
pub mod plan;
pub mod ports;
pub mod release;
pub mod settings;
pub mod shim;
pub mod state;
pub mod target;
pub mod texts;
pub mod user_path;
pub mod version;
