//! The adapters of Fexarium: they implement the ports of `fexarium-domain`.
//! Nothing here knows the application. Calls to the system live in
//! `#[cfg(windows)]` modules; decoding what the system returns is plain code,
//! tested everywhere.

mod clock;
mod log_console;
#[cfg(windows)]
mod sha256;
#[cfg(windows)]
mod web;
#[cfg(windows)]
mod wide;

pub use clock::SystemClock;
pub use log_console::install_stderr_log;
#[cfg(windows)]
pub use web::WinHttpWeb;
