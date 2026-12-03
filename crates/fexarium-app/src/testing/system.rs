//! The fakes of the `PATH`, the processes, the machine, the clock and the notices.

use std::cell::Cell;
use std::path::Path;
use std::time::Duration;

use fexarium_domain::manifest::Manifest;
use fexarium_domain::ports::{CheckOutput, Clock, Machine, Notices, Programs, Running, UserPath};
use fexarium_domain::user_path::PathValue;

use super::world::Shared;

pub struct FakeUserPath(pub Shared);

impl UserPath for FakeUserPath {
    fn read(&self) -> Result<Option<PathValue>, String> {
        Ok(self.0.borrow().path.clone())
    }

    fn write(&self, value: &PathValue) -> Result<(), String> {
        let mut world = self.0.borrow_mut();
        world.change("write_path", Path::new("PATH"))?;
        world.path = Some(value.clone());
        Ok(())
    }

    fn announce(&self) -> Result<(), String> {
        self.0.borrow_mut().announced += 1;
        Ok(())
    }
}

pub struct FakePrograms(pub Shared);

impl Programs for FakePrograms {
    fn running_from(&self, folder: &Path) -> Result<Vec<Running>, String> {
        let world = self.0.borrow();
        Ok(world
            .running
            .iter()
            .filter(|r| Path::new(&r.image).starts_with(folder))
            .cloned()
            .collect())
    }

    fn close(&self, pids: &[u32], _wait: Duration) -> Result<Vec<u32>, String> {
        let mut world = self.0.borrow_mut();
        world.closed.extend_from_slice(pids);
        let stubborn = world.stubborn.clone();
        world
            .running
            .retain(|r| !pids.contains(&r.pid) || stubborn.contains(&r.pid));
        Ok(pids
            .iter()
            .copied()
            .filter(|p| stubborn.contains(p))
            .collect())
    }

    fn run_check(
        &self,
        exe: &Path,
        _args: &[String],
        workdir: &Path,
        _timeout: Duration,
    ) -> Result<CheckOutput, String> {
        let mut world = self.0.borrow_mut();
        world.change("run_check", exe)?;
        world.checked.push(exe.to_path_buf());
        if let Some(answer) = &world.check_answer {
            return Ok(answer.clone());
        }
        let manifest = world
            .file(&workdir.join("fexarium.json"))
            .and_then(|b| Manifest::parse(&String::from_utf8_lossy(b)).ok())
            .ok_or("el programa no arranca")?;
        Ok(CheckOutput {
            code: 0,
            first_line: manifest.check_line(),
        })
    }
}

pub struct FakeMachine(pub Shared);

impl Machine for FakeMachine {
    fn os_build(&self) -> Result<u32, String> {
        Ok(self.0.borrow().os_build)
    }

    fn is_elevated(&self) -> Result<bool, String> {
        Ok(self.0.borrow().elevated)
    }

    fn locale(&self) -> Result<String, String> {
        Ok(self.0.borrow().locale.clone())
    }
}

/// A clock that moves `step_ms` every time it is read, and jumps when waited on.
pub struct FakeClock {
    step_ms: u64,
    now_ms: Cell<u64>,
    world: Shared,
}

impl FakeClock {
    pub fn ticking(step_ms: u64, world: Shared) -> Self {
        Self {
            step_ms,
            now_ms: Cell::new(0),
            world,
        }
    }
}

impl Clock for FakeClock {
    fn monotonic(&self) -> Duration {
        let now = self.now_ms.get();
        self.now_ms.set(now + self.step_ms);
        Duration::from_millis(now)
    }

    fn sleep(&self, time: Duration) {
        let waited = u64::try_from(time.as_millis()).unwrap_or(u64::MAX);
        self.now_ms.set(self.now_ms.get().saturating_add(waited));
    }

    fn unix_now(&self) -> u64 {
        self.world.borrow().now_unix
    }
}

pub struct FakeNotices(pub Shared);

impl Notices for FakeNotices {
    fn warn(&self, text: &str) {
        self.0.borrow_mut().warnings.push(text.to_string());
    }

    fn progress(&self, _what: &str, _done: u64, _total: Option<u64>) {}
}
