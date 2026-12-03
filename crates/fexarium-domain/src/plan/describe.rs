//! One line in Spanish for each change, for `--dry-run` and for the log.

use super::Change;

impl Change {
    pub fn describe(&self) -> String {
        match self {
            Self::Extract { id, version } => {
                format!(r"Guardar {id} {version} en apps\{id}\{version}")
            }
            Self::Activate { id, version } => format!("Activar {id} {version}"),
            Self::WriteShim { id, command, .. } => format!("Escribir la orden {command} ({id})"),
            Self::RemoveShim { id, command } => format!("Quitar la orden {command} ({id})"),
            Self::WriteShortcut { name, .. } => {
                format!("Escribir el acceso «{name}» del menú Inicio")
            }
            Self::RemoveShortcut { name, .. } => {
                format!("Quitar el acceso «{name}» del menú Inicio")
            }
            Self::RemoveJunction { id } => format!(r"Quitar el enlace apps\{id}\current"),
            Self::AddToPath { entry } => format!("Añadir {entry} al PATH del usuario"),
            Self::RemoveFromPath { entry } => format!("Quitar {entry} del PATH del usuario"),
            Self::SaveState => "Guardar lo instalado".to_string(),
            Self::RemoveFolder { relative } => format!("Borrar la carpeta {relative}"),
            Self::RecycleData { name } => format!("Mandar los datos de «{name}» a la Papelera"),
        }
    }
}
