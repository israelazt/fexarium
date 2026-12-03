//! Which processes run a program that lives in a folder.

use std::path::Path;

use windows::core::PWSTR;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

use fexarium_domain::ports::Running;
use fexarium_domain::texts;

use crate::handle::Owned;
use crate::paths::long_form;

/// Characters of the longest path of Windows.
const LONGEST: usize = 32 * 1024;

fn process_ids() -> windows::core::Result<Vec<u32>> {
    // SAFETY: takes a snapshot of the processes; the handle is owned.
    let snapshot = Owned(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }?);
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut ids = Vec::new();
    // SAFETY: the snapshot is open and `entry` says its size.
    let mut more = unsafe { Process32FirstW(snapshot.0, &mut entry) }.is_ok();
    while more {
        ids.push(entry.th32ProcessID);
        // SAFETY: as above.
        more = unsafe { Process32NextW(snapshot.0, &mut entry) }.is_ok();
    }
    Ok(ids)
}

/// The program of a process; `None` for one that does not let itself be asked.
fn image(pid: u32, name: &mut [u16]) -> Option<String> {
    // SAFETY: asks only for limited information; the handle is owned.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
        .ok()
        .map(Owned)?;
    let mut length = u32::try_from(name.len()).ok()?;
    // SAFETY: `length` is the size of `name` in characters.
    unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(name.as_mut_ptr()),
            &mut length,
        )
    }
    .ok()?;
    Some(String::from_utf16_lossy(name.get(..length as usize)?))
}

fn below(image: &str, folder: &Path) -> bool {
    let prefix = format!(r"{}\", folder.to_string_lossy().trim_end_matches('\\')).to_lowercase();
    image.to_lowercase().starts_with(&prefix)
}

pub fn from(folder: &Path) -> Result<Vec<Running>, String> {
    // Windows names a program by its real folder, without the links on the way.
    let real = long_form(folder);
    let ids = process_ids()
        .map_err(|e| texts::system_failed("ver los programas en marcha", &e.to_string()))?;
    let mut name = vec![0u16; LONGEST];
    Ok(ids
        .into_iter()
        .filter_map(|pid| image(pid, &mut name).map(|image| Running { pid, image }))
        .filter(|r| below(&r.image, folder) || below(&r.image, &real))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_with_a_longer_name_is_not_inside() {
        let folder = Path::new(r"C:\a\app");
        assert!(below(r"c:\A\APP\1.0.0\x.exe", folder));
        assert!(!below(r"C:\a\apple\x.exe", folder));
    }
}
