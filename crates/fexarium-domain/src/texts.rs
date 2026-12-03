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

pub const ZIP_WITHOUT_MANIFEST: &str = "el zip no trae fexarium.json";
pub const ZIP_MANIFEST_DIFFERS: &str = "el fexarium.json del zip no es el de la etiqueta";
pub const PATH_ENTRY_NOT_FOUND: &str = "no encontré nuestra entrada en el PATH: no toco nada";
pub const PATH_NOT_WRITTEN: &str = "el PATH no quedó como se escribió";
pub const ELEVATED: &str =
    "no uses fexarium como administrador: todo va en tu perfil; abre una terminal normal";
pub const NOT_ON_PATH: &str =
    "la carpeta de órdenes no está en tu PATH: ejecuta fexarium self install";

pub fn undone(failed: &str) -> String {
    format!("{failed}. Se deshizo lo hecho: todo queda como estaba")
}

pub fn half_undone(failed: &str, left: &str) -> String {
    format!("{failed}. No pude deshacer todo ({left}): ejecuta fexarium doctor")
}

pub fn folder_not_registered(folder: &str) -> String {
    format!("ya existe {folder} y no está registrada: bórrala y repite")
}

pub fn changed_outside(what: &str) -> String {
    format!("{what} cambió fuera de fexarium: lo dejo como está")
}

pub fn removed_later(folder: &str, why: &str) -> String {
    format!("no pude borrar {folder} ({why}); lo intento en la siguiente orden")
}

pub fn not_recycled(folder: &str, why: &str) -> String {
    format!("no pude mandar {folder} a la Papelera ({why}): sigue ahí")
}

pub fn wrong_sha256(name: &str) -> String {
    format!("el sha256 de {name} no coincide con el publicado: no se instala")
}

pub fn not_a_program(path: &str) -> String {
    format!("{path} no es un programa de Windows")
}

pub fn missing_in_zip(path: &str) -> String {
    format!("el zip no trae {path}")
}

pub fn check_failed(code: i32, line: &str, wanted: &str) -> String {
    format!("la comprobación falló (código {code}, escribió «{line}», se esperaba «{wanted}»)")
}

pub fn not_of_the_family(repository: &str) -> String {
    format!("{repository} no es de la familia Fexarium; si confías en ese repo, repite con --yes")
}

pub fn installed(name: &str, version: &str) -> String {
    format!("{name} {version} instalada")
}

pub fn new_command(command: &str) -> String {
    format!("Orden: {command}")
}

pub fn new_shortcut(name: &str) -> String {
    format!(r"Menú Inicio: Fexarium\{name}")
}

pub const NOTHING_INSTALLED: &str = "No hay apps instaladas";

pub fn app_is_open(id: &str, programs: &str) -> String {
    format!("{id} está abierta ({programs}); ciérrala o repite con --close")
}

pub fn did_not_close(id: &str, programs: &str) -> String {
    format!(
        "{id} sigue abierta ({programs}) 10 s después de pedirle que se cierre: ciérrala a mano"
    )
}

pub fn updated(id: &str, version: &str) -> String {
    format!("{id} actualizada a {version}")
}

pub fn rolled_back(id: &str, version: &str) -> String {
    format!("{id} vuelve a {version}")
}

pub const SELF_INSTALL_FROM_INSIDE: &str =
    "self install se ejecuta desde fuera de la carpeta de fexarium; para ponerte al día usa fexarium update fexarium";
pub const PACKAGE_WITHOUT_MANIFEST: &str =
    "junto al programa no está fexarium.json: descomprime el paquete entero";
pub const SELF_UNINSTALLED: &str = "Fexarium desinstalado";
pub const OPEN_A_NEW_TERMINAL: &str = "Abre una terminal nueva para usar la orden fexarium";

pub fn uninstalled(id: &str) -> String {
    format!("{id} desinstalada")
}

pub fn left_in_temp(folder: &str) -> String {
    format!("El programa en marcha quedó en {folder}: Windows no deja borrarlo mientras corre")
}

pub fn left_behind(path: &str, why: &str) -> String {
    format!("Queda {path} ({why}): bórralo a mano")
}

pub fn still_there(path: &str) -> String {
    format!("{path} sigue en uso")
}

