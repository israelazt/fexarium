//! The shim: a copy of this program stands for each command of an installed app
//! and starts the real one. It does not start anything yet, so it always fails.

fn main() {
    std::process::exit(1);
}
