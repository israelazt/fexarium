//! Asking programs to close, the way the close button does. Nothing is ever killed.

use std::time::{Duration, Instant};

use windows::core::BOOL;
use windows::Win32::Foundation::{ERROR_INVALID_PARAMETER, HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindow, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, GW_OWNER,
    WM_CLOSE,
};

use fexarium_domain::texts;

use crate::handle::Owned;

struct Search<'a> {
    pids: &'a [u32],
    windows: Vec<HWND>,
}

/// Collects the visible windows without an owner of the processes searched for.
unsafe extern "system" fn collect(window: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `search` is the pointer to the `Search` that `main_windows` passes and keeps
    // alive and unshared while the enumeration runs.
    let search = unsafe { &mut *(search.0 as *mut Search) };
    let mut pid = 0u32;
    // SAFETY: the window comes from the enumeration; `pid` receives its process.
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    // SAFETY: only reads of a window that comes from the enumeration.
    let shown = unsafe { IsWindowVisible(window) }.as_bool();
    // SAFETY: as above; no owner is an error or a null window.
    let owned = unsafe { GetWindow(window, GW_OWNER) }.is_ok_and(|o| !o.is_invalid());
    if search.pids.contains(&pid) && shown && !owned {
        search.windows.push(window);
    }
    true.into()
}

fn main_windows(pids: &[u32]) -> Result<Vec<HWND>, String> {
    let mut search = Search {
        pids,
        windows: Vec::new(),
    };
    let pointer = LPARAM(std::ptr::from_mut(&mut search) as isize);
    // SAFETY: `collect` matches the signature and `search` outlives the call.
    unsafe { EnumWindows(Some(collect), pointer) }
        .map_err(|e| texts::system_failed(texts::verb::find_windows(), &e.to_string()))?;
    Ok(search.windows)
}

/// Whether the process is gone, waiting for it until `deadline`.
fn ends_by(pid: u32, deadline: Instant) -> bool {
    // SAFETY: asks only to wait for the process; the handle is owned.
    match unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        Ok(process) => {
            let process = Owned(process);
            let left = deadline.saturating_duration_since(Instant::now());
            let wait = u32::try_from(left.as_millis()).unwrap_or(u32::MAX - 1);
            // SAFETY: the handle is open and allows waiting.
            unsafe { WaitForSingleObject(process.0, wait) == WAIT_OBJECT_0 }
        }
        // There is no such process any more; any other refusal means it is there.
        Err(error) => error.code() == ERROR_INVALID_PARAMETER.to_hresult(),
    }
}

/// The processes still there after `wait`.
pub fn ask(pids: &[u32], wait: Duration) -> Result<Vec<u32>, String> {
    for window in main_windows(pids)? {
        // SAFETY: posting to a window that may be gone is only an error.
        if let Err(error) = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) } {
            fexarium_domain::log_warn!("a window could not be asked to close: {error}");
        }
    }
    let deadline = Instant::now() + wait;
    Ok(pids
        .iter()
        .copied()
        .filter(|&pid| !ends_by(pid, deadline))
        .collect())
}
