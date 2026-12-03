//! What the orders print: the help, their results and what `--dry-run` describes.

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

pub const NOTHING_FOUND: &str =
    "Ninguna app del catálogo coincide (una app nueva tarda hasta 1 h en aparecer)";
pub const ALL_IN_ORDER: &str = "Todo está en orden";
pub const NO_CHANGES: &str = "No haría ningún cambio";

pub fn would_do(changes: &str) -> String {
    format!("Se haría (no se ha cambiado nada):\n{changes}")
}

pub fn previous_note(version: &str) -> String {
    format!(" (anterior {version})")
}

pub fn installed_note(version: &str) -> String {
    format!(" [instalada {version}]")
}

pub const FIXED: &str = "arreglado";
pub const FIXABLE: &str = "se arregla con --fix";
pub const BY_HAND: &str = "hay que mirarlo a mano";

pub fn up_to_date(id: &str, version: &str) -> String {
    format!("{id}  {version} (al día)")
}

pub const IS_INSTALLED: &str = "instalada";
pub const IS_NOT_INSTALLED: &str = "sin instalar";
pub const NONE_OF_THEM: &str = "ninguna";
pub const REPOSITORY: &str = "Repositorio";
pub const LICENSE: &str = "Licencia";
pub const COMMANDS: &str = "Órdenes";
pub const SHORTCUTS: &str = "Accesos";
pub const DATA: &str = "Datos";

pub fn will_extract(id: &str, version: &str) -> String {
    format!(r"Guardar {id} {version} en apps\{id}\{version}")
}

pub fn will_activate(id: &str, version: &str) -> String {
    format!("Activar {id} {version}")
}

pub fn will_write_command(command: &str, id: &str) -> String {
    format!("Escribir la orden {command} ({id})")
}

pub fn will_remove_command(command: &str, id: &str) -> String {
    format!("Quitar la orden {command} ({id})")
}

pub fn will_write_shortcut(name: &str) -> String {
    format!("Escribir el acceso «{name}» del menú Inicio")
}

pub fn will_remove_shortcut(name: &str) -> String {
    format!("Quitar el acceso «{name}» del menú Inicio")
}

pub fn will_remove_link(id: &str) -> String {
    format!(r"Quitar el enlace apps\{id}\current")
}

pub fn will_add_to_path(entry: &str) -> String {
    format!("Añadir {entry} al PATH del usuario")
}

pub fn will_remove_from_path(entry: &str) -> String {
    format!("Quitar {entry} del PATH del usuario")
}

pub const WILL_SAVE_STATE: &str = "Guardar lo instalado";

pub fn will_remove_folder(folder: &str) -> String {
    format!("Borrar la carpeta {folder}")
}

pub fn will_recycle(name: &str) -> String {
    format!("Mandar los datos de «{name}» a la Papelera")
}

pub fn the_shortcut(name: &str) -> String {
    format!("el acceso «{name}»")
}

pub fn quoted_field(field: &str, value: &str) -> String {
    format!("{field} «{value}»")
}
