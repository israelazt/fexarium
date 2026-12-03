//! The log of fexarium on disk, with warnings and errors also on the standard error
//! stream. It never creates its folder: after `self uninstall` nothing comes back.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use fexarium_domain::log::{set_sink, Level, LogSink};

/// At this size the log is set aside as `.1`, replacing the one before.
const LARGEST: u64 = 1024 * 1024;

struct FileLog(PathBuf);

impl FileLog {
    /// A log that cannot be written must not stop an order.
    fn append(&self, level: Level, message: &str) -> std::io::Result<()> {
        if fs::metadata(&self.0).is_ok_and(|m| m.len() >= LARGEST) {
            let mut old = self.0.clone().into_os_string();
            old.push(".1");
            fs::rename(&self.0, old)?;
        }
        let mut file = OpenOptions::new().create(true).append(true).open(&self.0)?;
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let seconds = since.map_or(0, |d| d.as_secs());
        writeln!(file, "{seconds} {:<5} {message}", level.label())
    }
}

impl LogSink for FileLog {
    fn write(&self, level: Level, message: &str) {
        let _ = self.append(level, message);
        if level >= Level::Warn {
            let _ = writeln!(std::io::stderr(), "{message}");
        }
    }
}

/// Sends the log to `file`.
pub fn install_file_log(file: PathBuf) {
    set_sink(Box::new(FileLog(file)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_turns_over_at_its_size_and_never_creates_its_folder() {
        let folder = std::env::temp_dir().join(format!("fexarium-log-{}", std::process::id()));
        let log = FileLog(folder.join("a.log"));
        let missing = log.append(Level::Info, "lost");
        fs::create_dir_all(&folder).unwrap();
        fs::write(&log.0, vec![b'x'; LARGEST as usize]).unwrap();
        let written = log.append(Level::Info, "new");
        let now = fs::read_to_string(&log.0);
        let old = fs::metadata(folder.join("a.log.1")).map(|m| m.len());
        fs::remove_file(&log.0).unwrap();
        fs::remove_file(folder.join("a.log.1")).unwrap();
        fs::remove_dir(&folder).unwrap();
        assert!(missing.is_err() && written.is_ok());
        assert!(now.unwrap().trim_end().ends_with("INFO  new"));
        assert_eq!(old.unwrap(), LARGEST);
    }
}
