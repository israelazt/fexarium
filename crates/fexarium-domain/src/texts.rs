//! What the user reads, in Spanish (decision D17). One place for each sentence; the
//! ones that carry a value are functions.

pub fn bad_version(text: &str) -> String {
    format!("versión no válida: «{text}» (solo x.y.z)")
}

pub const NO_WINDOWS_TARGET: &str = "no hay versión para windows-x86_64";

pub fn bad_manifest(why: &str) -> String {
    format!("el fexarium.json no se entiende: {why}")
}

pub fn newer_schema(schema: u64) -> String {
    format!(
        "este programa necesita un fexarium más nuevo (schema {schema}); ejecuta fexarium update fexarium"
    )
}

pub fn bad_field(field: &str, value: &str) -> String {
    format!("{field} no válido: «{value}»")
}

pub fn data_dir_outside(dir: &str) -> String {
    format!(r"data_dirs fuera de %LOCALAPPDATA%\Fexarium: «{dir}»")
}

pub fn bad_catalog(why: &str) -> String {
    format!("el catálogo no se entiende: {why}")
}

pub fn bad_target(text: &str) -> String {
    format!("«{text}» no es una app: escribe un nombre del catálogo u owner/repo, con @x.y.z si quieres una versión")
}

pub fn unexpected_redirect(repository: &str, location: &str) -> String {
    format!("{repository}: GitHub respondió con una dirección inesperada: «{location}»")
}

pub fn bad_sha256_file(name: &str) -> String {
    format!("el .sha256 publicado no es una línea válida para {name}")
}

pub fn bad_state(why: &str) -> String {
    format!("cli\\installed.json no se entiende ({why}): no se toca nada")
}
