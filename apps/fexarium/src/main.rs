//! Fexarium: the program. It creates the real adapters, hands them to the
//! application and prints what it returns. The decisions are not here.
//! See `ARCHITECTURE.md`.

#[cfg_attr(windows, path = "os/windows.rs")]
#[cfg_attr(not(windows), path = "os/other.rs")]
mod os;

use std::path::{Path, PathBuf};

use fexarium_app::Command;

/// The variable that keeps every order inside a folder of tests (decision D11).
const SANDBOX: &str = "FEXARIUM_SANDBOX";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let sandbox = std::env::var_os(SANDBOX)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from);
    // Before anything is said, wrong arguments included. The version is the same in
    // every language and is answered without looking at the disk.
    if args != ["--version"] {
        os::choose_language(sandbox.as_deref());
    }
    match Command::parse(&args) {
        Ok(command) => std::process::exit(carry_out(&command, sandbox.as_deref())),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}

/// Prints what the order returns; the code to leave with.
fn carry_out(command: &Command, sandbox: Option<&Path>) -> i32 {
    if let Some(answer) = command.fixed_answer() {
        println!("{answer}");
        return 0;
    }
    if let Some(folder) = sandbox {
        eprintln!(
            "{}",
            fexarium_domain::texts::in_sandbox(&folder.display().to_string())
        );
    }
    let services = match os::services(sandbox) {
        Ok(services) => services,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    match services.run(command) {
        Ok(outcome) if command.wants_json() => {
            println!("{}", outcome.to_json());
            outcome.exit_code()
        }
        Ok(outcome) => {
            println!("{}", outcome.to_text());
            outcome.exit_code()
        }
        Err(error) => {
            fexarium_domain::log_error!("{error}");
            1
        }
    }
}
