//! From an order to the service that carries it out.

use crate::command::{help, version_line, Command};
use crate::outcome::Outcome;
use crate::services::Services;

impl Command {
    /// What can be answered without looking at the machine: the version and the help.
    pub fn fixed_answer(&self) -> Option<String> {
        match self {
            Self::Version => Some(version_line()),
            Self::Help => Some(help().to_string()),
            _ => None,
        }
    }
}

impl Services {
    pub fn run(&self, command: &Command) -> Result<Outcome, String> {
        match command {
            Command::Install { app, yes, dry_run } => self.install(app, *yes, *dry_run),
            Command::Uninstall {
                app,
                purge,
                close,
                dry_run,
            } => self.uninstall(app, *purge, *close, *dry_run),
            Command::Update {
                app,
                check,
                close,
                dry_run,
            } => self.update(app.as_deref(), *check, *close, *dry_run),
            Command::Rollback { app, close } => self.rollback(app, *close),
            Command::List { .. } => self.list(),
            Command::Search { text, .. } => self.search(text),
            Command::Info { app, .. } => self.info(app),
            Command::Doctor { fix, .. } => self.doctor(*fix),
            Command::Language { choice } => self.language(*choice),
            Command::SelfInstall => self.self_install(),
            Command::SelfUninstall { all, purge, close } => {
                self.self_uninstall(*all, *purge, *close)
            }
            Command::Version => Ok(Outcome::done(version_line())),
            Command::Help => Ok(Outcome::done(help().to_string())),
        }
    }
}
