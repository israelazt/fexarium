//! Which language to speak, from what the user chose and how Windows is set. Both the
//! program and the shim ask here, before they say anything.

use std::path::Path;

use fexarium_domain::ports::Machine;
use fexarium_domain::settings::Settings;
use fexarium_domain::texts::set_language;

use crate::machine::WindowsMachine;

/// Sets the language of the process. What cannot be read counts as not there.
pub fn choose_language(settings_file: &Path) {
    let text = std::fs::read_to_string(settings_file).ok();
    let locale = WindowsMachine.locale().unwrap_or_default();
    set_language(Settings::parse(text.as_deref()).language_on(&locale));
}
