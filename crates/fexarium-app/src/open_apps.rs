//! Which installed app a name means, and not changing one that is open (decision D12).

use std::time::Duration;

use fexarium_domain::ports::Running;
use fexarium_domain::texts;

use crate::services::Services;

/// How long an app has to close after being asked.
const CLOSE_TIME: Duration = Duration::from_secs(10);

impl Services {
    /// The id of an installed app, named by its id or its repository.
    pub fn installed_id(&self, name: &str) -> Result<String, String> {
        let state = self.state()?;
        state
            .apps
            .iter()
            .find(|a| a.id == name || a.repository.eq_ignore_ascii_case(name))
            .map(|a| a.id.clone())
            .ok_or_else(|| texts::not_installed(name))
    }

    /// Refuses while a program of the app runs; with `close`, asks its windows first.
    pub fn ensure_closed(&self, id: &str, close: bool) -> Result<(), String> {
        let mut running = self.ports.programs.running_from(&self.layout.app_dir(id))?;
        running.retain(|r| r.pid != self.host.pid);
        if running.is_empty() {
            return Ok(());
        }
        if !close {
            return Err(texts::app_is_open(id, &named(&running)));
        }
        let pids: Vec<u32> = running.iter().map(|r| r.pid).collect();
        let left = self.ports.programs.close(&pids, CLOSE_TIME)?;
        if left.is_empty() {
            return Ok(());
        }
        running.retain(|r| left.contains(&r.pid));
        Err(texts::did_not_close(id, &named(&running)))
    }
}

fn named(running: &[Running]) -> String {
    running
        .iter()
        .map(|r| {
            let program = r.image.rsplit(['\\', '/']).next().unwrap_or(&r.image);
            format!("{program}, pid {}", r.pid)
        })
        .collect::<Vec<_>>()
        .join("; ")
}
