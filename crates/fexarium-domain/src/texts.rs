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

pub const USE_SELF_UNINSTALL: &str = "para quitar fexarium usa fexarium self uninstall";
pub const NOT_SELF_INSTALLED: &str =
    "fexarium no está instalado con self install: no hay nada que quitar";

pub fn not_installed(id: &str) -> String {
    format!("{id} no está instalada")
}

pub fn already_installed(id: &str, version: &str) -> String {
    format!("ya está instalada ({version}); usa fexarium update {id}")
}

pub fn windows_too_old(id: &str, needed: u32, have: u32) -> String {
    format!("{id} necesita Windows con la compilación {needed} o posterior (esta es la {have})")
}

pub fn command_taken(command: &str, owner: &str) -> String {
    format!("la orden «{command}» ya es de {owner}")
}

pub fn shortcut_taken(name: &str, owner: &str) -> String {
    format!("el acceso «{name}» ya es de {owner}")
}

pub fn foreign_file(file: &str) -> String {
    format!("{file} no es de ninguna app instalada: no lo toco")
}

pub fn not_newer(id: &str, version: &str) -> String {
    format!("{id} ya está al día ({version})")
}

pub fn nothing_to_go_back_to(id: &str) -> String {
    format!("{id} no tiene una versión anterior a la que volver")
}

pub fn previous_is_damaged(id: &str, version: &str) -> String {
    format!("la carpeta de {id} {version} no tiene su fexarium.json correcto: no se vuelve atrás")
}

pub fn not_the_cli_package(id: &str) -> String {
    format!("este paquete es de {id}, no de fexarium")
}

pub fn other_cli_version(version: &str) -> String {
    format!("ya está instalado fexarium {version}; usa fexarium update fexarium")
}

pub fn apps_still_installed(apps: &[&str]) -> String {
    format!(
        "quedan apps instaladas ({}): desinstálalas o repite con --all",
        apps.join(", ")
    )
}

pub const SELF_NEEDS_A_WORD: &str = "escribe fexarium self install o fexarium self uninstall";

pub fn unknown_order(order: &str) -> String {
    format!("orden desconocida: {order} (fexarium help las lista)")
}

pub fn unknown_option(option: &str) -> String {
    format!("opción desconocida: {option}")
}

pub fn unexpected_word(word: &str) -> String {
    format!("sobra «{word}»")
}

pub fn needs_an_app(order: &str) -> String {
    format!("{order} necesita el nombre de una app")
}

pub fn no_version_here(name: &str) -> String {
    format!("«{name}»: aquí la app va sin @versión")
}

pub fn old_catalog(why: &str) -> String {
    format!("no pude leer el catálogo publicado ({why}); uso el que tengo")
}

pub fn not_published(url: &str) -> String {
    format!("no está publicado: {url}")
}

pub fn not_in_catalog(id: &str) -> String {
    format!("no hay ninguna app «{id}» en el catálogo (una nueva tarda hasta 1 h en aparecer); también puedes escribir owner/repo")
}

pub fn bad_tag(repository: &str, tag: &str) -> String {
    format!("{repository}: la etiqueta «{tag}» no es v y una versión x.y.z")
}

pub fn no_manifest(repository: &str, tag: &str) -> String {
    format!("{repository} no publica fexarium.json en {tag}: no sé instalarlo")
}

pub fn no_releases(repository: &str) -> String {
    format!("{repository} no tiene versiones publicadas")
}

pub fn no_repository(repository: &str) -> String {
    format!("no existe el repositorio {repository}")
}

pub fn web_answered(repository: &str, code: u16) -> String {
    format!("{repository}: GitHub respondió {code}")
}

pub fn manifest_disagrees(field: &str, value: &str) -> String {
    format!("el fexarium.json publicado no es de esta versión: {field} dice «{value}»")
}
