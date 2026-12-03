//! A kernel handle, closed once.

use windows::Win32::Foundation::{CloseHandle, HANDLE};

pub struct Owned(pub HANDLE);

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the handle came from the system, is valid and is closed only here.
        let _ = unsafe { CloseHandle(self.0) };
    }
}
