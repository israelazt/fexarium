//! What is said while a command works, when it ends and what `doctor` finds.

words! {
    path_entry_not_found =>
        "no encontré nuestra entrada en el PATH: no toco nada",
        "our entry is not in the PATH: nothing is touched";
    path_not_written =>
        "el PATH no quedó como se escribió",
        "the PATH did not end up as written";
    not_on_path =>
        "la carpeta de comandos no está en tu PATH: ejecuta fexarium self install",
        "the folder of commands is not in your PATH: run fexarium self install";
    nothing_installed =>
        "No hay apps instaladas",
        "No apps are installed";
    self_uninstalled =>
        "Fexarium desinstalado",
        "Fexarium uninstalled";
    open_a_new_terminal =>
        "Abre una terminal nueva para usar el comando fexarium",
        "Open a new terminal to use the fexarium command";
}

phrases! {
    undone(failed: &str) =>
        "{failed}. Se deshizo lo hecho: todo queda como estaba",
        "{failed}. What was done is undone: everything is as before";
    half_undone(failed: &str, left: &str) =>
        "{failed}. No pude deshacer todo ({left}): ejecuta fexarium doctor",
        "{failed}. Could not undo everything ({left}): run fexarium doctor";
    changed_outside(what: &str) =>
        "{what} cambió fuera de fexarium: lo dejo como está",
        "{what} changed outside fexarium: I leave it as it is";
    removed_later(folder: &str, why: &str) =>
        "no pude borrar {folder} ({why}); lo intentaré en el siguiente comando",
        "could not delete {folder} ({why}); the next command tries again";
    not_recycled(folder: &str, why: &str) =>
        "no pude enviar {folder} a la Papelera de reciclaje ({why}): sigue ahí",
        "could not send {folder} to the Recycle Bin ({why}): it is still there";
    installed(name: &str, version: &str) =>
        "{name} {version} instalada",
        "{name} {version} installed";
    new_command(command: &str) =>
        "Comando: {command}",
        "Command: {command}";
    new_shortcut(name: &str) =>
        r"Menú Inicio: Fexarium\{name}",
        r"Start menu: Fexarium\{name}";
    updated(id: &str, version: &str) =>
        "{id} actualizada a {version}",
        "{id} updated to {version}";
    rolled_back(id: &str, version: &str) =>
        "{id} volvió a {version}",
        "{id} is back to {version}";
    uninstalled(id: &str) =>
        "{id} desinstalada",
        "{id} uninstalled";
    left_in_temp(folder: &str) =>
        "El programa en ejecución quedó en {folder}: Windows no permite borrarlo mientras corre",
        "The running program is left in {folder}: Windows cannot delete it while it runs";
    left_behind(path: &str, why: &str) =>
        "Queda {path} ({why}): bórralo a mano",
        "{path} is left ({why}): delete it by hand";
    still_there(path: &str) =>
        "{path} sigue en uso",
        "{path} is still in use";
    waits_removal(path: &str) =>
        "{path} está esperando a que se pueda borrar",
        "{path} waits until it can be deleted";
    version_missing(id: &str, version: &str) =>
        "falta la carpeta de {id} {version}: desinstálala e instálala de nuevo",
        "the folder of {id} {version} is missing: uninstall it and install it again";
    junction_wrong(id: &str, version: &str) =>
        "el enlace current de {id} no lleva a {version}",
        "the current link of {id} does not lead to {version}";
    shim_wrong(id: &str, command: &str) =>
        "el comando {command} de {id} falta o no lleva a donde debe",
        "the command {command} of {id} is missing or leads somewhere else";
    shortcut_wrong(name: &str) =>
        "el acceso directo “{name}” falta o no lleva a donde debe",
        "the shortcut “{name}” is missing or leads somewhere else";
    left_over(path: &str) =>
        "{path} sobra: quedó de un comando interrumpido",
        "{path} is left over from an interrupted command";
    not_registered(path: &str) =>
        "{path} no está registrada",
        "{path} is not registered";
    the_shortcut(name: &str) =>
        "el acceso directo “{name}”",
        "the shortcut “{name}”";
}
