//! What the user asks for on the command line. Reading the arguments is a decision, so it
//! is here and tested, not in `main`.

use fexarium_domain::target::{Source, Target};
use fexarium_domain::texts;

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Install {
        app: Target,
        yes: bool,
        dry_run: bool,
    },
    Uninstall {
        app: String,
        purge: bool,
        close: bool,
        dry_run: bool,
    },
    Update {
        app: Option<String>,
        check: bool,
        close: bool,
        dry_run: bool,
    },
    Rollback {
        app: String,
        close: bool,
    },
    List {
        json: bool,
    },
    Search {
        text: String,
        json: bool,
    },
    Info {
        app: Target,
        json: bool,
    },
    Doctor {
        fix: bool,
        json: bool,
    },
    SelfInstall,
    SelfUninstall {
        all: bool,
        purge: bool,
        close: bool,
    },
    Version,
    Help,
}

pub const HELP: &str = "Fexarium: instala y actualiza las apps de la familia Fexarium

Uso:
  fexarium install <app>[@<versión>] [--yes] [--dry-run]   Instala una app
  fexarium uninstall <app> [--purge] [--close] [--dry-run] La quita; --purge manda sus datos a la Papelera
  fexarium update [<app>] [--check] [--close] [--dry-run]  Pone al día una app, o todas
  fexarium rollback <app> [--close]                        Vuelve a la versión anterior
  fexarium list [--json]                                   Lo instalado
  fexarium search [<texto>] [--json]                       Busca en el catálogo
  fexarium info <app> [--json]                             Qué es una app
  fexarium doctor [--fix] [--json]                         Revisa lo instalado
  fexarium self install                                    Instala fexarium (lo hace install.ps1)
  fexarium self uninstall [--all] [--purge] [--close]      Quita fexarium
  fexarium --version                                       Escribe la versión
  fexarium help                                            Esta ayuda

<app> es un nombre del catálogo (spectrifex) u owner/repo.
--close pide cerrar la app si está abierta; --yes acepta un repo que no es de la familia.
";

/// The line the install contract checks (`check` in `fexarium.json`).
pub fn version_line() -> String {
    format!("fexarium {}", env!("CARGO_PKG_VERSION"))
}

/// The words after an order: what is not an option, and the options given.
struct Words<'a> {
    names: Vec<&'a str>,
    options: Vec<&'a str>,
}

impl<'a> Words<'a> {
    /// Refuses an option that is not in `allowed`, and more than `names` names.
    fn read(words: &[&'a str], allowed: &[&str], names: usize) -> Result<Self, String> {
        let mut read = Self {
            names: Vec::new(),
            options: Vec::new(),
        };
        for &word in words {
            if word.starts_with('-') {
                if !allowed.contains(&word) {
                    return Err(texts::unknown_option(word));
                }
                read.options.push(word);
            } else if read.names.len() < names {
                read.names.push(word);
            } else {
                return Err(texts::unexpected_word(word));
            }
        }
        Ok(read)
    }

    fn has(&self, option: &str) -> bool {
        self.options.contains(&option)
    }

    fn target(&self, order: &str) -> Result<Target, String> {
        let name = self
            .names
            .first()
            .ok_or_else(|| texts::needs_an_app(order))?;
        Target::parse(name)
    }

    /// An installed app is named without a version.
    fn installed(name: &str) -> Result<String, String> {
        let target = Target::parse(name)?;
        match (target.version, &target.source) {
            (None, Source::Catalog(_) | Source::Repo { .. }) => Ok(target.source.to_string()),
            (Some(_), _) => Err(texts::no_version_here(name)),
        }
    }

    fn required(&self, order: &str) -> Result<String, String> {
        let name = self
            .names
            .first()
            .ok_or_else(|| texts::needs_an_app(order))?;
        Self::installed(name)
    }
}

impl Command {
    /// Reads the arguments after the program's name. `help` is the default.
    pub fn parse<S: AsRef<str>>(args: &[S]) -> Result<Self, String> {
        let args: Vec<&str> = args.iter().map(AsRef::as_ref).collect();
        let Some((&order, rest)) = args.split_first() else {
            return Ok(Self::Help);
        };
        match order {
            "install" | "uninstall" | "update" | "rollback" => change(order, rest),
            "list" | "search" | "info" | "doctor" => read(order, rest),
            "self" => own(rest),
            "--version" => Words::read(rest, &[], 0).map(|_| Self::Version),
            "help" | "--help" | "-h" => Words::read(rest, &[], 0).map(|_| Self::Help),
            other => Err(texts::unknown_order(other)),
        }
    }

