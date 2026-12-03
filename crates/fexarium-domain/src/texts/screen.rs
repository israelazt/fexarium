//! What the commands print: the help, their results and what `--dry-run` describes.

use super::Language;

words! {
    help =>
"Fexarium: instala y actualiza las apps de la familia Fexarium

Uso:
  fexarium install <app>[@<versión>] [--yes] [--dry-run]   Instala una app
  fexarium uninstall <app> [--purge] [--close] [--dry-run] La quita; --purge envía sus datos a la Papelera
  fexarium update [<app>] [--check] [--close] [--dry-run]  Actualiza una app, o todas
  fexarium rollback <app> [--close]                        Vuelve a la versión anterior
  fexarium list [--json]                                   Lo instalado
  fexarium search [<texto>] [--json]                       Busca en el catálogo
  fexarium info <app> [--json]                             Qué es una app
  fexarium doctor [--fix] [--json]                         Revisa lo instalado
  fexarium language [es|en|auto]                           El idioma de los mensajes
  fexarium self install                                    Instala fexarium (lo hace install.ps1)
  fexarium self uninstall [--all] [--purge] [--close]      Quita fexarium
  fexarium --version                                       Muestra la versión
  fexarium help                                            Esta ayuda

<app> es un nombre del catálogo (spectrifex) u owner/repo.
--close pide cerrar la app si está abierta; --yes acepta un repositorio que no es de la familia.
",
"Fexarium: installs and updates the apps of the Fexarium family

Usage:
  fexarium install <app>[@<version>] [--yes] [--dry-run]   Installs an app
  fexarium uninstall <app> [--purge] [--close] [--dry-run] Removes it; --purge sends its data to the Recycle Bin
  fexarium update [<app>] [--check] [--close] [--dry-run]  Updates one app, or all of them
  fexarium rollback <app> [--close]                        Goes back to the previous version
  fexarium list [--json]                                   What is installed
  fexarium search [<text>] [--json]                        Searches the catalog
  fexarium info <app> [--json]                             What an app is
  fexarium doctor [--fix] [--json]                         Checks what is installed
  fexarium language [es|en|auto]                           The language of the messages
  fexarium self install                                    Installs fexarium (install.ps1 does it)
  fexarium self uninstall [--all] [--purge] [--close]      Removes fexarium
  fexarium --version                                       Prints the version
  fexarium help                                            This help

<app> is a name of the catalog (spectrifex) or owner/repo.
--close asks the app to close if it is open; --yes accepts a repository outside the family.
";
    nothing_found =>
        "Ninguna app del catálogo coincide (una app nueva tarda hasta 1 h en aparecer)",
        "No app of the catalog matches (a new app takes up to 1 h to show up)";
    all_in_order => "Todo está en orden", "Everything is in order";
    no_changes => "No haría ningún cambio", "Nothing would change";
    fixed => "arreglado", "fixed";
    fixable => "se arregla con --fix", "--fix repairs it";
    by_hand => "hay que revisarlo a mano", "needs a look by hand";
    is_installed => "instalada", "installed";
    is_not_installed => "sin instalar", "not installed";
    none_of_them => "ninguno", "none";
    repository_label => "Repositorio", "Repository";
    license_label => "Licencia", "License";
    commands_label => "Comandos", "Commands";
    shortcuts_label => "Accesos directos", "Shortcuts";
    data_label => "Datos", "Data";
    will_save_state => "Guardar lo instalado", "Save what is installed";
}

/// Said in the language it is about, which may have just been chosen.
pub fn language_in_use(language: Language, chosen: bool) -> String {
    match (language, chosen) {
        (Language::Es, true) => {
            "Idioma: español latino (es), elegido por ti. fexarium language auto vuelve a seguir a Windows"
        }
        (Language::Es, false) => {
            "Idioma: español latino (es), el de Windows. Fíjalo con fexarium language es|en"
        }
        (Language::En, true) => {
            "Language: English (en), chosen by you. fexarium language auto follows Windows again"
        }
        (Language::En, false) => {
            "Language: English (en), the one of Windows. Set it with fexarium language es|en"
        }
    }
    .to_string()
}

phrases! {
    would_do(changes: &str) =>
        "Se haría (no se ha cambiado nada):\n{changes}",
        "This would be done (nothing was changed):\n{changes}";
    previous_note(version: &str) =>
        " (anterior {version})",
        " (previous {version})";
    installed_note(version: &str) =>
        " [instalada {version}]",
        " [installed {version}]";
    up_to_date(id: &str, version: &str) =>
        "{id}  {version} (al día)",
        "{id}  {version} (up to date)";
    will_extract(id: &str, version: &str) =>
        r"Guardar {id} {version} en apps\{id}\{version}",
        r"Store {id} {version} in apps\{id}\{version}";
    will_activate(id: &str, version: &str) =>
        "Activar {id} {version}",
        "Activate {id} {version}";
    will_write_command(command: &str, id: &str) =>
        "Crear el comando {command} ({id})",
        "Write the command {command} ({id})";
    will_remove_command(command: &str, id: &str) =>
        "Quitar el comando {command} ({id})",
        "Remove the command {command} ({id})";
    will_write_shortcut(name: &str) =>
        "Crear el acceso directo “{name}” en el menú Inicio",
        "Write the Start menu shortcut “{name}”";
    will_remove_shortcut(name: &str) =>
        "Quitar el acceso directo “{name}” del menú Inicio",
        "Remove the Start menu shortcut “{name}”";
    will_remove_link(id: &str) =>
        r"Quitar el enlace apps\{id}\current",
        r"Remove the link apps\{id}\current";
    will_add_to_path(entry: &str) =>
        "Agregar {entry} al PATH del usuario",
        "Add {entry} to the PATH of the user";
    will_remove_from_path(entry: &str) =>
        "Quitar {entry} del PATH del usuario",
        "Remove {entry} from the PATH of the user";
    will_remove_folder(folder: &str) =>
        "Borrar la carpeta {folder}",
        "Delete the folder {folder}";
    will_recycle(name: &str) =>
        "Enviar los datos de “{name}” a la Papelera de reciclaje",
        "Send the data of “{name}” to the Recycle Bin";
}
