//! The services of Fexarium. They work only against the ports of
//! `fexarium-domain`, so they are tested with fakes and without touching the
//! system. See `ARCHITECTURE.md`.

#![forbid(unsafe_code)]

pub mod apply;
pub mod command;
pub mod install;
pub mod open_apps;
pub mod outcome;
pub mod resolve;
pub mod services;
pub mod stage;
#[cfg(test)]
mod testing;
pub mod update;

pub use command::{version_line, Command, HELP};
pub use outcome::Outcome;
pub use services::{Host, Ports, Services};
