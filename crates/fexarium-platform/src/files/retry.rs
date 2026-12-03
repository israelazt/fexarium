//! A bounded retry. It is the one exception to "no waiting in loops": an antivirus holds a
//! file that was just written for a moment, and the order would fail for nothing.

use std::io::{Error, ErrorKind};
use std::thread;
use std::time::Duration;

const AGAIN: u32 = 3;
const PAUSE: Duration = Duration::from_millis(200);
const ERROR_ACCESS_DENIED: i32 = 5;
const ERROR_SHARING_VIOLATION: i32 = 32;

fn passes(error: &Error) -> bool {
    error.kind() == ErrorKind::PermissionDenied
        || matches!(
            error.raw_os_error(),
            Some(ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION)
        )
}

pub fn retrying<T>(mut work: impl FnMut() -> Result<T, Error>) -> Result<T, Error> {
    for _ in 0..AGAIN {
        match work() {
            Err(error) if passes(&error) => thread::sleep(PAUSE),
            other => return other,
        }
    }
    work()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_held_file_is_tried_again() {
        let mut calls = 0;
        let held = retrying(|| -> Result<(), Error> {
            calls += 1;
            Err(Error::from_raw_os_error(ERROR_SHARING_VIOLATION))
        });
        assert!(held.is_err() && calls == AGAIN + 1);
        let mut calls = 0;
        let missing = retrying(|| -> Result<(), Error> {
            calls += 1;
            Err(Error::from(ErrorKind::NotFound))
        });
        assert!(missing.is_err() && calls == 1);
    }
}
