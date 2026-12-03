//! The services of Fexarium. They work only against the ports of
//! `fexarium-domain`, so they are tested with fakes and without touching the
//! system. See `ARCHITECTURE.md`.

#![forbid(unsafe_code)]

pub mod command;
pub mod outcome;
pub mod resolve;
pub mod services;
#[cfg(test)]
mod testing;

pub use command::{version_line, Command, HELP};
pub use outcome::Outcome;
pub use services::{Host, Ports, Services};