pub fn waits_removal(path: &str) -> String {
    format!("{path} espera a que se pueda borrar")
}

pub fn version_missing(id: &str, version: &str) -> String {
    format!("falta la carpeta de {id} {version}: desinstálala e instálala de nuevo")
}

pub fn junction_wrong(id: &str, version: &str) -> String {
    format!("el enlace current de {id} no lleva a {version}")
}

pub fn shim_wrong(id: &str, command: &str) -> String {
    format!("la orden {command} de {id} falta o no lleva donde debe")
}

pub fn shortcut_wrong(name: &str) -> String {
    format!("el acceso «{name}» falta o no lleva donde debe")
}

pub fn left_over(path: &str) -> String {
    format!("{path} sobra: quedó de una orden interrumpida")
}

pub fn not_registered(path: &str) -> String {
    format!("{path} no está registrada")
}

pub fn bad_address(url: &str) -> String {
    format!("dirección no admitida: {url}")
}

pub fn offline(code: u32) -> String {
    format!("sin conexión a internet (WinHTTP {code})")
}

pub fn network_failed(code: u32) -> String {
    format!("fallo de red (WinHTTP {code})")
}

pub fn server_answered(code: u16) -> String {
    format!("GitHub respondió {code}")
}

pub fn download_cut() -> String {
    "la descarga se cortó antes de terminar".to_string()
}

pub fn answer_too_large(url: &str) -> String {
    format!("la respuesta de {url} es demasiado grande")
}

pub fn answer_not_text(url: &str) -> String {
    format!("la respuesta de {url} no es texto")
}

pub fn not_written(path: &str, why: &str) -> String {
    format!("no pude escribir {path}: {why}")
}

pub const ANOTHER_ORDER: &str = "otra orden de fexarium está en marcha";
pub const ZIP_TOO_BIG: &str = "es más grande de lo admitido (2 GiB o 10 000 archivos)";

pub fn io_failed(what: &str, path: &str, why: &str) -> String {
    format!("no pude {what} {path}: {why}")
}

pub fn refused_outside(path: &str) -> String {
    format!("me niego a borrar fuera de las carpetas de fexarium: {path}")
}

pub fn refused_link(path: &str) -> String {
    format!("me niego a borrar a través de un enlace: {path}")
}

pub fn bad_zip(zip: &str, why: &str) -> String {
    format!("no pude descomprimir {zip}: {why}")
}

pub fn dangerous_name(name: &str) -> String {
    format!("el zip trae un nombre peligroso: «{name}»")
}

pub fn not_a_link(path: &str) -> String {
    format!("{path} no es un enlace: no lo toco")
}

pub const NOT_ANNOUNCED: &str =
    "no pude avisar a los programas abiertos del cambio del PATH: lo verán las terminales nuevas";

pub fn registry_failed(what: &str, key: &str, value: &str, code: u32) -> String {
    format!("no pude {what} el valor {value} de HKCU o HKLM, clave {key} (error {code})")
}

pub const NO_OS_BUILD: &str = "no pude saber la compilación de Windows";

pub fn system_failed(what: &str, why: &str) -> String {
    format!("no pude {what}: {why}")
}

pub fn check_too_long(seconds: u64) -> String {
    format!("el check no respondió en {seconds} s")
}

pub const SHIM_ONLY_ON_WINDOWS: &str = "fexarium-shim solo funciona en Windows";

pub fn shim_failed(target: &str) -> String {
    format!("fexarium-shim: no encuentro {target}; ejecuta fexarium doctor --fix")
}

pub const ONLY_ON_WINDOWS: &str = "fexarium solo funciona en Windows de momento";

pub fn in_sandbox(folder: &str) -> String {
    format!("Sandbox: todo va a {folder} y a una rama de pruebas del registro")
}

pub fn progress(what: &str, done: u64, total: Option<u64>) -> String {
    let kilo = |bytes: u64| bytes / 1000;
    match total.filter(|t| *t > 0) {
        Some(total) => format!(
            "Descargando {what}… {} % ({} kB de {} kB)",
            done.saturating_mul(100) / total,
            kilo(done),
            kilo(total)
        ),
        None => format!("Descargando {what}… {} kB", kilo(done)),
    }
}
