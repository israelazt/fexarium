//! Why a command is refused: what was typed, or what the plan finds in the way.

use super::{language, Language};

words! {
    use_self_uninstall =>
        "para quitar fexarium usa fexarium self uninstall",
        "to remove fexarium use fexarium self uninstall";
    not_self_installed =>
        "fexarium no está instalado con self install: no hay nada que quitar",
        "fexarium is not installed with self install: there is nothing to remove";
    self_needs_a_word =>
        "escribe fexarium self install o fexarium self uninstall",
        "write fexarium self install or fexarium self uninstall";
    self_install_from_inside =>
        "self install se ejecuta desde fuera de la carpeta de fexarium; para actualizarlo usa fexarium update fexarium",
        "self install runs from outside the folder of fexarium; to update it use fexarium update fexarium";
    package_without_manifest =>
        "no está fexarium.json junto al programa: descomprime el paquete completo",
        "there is no fexarium.json next to the program: unpack the whole package";
    elevated =>
        "no uses fexarium como administrador: todo va en tu perfil; abre una terminal normal",
        "do not run fexarium as administrator: everything lives in your profile; open a normal terminal";
}

phrases! {
    not_installed(id: &str) =>
        "{id} no está instalada",
        "{id} is not installed";
    already_installed(id: &str, version: &str) =>
        "ya está instalada ({version}); usa fexarium update {id}",
        "already installed ({version}); use fexarium update {id}";
    windows_too_old(id: &str, needed: u32, have: u32) =>
        "{id} necesita Windows con la compilación {needed} o posterior (esta es la {have})",
        "{id} needs Windows build {needed} or later (this one is {have})";
    command_taken(command: &str, owner: &str) =>
        "el comando “{command}” ya es de {owner}",
        "the command “{command}” already belongs to {owner}";
    shortcut_taken(name: &str, owner: &str) =>
        "el acceso directo “{name}” ya es de {owner}",
        "the shortcut “{name}” already belongs to {owner}";
    foreign_file(file: &str) =>
        "{file} no es de ninguna app instalada: no lo toco",
        "{file} belongs to no installed app: I leave it alone";
    not_newer(id: &str, version: &str) =>
        "{id} ya está al día ({version})",
        "{id} is already up to date ({version})";
    nothing_to_go_back_to(id: &str) =>
        "{id} no tiene una versión anterior a la cual volver",
        "{id} has no previous version to go back to";
    previous_is_damaged(id: &str, version: &str) =>
        "la carpeta de {id} {version} no tiene su fexarium.json correcto: no se puede volver atrás",
        "the folder of {id} {version} lacks its right fexarium.json: cannot roll back";
    comes_from_elsewhere(id: &str, installed: &str, found: &str) =>
        "{id} se instaló desde {installed}: no la cambio por la de {found}",
        "{id} was installed from {installed}: I will not replace it with the one of {found}";
    name_of_the_family(repository: &str, id: &str) =>
        "{repository} dice ser {id}, un nombre de la familia Fexarium: no lo instalo",
        "{repository} claims to be {id}, a name of the Fexarium family: I will not install it";
    data_kept(folder: &str) =>
        "no borro los datos de {folder}: otra app instalada usa la misma carpeta",
        "I keep the data of {folder}: another installed app uses the same folder";
    not_the_cli_package(id: &str) =>
        "este paquete es de {id}, no de fexarium",
        "this package is of {id}, not of fexarium";
    other_cli_version(version: &str) =>
        "ya está instalado fexarium {version}; usa fexarium update fexarium",
        "fexarium {version} is already installed; use fexarium update fexarium";
    unknown_order(order: &str) =>
        "comando desconocido: {order} (fexarium help muestra la lista)",
        "unknown command: {order} (fexarium help lists them)";
    unknown_language(word: &str) =>
        "idioma desconocido: “{word}” (es, en o auto)",
        "unknown language: “{word}” (es, en or auto)";
    unknown_option(option: &str) =>
        "opción desconocida: {option}",
        "unknown option: {option}";
    unexpected_word(word: &str) =>
        "sobra “{word}”",
        "unexpected “{word}”";
    needs_an_app(order: &str) =>
        "{order} necesita el nombre de una app",
        "{order} needs the name of an app";
    no_version_here(name: &str) =>
        "“{name}”: aquí la app va sin @versión",
        "“{name}”: here the app goes without @version";
    not_of_the_family(repository: &str) =>
        "{repository} no es de la familia Fexarium; si confías en ese repositorio, vuelve a ejecutarlo con --yes",
        "{repository} is not of the Fexarium family; if you trust that repository, run it again with --yes";
    folder_not_registered(folder: &str) =>
        "ya existe {folder} y no está registrada: bórrala y vuelve a intentarlo",
        "{folder} exists already and is not registered: delete it and try again";
    app_is_open(id: &str, programs: &str) =>
        "{id} está abierta ({programs}); ciérrala o vuelve a ejecutarlo con --close",
        "{id} is open ({programs}); close it or run it again with --close";
    did_not_close(id: &str, programs: &str) =>
        "{id} sigue abierta ({programs}) 10 s después de pedirle que se cierre: ciérrala a mano",
        "{id} is still open ({programs}) 10 s after being asked to close: close it by hand";
}

pub fn apps_still_installed(apps: &[&str]) -> String {
    let apps = apps.join(", ");
    match language() {
        Language::Es => {
            format!(
                "quedan apps instaladas ({apps}): desinstálalas o vuelve a ejecutarlo con --all"
            )
        }
        Language::En => {
            format!(
                "some apps are still installed ({apps}): uninstall them or run it again with --all"
            )
        }
    }
}
