//! Running a program to see that it answers: no window, a first line and a time limit.

use std::io::{self, Read};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{WaitForSingleObject, CREATE_NO_WINDOW};

use fexarium_domain::ports::CheckOutput;
use fexarium_domain::texts;

/// The most of the first line that is kept.
const LINE: usize = 4096;
/// How long the output of a program that already ended may take to arrive.
const DRAIN: Duration = Duration::from_secs(1);

/// Reads on its own thread, so a program that writes much never blocks. Sends the first
/// line as soon as it is whole.
fn first_line(mut pipe: impl Read + Send + 'static) -> Receiver<String> {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let mut head = Vec::new();
        let mut block = [0u8; 512];
        while head.len() < LINE && !head.contains(&b'\n') {
            match pipe.read(&mut block) {
                Ok(0) | Err(_) => break,
                Ok(read) => head.extend_from_slice(&block[..read]),
            }
        }
        head.truncate(LINE);
        let line = String::from_utf8_lossy(&head);
        let line = line.lines().next().unwrap_or_default().to_string();
        // Nobody waits for it any more when the check already failed.
        let _ = send.send(line);
        let _ = io::copy(&mut pipe, &mut io::sink());
    });
    receive
}

fn ended_within(child: &Child, time: Duration) -> bool {
    let handle = HANDLE(child.as_raw_handle());
    let millis = u32::try_from(time.as_millis()).unwrap_or(u32::MAX - 1);
    // SAFETY: the handle of a child we own stays open while `child` lives.
    unsafe { WaitForSingleObject(handle, millis) == WAIT_OBJECT_0 }
}

pub fn run(
    exe: &Path,
    args: &[String],
    workdir: &Path,
    timeout: Duration,
) -> Result<CheckOutput, String> {
    let shown = exe.to_string_lossy();
    let failed = |e: io::Error| texts::io_failed(texts::verb::run(), &shown, &e.to_string());
    let mut child = Command::new(exe)
        .args(args)
        .current_dir(workdir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .map_err(failed)?;
    let line = child.stdout.take().map(first_line);
    if let Some(pipe) = child.stderr.take() {
        drop(first_line(pipe));
    }
    if !ended_within(&child, timeout) {
        // Only this process, which the check itself launched.
        child.kill().map_err(failed)?;
        child.wait().map_err(failed)?;
        return Err(texts::check_too_long(timeout.as_secs()));
    }
    let status = child.wait().map_err(failed)?;
    Ok(CheckOutput {
        code: status.code().unwrap_or(-1),
        first_line: line
            .and_then(|l| l.recv_timeout(DRAIN).ok())
            .unwrap_or_default(),
    })
}
