//! The services of Fexarium. They work only against the ports of
//! `fexarium-domain`, so they are tested with fakes and without touching the
//! system. See `ARCHITECTURE.md`.

#![forbid(unsafe_code)]

pub mod apply;
pub mod command;
pub mod doctor;
#[cfg(test)]
mod identity_tests;
pub mod install;
pub mod language;
pub mod open_apps;
pub mod outcome;
pub mod queries;
pub mod resolve;
mod run;
pub mod self_install;
pub mod services;
pub mod stage;
#[cfg(test)]
mod testing;
pub mod uninstall;
pub mod update;

pub use command::{help, version_line, Command};
pub use outcome::Outcome;
pub use services::{Host, Ports, Services};
