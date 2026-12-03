//! Fexarium: the program. It creates the real adapters, hands them to the
//! application and prints what it returns. The decisions are not here.
//! See `ARCHITECTURE.md`.

#[cfg(windows)]
fn main() {
    use fexarium_app::{Command, StatusService};
    use fexarium_platform::{install_stderr_log, SystemClock};

    install_stderr_log();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match Command::parse(&args) {
        Ok(command) => command,
        Err(error) => {
            fexarium_domain::log_error!("{error}");
            std::process::exit(2);
        }
    };
    let status = StatusService::new(SystemClock::new());
    let output = command.run(&status);
    println!("{}", output.text);
    std::process::exit(if output.ok { 0 } else { 1 });
}

/// Fexarium only has its system adapters for Windows so far.
#[cfg(not(windows))]
fn main() {
    fexarium_platform::install_stderr_log();
    fexarium_domain::log_error!("Fexarium does not have an adapter for this system yet.");
    std::process::exit(1);
}
