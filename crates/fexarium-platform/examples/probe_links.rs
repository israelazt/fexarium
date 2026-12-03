//! Probe: junctions, shortcuts, the image path of a program started through a
//! junction and the subsystem of a PE, before any adapter is written. It writes
//! only in a folder of its own inside the temporary one, which it removes.
//!
//! `cargo run -p fexarium-platform --example probe_links`

#[cfg(windows)]
fn main() {
    if let Err(error) = probe::run() {
        eprintln!("probe failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("this probe only runs on Windows");
}

#[cfg(windows)]
mod probe {
    use std::ffi::c_void;
    use std::fs;
    use std::io::Read;
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::time::Instant;

    use windows::core::{Interface, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, GENERIC_WRITE, HANDLE};
    use windows::Win32::Storage::FileSystem::*;
    use windows::Win32::System::Com::*;
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    use windows::Win32::System::Ioctl::{FSCTL_GET_REPARSE_POINT, FSCTL_SET_REPARSE_POINT};
    use windows::Win32::System::SystemServices::IO_REPARSE_TAG_MOUNT_POINT;
    use windows::Win32::System::Threading::*;
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink, SLGP_RAWPATH};

    /// The largest reparse data the system hands back.
    const REPARSE_MAX: usize = 16 * 1024;

    /// A kernel handle, closed once.
    struct Owned(HANDLE);

    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: the handle came from the system and is closed only here.
            let _ = unsafe { CloseHandle(self.0) };
        }
    }

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain([0]).collect()
    }

    fn open_reparse(path: &Path, access: u32) -> Result<Owned, String> {
        let name = wide(path);
        // SAFETY: `name` is terminated and lives through the call.
        let handle = unsafe {
            CreateFileW(
                PCWSTR(name.as_ptr()),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
                None,
            )
        };
        handle.map(Owned).map_err(|e| format!("CreateFileW: {e}"))
    }

    /// The `REPARSE_DATA_BUFFER` of a mount point that leads to `target`.
    fn mount_point(target: &Path) -> Result<Vec<u8>, String> {
        let print: Vec<u16> = target.as_os_str().encode_wide().collect();
        let substitute: Vec<u16> = r"\??\".encode_utf16().chain(print.clone()).collect();
        let (sub, shown) = (substitute.len() * 2, print.len() * 2);
        let path: Vec<u8> = substitute
            .iter()
            .chain(&[0])
            .chain(&print)
            .chain(&[0])
            .flat_map(|unit| unit.to_le_bytes())
            .collect();
        let mut buffer = IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes().to_vec();
        for field in [8 + path.len(), 0, 0, sub, sub + 2, shown] {
            let field = u16::try_from(field).map_err(|_| "the target is too long")?;
            buffer.extend_from_slice(&field.to_le_bytes());
        }
        buffer.extend(path);
        Ok(buffer)
    }

    fn create_junction(link: &Path, target: &Path) -> Result<(), String> {
        let data = mount_point(target)?;
        fs::create_dir(link).map_err(|e| format!("create_dir: {e}"))?;
        let handle = open_reparse(link, GENERIC_WRITE.0)?;
        let size = u32::try_from(data.len()).map_err(|_| "too long")?;
        let mut returned = 0u32;
        // SAFETY: the input is `data`, as long as `size`; there is no output.
        unsafe {
            DeviceIoControl(
                handle.0,
                FSCTL_SET_REPARSE_POINT,
                Some(data.as_ptr().cast::<c_void>()),
                size,
                None,
                0,
                Some(&mut returned),
                None,
            )
        }
        .map_err(|e| format!("FSCTL_SET_REPARSE_POINT: {e}"))
    }

    /// The substitute name stored in the junction.
    fn read_junction(link: &Path) -> Result<String, String> {
        let handle = open_reparse(link, 0)?;
        let mut data = vec![0u8; REPARSE_MAX];
        let mut returned = 0u32;
        // SAFETY: the output is `data`, as long as the size passed.
        unsafe {
            DeviceIoControl(
                handle.0,
                FSCTL_GET_REPARSE_POINT,
                None,
                0,
                Some(data.as_mut_ptr().cast::<c_void>()),
                REPARSE_MAX as u32,
                Some(&mut returned),
                None,
            )
        }
        .map_err(|e| format!("FSCTL_GET_REPARSE_POINT: {e}"))?;
        substitute_name(data.get(..returned as usize).ok_or("short answer")?)
    }

    fn substitute_name(data: &[u8]) -> Result<String, String> {
        let u16_at = |at: usize| -> Result<usize, String> {
            let bytes = data.get(at..at + 2).ok_or("short reparse data")?;
            Ok(usize::from(u16::from_le_bytes([bytes[0], bytes[1]])))
        };
        let (offset, length) = (u16_at(8)?, u16_at(10)?);
        let name = data
            .get(16 + offset..16 + offset + length)
            .ok_or("the name leaves the buffer")?;
        let units: Vec<u16> = name
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        Ok(String::from_utf16_lossy(&units))
    }

    fn is_reparse(path: &Path) -> bool {
        let name = wide(path);
        // SAFETY: `name` is terminated and lives through the call.
        let attributes = unsafe { GetFileAttributesW(PCWSTR(name.as_ptr())) };
        attributes != INVALID_FILE_ATTRIBUTES && attributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0
    }

    /// Removes the junction itself, never what it leads to.
    fn remove_junction(link: &Path) -> Result<(), String> {
        if !is_reparse(link) {
            return Err(format!(
                "{} is not a junction: not touching it",
                link.display()
            ));
        }
        let name = wide(link);
        // SAFETY: `name` is terminated and lives through the call.
        unsafe { RemoveDirectoryW(PCWSTR(name.as_ptr())) }
            .map_err(|e| format!("RemoveDirectoryW: {e}"))
    }

    /// Copies a program of Windows into `folder`.
    fn borrow(program: &str, folder: &Path) -> Result<(), String> {
        let from = system_root()?.join("System32").join(program);
        fs::copy(from, folder.join(program))
            .map(|_| ())
            .map_err(|e| format!("copy {program}: {e}"))
    }

    fn system_root() -> Result<PathBuf, String> {
        std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .ok_or_else(|| "no SystemRoot".into())
    }

    fn junctions(base: &Path) -> Result<(), String> {
        let (v1, v2) = (base.join("v1"), base.join("v2"));
        for folder in [&v1, &v2] {
            fs::create_dir(folder).map_err(|e| e.to_string())?;
            borrow("where.exe", folder)?;
        }
        let current = base.join("current");
        create_junction(&current, &v1)?;
        show(base, "created, FSCTL_GET", &read_junction(&current)?);
        let read = fs::read_link(&current).map_err(|e| format!("read_link: {e}"))?;
        show(base, "created, read_link", &read.to_string_lossy());

        let next = base.join("current.new");
        create_junction(&next, &v2)?;
        remove_junction(&current)?;
        fs::rename(&next, &current).map_err(|e| format!("rename: {e}"))?;
        show(base, "moved, FSCTL_GET", &read_junction(&current)?);
        let intact = v1.join("where.exe").is_file();
        println!("v1 intact after moving: {intact}");
        if intact {
            Ok(())
        } else {
            Err("v1 was damaged".into())
        }
    }

    /// The process ids of the snapshot, looking for `pid`.
    fn in_snapshot(pid: u32) -> Result<bool, String> {
        // SAFETY: takes a snapshot of the processes; the handle is owned below.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
            .map(Owned)
            .map_err(|e| format!("CreateToolhelp32Snapshot: {e}"))?;
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        // SAFETY: the snapshot is open and `entry` says its size.
        let mut more = unsafe { Process32FirstW(snapshot.0, &mut entry) }.is_ok();
        while more {
            if entry.th32ProcessID == pid {
                return Ok(true);
            }
            // SAFETY: as above.
            more = unsafe { Process32NextW(snapshot.0, &mut entry) }.is_ok();
        }
        Ok(false)
    }

    fn image_of(pid: u32) -> Result<String, String> {
        // SAFETY: asks only for limited information; the handle is owned below.
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
            .map(Owned)
            .map_err(|e| format!("OpenProcess: {e}"))?;
        let mut name = vec![0u16; 32 * 1024];
        let mut length = name.len() as u32;
        // SAFETY: `length` is the size of `name` in characters.
        unsafe {
            QueryFullProcessImageNameW(
                process.0,
                PROCESS_NAME_WIN32,
                PWSTR(name.as_mut_ptr()),
                &mut length,
            )
        }
        .map_err(|e| format!("QueryFullProcessImageNameW: {e}"))?;
        Ok(String::from_utf16_lossy(
            name.get(..length as usize).ok_or("long name")?,
        ))
    }

    fn running_image(base: &Path) -> Result<(), String> {
        borrow("PING.EXE", &base.join("v2"))?;
        let started = Instant::now();
        let mut child = Command::new(base.join("current").join("PING.EXE"))
            .args(["-n", "6", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .map_err(|e| format!("spawn: {e}"))?;
        let seen = in_snapshot(child.id());
        let image = image_of(child.id());
        let status = child.wait().map_err(|e| e.to_string())?;
        println!(
            "PING through current: in snapshot {}, lived {} ms, {status}",
            seen?,
            started.elapsed().as_millis()
        );
        show(base, "its image", &image?);
        Ok(())
    }

    /// COM for this thread, released once.
    struct Com;

    impl Com {
        fn start() -> Result<Self, String> {
            // SAFETY: first use of COM on this thread, matched by the `Drop`.
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
                .ok()
                .map_err(|e| format!("CoInitializeEx: {e}"))?;
            Ok(Self)
        }
    }

    impl Drop for Com {
        fn drop(&mut self) {
            // SAFETY: pairs the successful `CoInitializeEx` of `start`.
            unsafe { CoUninitialize() }
        }
    }

    fn shell_link() -> Result<IShellLinkW, String> {
        // SAFETY: COM is started on this thread by the caller.
        unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| format!("CoCreateInstance: {e}"))
    }

    fn save_shortcut(file: &Path, target: &Path) -> Result<(), String> {
        let (file, target) = (wide(file), wide(target));
        let link = shell_link()?;
        // SAFETY: `target` is terminated and lives through the call.
        unsafe { link.SetPath(PCWSTR(target.as_ptr())) }.map_err(|e| format!("SetPath: {e}"))?;
        let persist: IPersistFile = link.cast().map_err(|e| e.to_string())?;
        // SAFETY: `file` is terminated and lives through the call.
        unsafe { persist.Save(PCWSTR(file.as_ptr()), true) }.map_err(|e| format!("Save: {e}"))
    }

    fn load_target(file: &Path) -> Result<String, String> {
        let file = wide(file);
        let link = shell_link()?;
        let persist: IPersistFile = link.cast().map_err(|e| e.to_string())?;
        // SAFETY: `file` is terminated and lives through the call.
        unsafe { persist.Load(PCWSTR(file.as_ptr()), STGM_READ) }
            .map_err(|e| format!("Load: {e}"))?;
        let mut path = vec![0u16; 1024];
        // SAFETY: the buffer carries its length; no find data is asked for.
        unsafe { link.GetPath(&mut path, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32) }
            .map_err(|e| format!("GetPath: {e}"))?;
        let end = path.iter().position(|&c| c == 0).unwrap_or(path.len());
        Ok(String::from_utf16_lossy(&path[..end]))
    }

    fn shortcut(base: &Path) -> Result<(), String> {
        let _com = Com::start()?;
        let file = base.join("Prueba.lnk");
        let target = base.join("current").join("where.exe");
        save_shortcut(&file, &target)?;
        let read = load_target(&file)?;
        show(base, "shortcut reads back", &read);
        if Path::new(&read) == target {
            Ok(())
        } else {
            Err("the shortcut does not lead where it was told".into())
        }
    }

    /// The `Subsystem` field of the PE header (2 window, 3 console).
    fn subsystem(program: &Path) -> Result<u16, String> {
        let mut head = vec![0u8; 4096];
        let mut file = fs::File::open(program).map_err(|e| e.to_string())?;
        file.read_exact(&mut head).map_err(|e| e.to_string())?;
        let start = head.get(0x3C..0x40).ok_or("no e_lfanew")?;
        let pe = u32::from_le_bytes([start[0], start[1], start[2], start[3]]) as usize;
        if head.get(pe..pe + 4) != Some(b"PE\0\0") {
            return Err("no PE signature".into());
        }
        let at = pe + 24 + 68;
        let field = head.get(at..at + 2).ok_or("header past the first 4 KiB")?;
        Ok(u16::from_le_bytes([field[0], field[1]]))
    }

    fn subsystems() -> Result<(), String> {
        let root = system_root()?;
        let console = subsystem(&root.join("System32").join("where.exe"))?;
        let window = subsystem(&root.join("notepad.exe"))?;
        println!("subsystem: where.exe {console}, notepad.exe {window}");
        Ok(())
    }

    /// Prints a path with the probe's folder shortened.
    fn show(base: &Path, what: &str, path: &str) {
        println!(
            "{what}: {}",
            path.replace(&*base.to_string_lossy(), "<probe>")
        );
    }

    fn all(base: &Path) -> Result<(), String> {
        junctions(base)?;
        running_image(base)?;
        shortcut(base)?;
        subsystems()
    }

    /// Takes away the junctions first, so removing the folder cannot go through one.
    fn clean(root: &Path, base: &Path) -> Result<(), String> {
        for name in ["current", "current.new"] {
            let link = base.join(name);
            if is_reparse(&link) {
                remove_junction(&link)?;
            }
        }
        fs::remove_dir_all(root).map_err(|e| format!("cleaning: {e}"))
    }

    pub fn run() -> Result<(), String> {
        let root =
            std::env::temp_dir().join(format!("fexarium-probe-links-{}", std::process::id()));
        fs::create_dir(&root).map_err(|e| e.to_string())?;
        let base = root.join("Prueba enlaces ñ");
        let result = fs::create_dir(&base)
            .map_err(|e| e.to_string())
            .and_then(|()| all(&base));
        clean(&root, &base)?;
        result
    }
}
