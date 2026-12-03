//! The programs of the apps: who runs, asking them to close and the install check.

mod check;
mod close;
mod running;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::time::Duration;

use fexarium_domain::ports::{CheckOutput, Programs, Running};

#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsPrograms;

impl Programs for WindowsPrograms {
    fn running_from(&self, folder: &Path) -> Result<Vec<Running>, String> {
        running::from(folder)
    }

    fn close(&self, pids: &[u32], wait: Duration) -> Result<Vec<u32>, String> {
        close::ask(pids, wait)
    }

    fn run_check(
        &self,
        exe: &Path,
        args: &[String],
        workdir: &Path,
        timeout: Duration,
    ) -> Result<CheckOutput, String> {
        check::run(exe, args, workdir, timeout)
    }
}