    /// Whether the output goes as JSON.
    pub fn wants_json(&self) -> bool {
        matches!(
            self,
            Self::List { json: true }
                | Self::Search { json: true, .. }
                | Self::Info { json: true, .. }
                | Self::Doctor { json: true, .. }
        )
    }
}

/// The orders that change an app.
fn change(order: &str, rest: &[&str]) -> Result<Command, String> {
    Ok(match order {
        "install" => {
            let words = Words::read(rest, &["--yes", "--dry-run"], 1)?;
            Command::Install {
                app: words.target(order)?,
                yes: words.has("--yes"),
                dry_run: words.has("--dry-run"),
            }
        }
        "uninstall" => {
            let words = Words::read(rest, &["--purge", "--close", "--dry-run"], 1)?;
            Command::Uninstall {
                app: words.required(order)?,
                purge: words.has("--purge"),
                close: words.has("--close"),
                dry_run: words.has("--dry-run"),
            }
        }
        "update" => {
            let words = Words::read(rest, &["--check", "--close", "--dry-run"], 1)?;
            Command::Update {
                app: words
                    .names
                    .first()
                    .map(|n| Words::installed(n))
                    .transpose()?,
                check: words.has("--check"),
                close: words.has("--close"),
                dry_run: words.has("--dry-run"),
            }
        }
        _ => {
            let words = Words::read(rest, &["--close"], 1)?;
            Command::Rollback {
                app: words.required(order)?,
                close: words.has("--close"),
            }
        }
    })
}

/// The orders that look.
fn read(order: &str, rest: &[&str]) -> Result<Command, String> {
    Ok(match order {
        "list" => Command::List {
            json: Words::read(rest, &["--json"], 0)?.has("--json"),
        },
        "search" => {
            let words = Words::read(rest, &["--json"], 1)?;
            Command::Search {
                text: words.names.first().copied().unwrap_or_default().to_string(),
                json: words.has("--json"),
            }
        }
        "info" => {
            let words = Words::read(rest, &["--json"], 1)?;
            Command::Info {
                app: words.target(order)?,
                json: words.has("--json"),
            }
        }
        _ => {
            let words = Words::read(rest, &["--fix", "--json"], 0)?;
            Command::Doctor {
                fix: words.has("--fix"),
                json: words.has("--json"),
            }
        }
    })
}

/// `self install` and `self uninstall`.
fn own(rest: &[&str]) -> Result<Command, String> {
    match rest.split_first() {
        Some((&"install", rest)) => Words::read(rest, &[], 0).map(|_| Command::SelfInstall),
        Some((&"uninstall", rest)) => {
            let words = Words::read(rest, &["--all", "--purge", "--close"], 0)?;
            Ok(Command::SelfUninstall {
                all: words.has("--all"),
                purge: words.has("--purge"),
                close: words.has("--close"),
            })
        }
        _ => Err(texts::SELF_NEEDS_A_WORD.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use fexarium_domain::version::Version;

    use super::*;

    fn parse(line: &str) -> Result<Command, String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        Command::parse(&words)
    }

    #[test]
    fn install_takes_a_version_after_the_at_sign() {
        let Ok(Command::Install { app, yes, dry_run }) = parse("install spectrifex@0.0.1 --yes")
        else {
            panic!("not an install");
        };
        assert_eq!(app.version, Some(Version::new(0, 0, 1)));
        assert!(yes && !dry_run);
        assert!(parse("install").unwrap_err().contains("install"));
    }

    #[test]
    fn an_unknown_option_is_an_error_with_its_name() {
        for (line, wrong) in [
            ("install a1 --force", "--force"),
            ("list --yes", "--yes"),
            ("uninstall a1 b1", "b1"),
            ("--version --json", "--json"),
            ("fly", "fly"),
        ] {
            let error = parse(line).unwrap_err();
            assert!(error.contains(wrong), "{line}: {error}");
        }
    }

    #[test]
    fn an_installed_app_is_named_without_a_version() {
        for order in ["uninstall", "update", "rollback"] {
            assert!(parse(&format!("{order} a1@1.0.0")).is_err(), "{order}");
            assert!(parse(&format!("{order} o/r")).is_ok(), "{order}");
        }
        assert!(matches!(
            parse("update --check"),
            Ok(Command::Update {
                app: None,
                check: true,
                ..
            })
        ));
        assert!(parse("rollback").is_err() && parse("uninstall --purge").is_err());
    }

    #[test]
    fn self_needs_install_or_uninstall() {
        assert_eq!(parse("self install"), Ok(Command::SelfInstall));
        assert_eq!(
            parse("self uninstall --all"),
            Ok(Command::SelfUninstall {
                all: true,
                purge: false,
                close: false
            })
        );
        for bad in ["self", "self update", "self install --all"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn help_is_the_default_and_version_writes_the_contract_line() {
        assert_eq!(parse(""), Ok(Command::Help));
        assert_eq!(parse("--version"), Ok(Command::Version));
        assert_eq!(
            version_line(),
            format!("fexarium {}", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn only_the_orders_that_look_write_json() {
        assert!(parse("list --json").unwrap().wants_json());
        assert!(parse("search video --json").unwrap().wants_json());
        assert!(!parse("doctor").unwrap().wants_json());
    }

    #[test]
    fn the_help_names_every_order() {
        for order in [
            "install",
            "uninstall",
            "update",
            "rollback",
            "list",
            "search",
            "info",
            "doctor",
            "self install",
            "self uninstall",
            "--version",
            "help",
        ] {
            assert!(HELP.contains(&format!("fexarium {order}")), "{order}");
        }
    }
}
