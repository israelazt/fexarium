//! The adapters of Fexarium: they implement the ports of `fexarium-domain`.
//! Nothing here knows the application. Calls to the system live in
//! `#[cfg(windows)]` modules; decoding what the system returns is plain code,
//! tested everywhere.

mod clock;
#[cfg(windows)]
mod files;
#[cfg(windows)]
mod handle;
#[cfg(windows)]
mod language;
#[cfg(windows)]
mod links;
mod log_file;
#[cfg(windows)]
mod machine;
mod notices;
#[cfg(windows)]
mod paths;
#[cfg(windows)]
mod places;
#[cfg(windows)]
mod programs;
#[cfg(windows)]
mod registry;
#[cfg(all(windows, test))]
mod scratch;
#[cfg(windows)]
mod sha256;
#[cfg(windows)]
mod shim;
#[cfg(windows)]
mod user_path;
#[cfg(windows)]
mod web;
#[cfg(windows)]
mod wide;

pub use clock::SystemClock;
#[cfg(windows)]
pub use files::LocalFiles;
#[cfg(windows)]
pub use language::choose_language;
#[cfg(windows)]
pub use links::WindowsLinks;
pub use log_file::install_file_log;
#[cfg(windows)]
pub use machine::WindowsMachine;
pub use notices::ConsoleNotices;
#[cfg(windows)]
pub use paths::own_dir;
#[cfg(windows)]
pub use places::{real_places, sandbox_places};
#[cfg(windows)]
pub use programs::WindowsPrograms;
#[cfg(windows)]
pub use shim::{launch, own_command_line, own_shim_file};
#[cfg(windows)]
pub use user_path::RegistryUserPath;
#[cfg(windows)]
pub use web::WinHttpWeb;
