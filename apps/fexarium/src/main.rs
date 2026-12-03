//! Fexarium: the program. It creates the real adapters, hands them to the
//! application and prints what it returns. The decisions are not here.
//! See `ARCHITECTURE.md`.

use fexarium_app::{version_line, Command, HELP};

fn main() {
    fexarium_platform::install_stderr_log();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match Command::parse(&args) {
        Ok(Command::Help) => println!("{HELP}"),
        Ok(Command::Version) => println!("{}", version_line()),
        Ok(_) => {
            fexarium_domain::log_error!("esta orden todavía no está conectada");
            std::process::exit(1);
        }
        Err(error) => {
            fexarium_domain::log_error!("{error}");
            std::process::exit(2);
        }
    }
}
