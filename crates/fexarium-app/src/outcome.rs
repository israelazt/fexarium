//! What an order returns: data, with its text and JSON forms. The JSON names are a
//! contract with the scripts that read them.

use fexarium_domain::plan::{Change, Plan};
use serde::{Serialize, Serializer};
use serde_json::{json, Value};

/// One installed app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppRow {
    pub id: String,
    pub version: String,
    pub previous: Option<String>,
    pub repository: String,
    pub from_catalog: bool,
}

/// One app of the catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CatalogRow {
    pub id: String,
    pub repository: String,
    pub description: String,
    /// The installed version, if it is.
    pub installed: Option<String>,
}

/// What `info` says of an app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InfoView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub repository: String,
    /// The installed version, or the one that would be installed.
    pub version: String,
    pub installed: bool,
    pub license: String,
    pub commands: Vec<String>,
    pub shortcuts: Vec<String>,
    pub data_dirs: Vec<String>,
}

/// Something `doctor` found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub what: String,
    /// The change that puts it right, when there is one.
    #[serde(rename = "fixable", serialize_with = "is_some")]
    pub fix: Option<Change>,
    pub fixed: bool,
}

// The signature is the one serde asks for.
#[allow(clippy::ref_option)]
fn is_some<S: Serializer>(fix: &Option<Change>, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(fix.is_some())
}

/// What `update --check` says of an installed app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateRow {
    pub id: String,
    pub installed: String,
    pub latest: String,
    pub newer: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Done {
        lines: Vec<String>,
    },
    NothingToDo(String),
    /// `--dry-run`: what would be done.
    Planned(Plan),
    Installed(Vec<AppRow>),
    Found(Vec<CatalogRow>),
    Info(InfoView),
    Health(Vec<Finding>),
    Updates(Vec<UpdateRow>),
}

impl Outcome {
    pub fn done(line: String) -> Self {
        Self::Done { lines: vec![line] }
    }

    pub fn to_text(&self) -> String {
        match self {
            Self::Done { lines } => lines.join("\n"),
            Self::NothingToDo(message) => message.clone(),
            Self::Planned(plan) => planned_text(plan),
            Self::Installed(rows) => rows_text(rows, "No hay apps instaladas", app_line),
            Self::Found(rows) => rows_text(
                rows,
                "Ninguna app del catálogo coincide (una app nueva tarda hasta 1 h en aparecer)",
                catalog_line,
            ),
            Self::Info(info) => info_text(info),
            Self::Health(findings) => rows_text(findings, "Todo está en orden", finding_line),
            Self::Updates(rows) => rows_text(rows, "No hay apps instaladas", update_line),
        }
    }

    pub fn to_json(&self) -> String {
        let value: Value = match self {
            Self::Done { lines } => json!({ "lines": lines }),
            Self::NothingToDo(message) => json!({ "message": message }),
            Self::Planned(plan) => json!({ "changes": plan.describe() }),
            Self::Installed(rows) => json!({ "apps": rows }),
            Self::Found(rows) => json!({ "apps": rows }),
            Self::Info(info) => json!(info),
            Self::Health(findings) => json!({ "findings": findings }),
            Self::Updates(rows) => json!({ "updates": rows }),
        };
        serde_json::to_string_pretty(&value).unwrap_or_default()
    }

    /// 0 when it went well; 1 when `doctor` leaves something wrong.
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Health(findings) => i32::from(findings.iter().any(|f| !f.fixed)),
            _ => 0,
        }
    }
}

fn rows_text<T>(rows: &[T], empty: &str, line: fn(&T) -> String) -> String {
    if rows.is_empty() {
        return empty.to_string();
    }
    rows.iter().map(line).collect::<Vec<_>>().join("\n")
}

fn planned_text(plan: &Plan) -> String {
    if plan.changes.is_empty() {
        return "No haría ningún cambio".to_string();
    }
    let changes: Vec<String> = plan.describe().iter().map(|c| format!("  {c}")).collect();
    format!("Se haría (no se ha cambiado nada):\n{}", changes.join("\n"))
}

fn app_line(row: &AppRow) -> String {
    let previous = row
        .previous
        .as_ref()
        .map_or_else(String::new, |p| format!(" (anterior {p})"));
    format!("{}  {}{previous}  {}", row.id, row.version, row.repository)
}

fn catalog_line(row: &CatalogRow) -> String {
    let installed = row
        .installed
        .as_ref()
        .map_or_else(String::new, |v| format!(" [instalada {v}]"));
    format!("{}  {}{installed}", row.id, row.description)
}

fn finding_line(finding: &Finding) -> String {
    let state = match (finding.fixed, &finding.fix) {
        (true, _) => "arreglado",
        (false, Some(_)) => "se arregla con --fix",
        (false, None) => "hay que mirarlo a mano",
    };
    format!("{} ({state})", finding.what)
}

fn update_line(row: &UpdateRow) -> String {
    if row.newer {
        format!("{}  {} → {}", row.id, row.installed, row.latest)
    } else {
        format!("{}  {} (al día)", row.id, row.installed)
    }
}

fn info_text(info: &InfoView) -> String {
    let state = if info.installed {
        "instalada"
    } else {
        "sin instalar"
    };
    let list = |items: &[String]| {
        if items.is_empty() {
            "ninguna".to_string()
        } else {
            items.join(", ")
        }
    };
    format!(
        "{} {} ({state})\n{}\nRepositorio: {}\nLicencia: {}\nÓrdenes: {}\nAccesos: {}\nDatos: {}",
        info.name,
        info.version,
        info.description,
        info.repository,
        info.license,
        list(&info.commands),
        list(&info.shortcuts),
        list(&info.data_dirs),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row() -> AppRow {
        AppRow {
            id: "a1".into(),
            version: "1.0.0".into(),
            previous: None,
            repository: "o/a1".into(),
            from_catalog: true,
        }
    }

    #[test]
    fn the_list_json_names_are_stable() {
        let json: Value = serde_json::from_str(&Outcome::Installed(vec![row()]).to_json()).unwrap();
        let expected = json!({ "apps": [{
            "id": "a1", "version": "1.0.0", "previous": null,
            "repository": "o/a1", "from_catalog": true }] });
        assert_eq!(json, expected);
    }

    #[test]
    fn an_empty_list_says_so() {
        assert_eq!(
            Outcome::Installed(Vec::new()).to_text(),
            "No hay apps instaladas"
        );
        assert_eq!(Outcome::Health(Vec::new()).to_text(), "Todo está en orden");
    }

    #[test]
    fn something_left_wrong_is_a_failure() {
        let finding = |fixed| Finding {
            what: "x".into(),
            fix: Some(Change::SaveState),
            fixed,
        };
        assert_eq!(Outcome::Health(vec![finding(false)]).exit_code(), 1);
        assert_eq!(Outcome::Health(vec![finding(true)]).exit_code(), 0);
        assert_eq!(Outcome::NothingToDo("n".into()).exit_code(), 0);
        let json = Outcome::Health(vec![finding(false)]).to_json();
        assert!(json.contains("\"fixable\": true"), "{json}");
    }
}
