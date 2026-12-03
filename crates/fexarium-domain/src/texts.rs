//! What the user reads, in Spanish (decision D17). One place for each sentence; the
//! ones that carry a value are functions.

pub fn bad_version(text: &str) -> String {
    format!("versión no válida: «{text}» (solo x.y.z)")
}
