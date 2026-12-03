//! What the user sees while an order works: warnings and the progress of a download, on
//! the standard error stream.

use std::cell::Cell;
use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

use fexarium_domain::ports::Notices;
use fexarium_domain::texts;

/// The least time between two lines of progress.
const EVERY: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct ConsoleNotices {
    last: Cell<Option<Instant>>,
    /// Whether a line of progress is waiting for its end.
    open: Cell<bool>,
}

/// Whether to say how a download goes: at the start, once a second and at the end.
fn due(since_last: Option<Duration>, done: u64, total: Option<u64>) -> bool {
    Some(done) == total || since_last.is_none_or(|since| since >= EVERY)
}

impl ConsoleNotices {
    fn end_line(&self) {
        if self.open.replace(false) {
            let _ = writeln!(io::stderr());
        }
    }
}

impl Notices for ConsoleNotices {
    fn warn(&self, text: &str) {
        self.end_line();
        fexarium_domain::log_warn!("{text}");
    }

    fn progress(&self, what: &str, done: u64, total: Option<u64>) {
        if !due(self.last.get().map(|at| at.elapsed()), done, total) {
            return;
        }
        let line = texts::progress(what, done, total);
        let finished = Some(done) == total;
        let mut out = io::stderr();
        // A terminal rewrites the line; a file keeps one line for each.
        let _ = if out.is_terminal() {
            self.open.set(true);
            write!(out, "\r{line}")
        } else {
            writeln!(out, "{line}")
        };
        if finished {
            self.end_line();
        }
        self.last.set((!finished).then(Instant::now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_is_said_at_the_start_once_a_second_and_at_the_end() {
        let soon = Some(Duration::from_millis(100));
        assert!(due(None, 1, Some(9)));
        assert!(!due(soon, 5, Some(9)) && !due(soon, 5, None));
        assert!(due(Some(EVERY), 5, Some(9)) && due(soon, 9, Some(9)));
    }
}
