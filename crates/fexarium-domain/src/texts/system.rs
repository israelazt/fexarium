//! What went wrong with the network, the files and the system.

use super::{language, Language};

/// What was being done, to go inside `io_failed`, `system_failed` and the like.
pub mod verb {
    words! {
        set_aside => "apartar", "set aside";
        read => "leer", "read";
        write => "escribir", "write";
        list => "listar", "list";
        create => "crear", "create";
        move_to => "mover a", "move to";
        copy_to => "copiar a", "copy to";
        put_back => "restaurar", "put back";
        remove => "borrar", "delete";
        open => "abrir", "open";
        run => "ejecutar", "run";
        recycle => "enviar a la Papelera de reciclaje", "send to the Recycle Bin";
        link => "enlazar", "link";
        link_to => "enlazar a", "link to";
        read_link => "leer el enlace", "read the link";
        remove_link => "quitar el enlace", "remove the link";
        place_link => "poner el enlace", "put the link";
        write_shortcut => "crear el acceso directo", "write the shortcut";
        read_shortcut => "leer el acceso directo", "read the shortcut";
        remove_shortcut => "borrar el acceso directo", "delete the shortcut";
        ask_elevation => "saber si hay permisos de administrador", "tell whether this is an administrator";
        ask_own_program => "saber qué programa soy", "tell which program this is";
        find_windows => "buscar ventanas", "look for windows";
        see_programs => "ver los programas en ejecución", "see the running programs";
    }
}

words! {
    path_too_long => "ruta demasiado larga", "path too long";
    not_a_folder => "no es una carpeta", "not a folder";
    not_as_asked => "no quedó como se pidió", "it did not end up as asked";
    no_name => "sin nombre", "no name";
    another_order => "otro comando de fexarium está en ejecución", "another fexarium command is running";
    zip_too_big =>
        "es más grande de lo admitido (2 GiB o 10 000 archivos)",
        "is larger than allowed (2 GiB or 10,000 files)";
    download_cut_off => "la descarga se cortó antes de terminar", "the download was cut off before the end";
    not_announced =>
        "no pude avisar del cambio del PATH a los programas abiertos: lo verán las terminales nuevas",
        "could not tell the open programs that the PATH changed: new terminals will see it";
    no_os_build => "no pude saber la compilación de Windows", "could not tell the build of Windows";
    shim_only_on_windows => "fexarium-shim solo funciona en Windows", "fexarium-shim only works on Windows";
    only_on_windows => "fexarium por ahora solo funciona en Windows", "fexarium only works on Windows so far";
}

phrases! {
    find_folder(name: &str) =>
        "encontrar la carpeta {name}",
        "find the folder {name}";
    bad_address(url: &str) =>
        "dirección no admitida: {url}",
        "address not allowed: {url}";
    offline(code: u32) =>
        "sin conexión a internet (WinHTTP {code})",
        "no internet connection (WinHTTP {code})";
    network_failed(code: u32) =>
        "falla de red (WinHTTP {code})",
        "network failure (WinHTTP {code})";
    server_answered(code: u16) =>
        "GitHub respondió {code}",
        "GitHub answered {code}";
    answer_too_large(url: &str) =>
        "la respuesta de {url} es demasiado grande",
        "the answer of {url} is too large";
    answer_not_text(url: &str) =>
        "la respuesta de {url} no es texto",
        "the answer of {url} is not text";
    not_written(path: &str, why: &str) =>
        "no pude escribir {path}: {why}",
        "could not write {path}: {why}";
    io_failed(what: &str, path: &str, why: &str) =>
        "no pude {what} {path}: {why}",
        "could not {what} {path}: {why}";
    refused_outside(path: &str) =>
        "no voy a borrar fuera de las carpetas de fexarium: {path}",
        "refusing to delete outside the folders of fexarium: {path}";
    refused_link(path: &str) =>
        "no voy a borrar a través de un enlace: {path}",
        "refusing to delete through a link: {path}";
    bad_zip(zip: &str, why: &str) =>
        "no pude descomprimir {zip}: {why}",
        "could not unpack {zip}: {why}";
    dangerous_name(name: &str) =>
        "el zip trae un nombre peligroso: “{name}”",
        "the zip carries a dangerous name: “{name}”";
    not_a_link(path: &str) =>
        "{path} no es un enlace: no lo toco",
        "{path} is not a link: I leave it alone";
    registry_failed(what: &str, key: &str, value: &str, code: u32) =>
        "no pude {what} el valor {value} de HKCU o HKLM, clave {key} (error {code})",
        "could not {what} the value {value} of HKCU or HKLM, key {key} (error {code})";
    system_failed(what: &str, why: &str) =>
        "no pude {what}: {why}",
        "could not {what}: {why}";
    check_too_long(seconds: u64) =>
        "la comprobación no respondió en {seconds} s",
        "the check did not answer in {seconds} s";
    shim_failed(target: &str) =>
        "fexarium-shim: no encuentro {target}; ejecuta fexarium doctor --fix",
        "fexarium-shim: cannot find {target}; run fexarium doctor --fix";
    in_sandbox(folder: &str) =>
        "Sandbox: todo va a {folder} y a una rama de pruebas del registro",
        "Sandbox: everything goes to {folder} and to a test branch of the registry";
}

pub fn progress(what: &str, done: u64, total: Option<u64>) -> String {
    let kilo = |bytes: u64| bytes / 1000;
    let downloading = match language() {
        Language::Es => "Descargando",
        Language::En => "Downloading",
    };
    match total.filter(|t| *t > 0) {
        Some(total) => {
            let of = match language() {
                Language::Es => "de",
                Language::En => "of",
            };
            format!(
                "{downloading} {what}… {} % ({} kB {of} {} kB)",
                done.saturating_mul(100) / total,
                kilo(done),
                kilo(total)
            )
        }
        None => format!("{downloading} {what}… {} kB", kilo(done)),
    }
}
