//! The services of Fexarium. They work only against the ports of
//! `fexarium-domain`, so they are tested with fakes and without touching the
//! system. See `ARCHITECTURE.md`.

#![forbid(unsafe_code)]

pub mod command;
pub mod services;
pub mod status;
#[cfg(test)]
mod testing;

pub use command::{Command, Output};
pub use status::StatusService;
