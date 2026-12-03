//! What went wrong with the network, the files and the system.

/// What was being done, to go inside `io_failed`, `system_failed` and the like.
pub mod verb {
    pub const SET_ASIDE: &str = "apartar";
    pub const READ: &str = "leer";
    pub const WRITE: &str = "escribir";
    pub const LIST: &str = "listar";
    pub const CREATE: &str = "crear";
    pub const MOVE_TO: &str = "mover a";
    pub const COPY_TO: &str = "copiar a";
    pub const PUT_BACK: &str = "devolver";
    pub const REMOVE: &str = "borrar";
    pub const OPEN: &str = "abrir";
    pub const RUN: &str = "ejecutar";
    pub const RECYCLE: &str = "mandar a la Papelera";
    pub const LINK: &str = "enlazar";
    pub const LINK_TO: &str = "enlazar a";
    pub const READ_LINK: &str = "leer el enlace";
    pub const REMOVE_LINK: &str = "quitar el enlace";
    pub const PLACE_LINK: &str = "poner el enlace";
    pub const WRITE_SHORTCUT: &str = "escribir el acceso";
    pub const READ_SHORTCUT: &str = "leer el acceso";
    pub const REMOVE_SHORTCUT: &str = "borrar el acceso";
    pub const ASK_ELEVATION: &str = "saber si hay permisos de administrador";
    pub const ASK_OWN_PROGRAM: &str = "saber qué programa soy";
    pub const FIND_WINDOWS: &str = "buscar ventanas";
    pub const SEE_PROGRAMS: &str = "ver los programas en marcha";
}

pub const PATH_TOO_LONG: &str = "ruta larga";
pub const NOT_A_FOLDER: &str = "no es una carpeta";
pub const NOT_AS_ASKED: &str = "no quedó como se pidió";
pub const NO_NAME: &str = "sin nombre";

pub fn find_folder(name: &str) -> String {
    format!("hallar la carpeta {name}")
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
