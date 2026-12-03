//! What the shim needs from Windows: where it is, its command line and starting the
//! program it stands for.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use windows::Win32::System::Console::SetConsoleCtrlHandler;
use windows::Win32::System::Environment::GetCommandLineW;

use fexarium_domain::shim::Subsystem;
use fexarium_domain::texts;

/// The `.shim` file next to the running program.
pub fn own_shim_file() -> Result<PathBuf, String> {
    std::env::current_exe()
        .map(|exe| exe.with_extension("shim"))
        .map_err(|e| texts::system_failed(texts::verb::ask_own_program(), &e.to_string()))
}

/// The command line exactly as it was given to this process.
pub fn own_command_line() -> String {
    // SAFETY: the command line of the process is a terminated string that lives as long
    // as the process.
    let line = unsafe { GetCommandLineW() };
    // SAFETY: as above.
    let units = unsafe { line.as_wide() };
    OsString::from_wide(units).to_string_lossy().into_owned()
}

/// Starts `target` with `tail` as its arguments, untouched, and this process's streams
/// and folder. For a console program, waits and returns its code; this process ignores
/// `Ctrl+C` so that the program decides what it means. A window program is left running.
pub fn launch(target: &str, tail: &str, kind: Subsystem) -> Result<i32, String> {
    let failed = |e: std::io::Error| texts::io_failed(texts::verb::run(), target, &e.to_string());
    let mut command = Command::new(target);
    if !tail.is_empty() {
        command.raw_arg(tail);
    }
    let mut child = command.spawn().map_err(failed)?;
    if kind == Subsystem::Window {
        return Ok(0);
    }
    // After the start: a program started later would inherit the deafness.
    // SAFETY: no handler is passed; it only sets this process to ignore Ctrl+C.
    if let Err(error) = unsafe { SetConsoleCtrlHandler(None, true) } {
        fexarium_domain::log_warn!("Ctrl+C is not ignored: {error}");
    }
    Ok(child.wait().map_err(failed)?.code().unwrap_or(1))
}
