//! The shim: a copy of this program stands for each command of an installed app and
//! starts the real one, passing the command line as it came (decision D8). It reads the
//! `.shim` file next to it and nothing else.

#[cfg(windows)]
fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(target) => {
            eprintln!("{}", fexarium_domain::texts::shim_failed(&target));
            std::process::exit(1);
        }
    }
}

/// The code to leave with, or what could not be started.
#[cfg(windows)]
fn run() -> Result<i32, String> {
    let file = fexarium_platform::own_shim_file()?;
    let shown = || file.to_string_lossy().into_owned();
    let text = std::fs::read_to_string(&file).map_err(|_| shown())?;
    let shim = fexarium_domain::shim::ShimFile::parse(&text).ok_or_else(shown)?;
    let line = fexarium_platform::own_command_line();
    let tail = fexarium_domain::shim::command_line_tail(&line);
    fexarium_platform::launch(&shim.target, tail, shim.kind).map_err(|_| shim.target)
}

#[cfg(not(windows))]
fn main() {
    eprintln!("{}", fexarium_domain::texts::shim_only_on_windows());
    std::process::exit(1);
}
