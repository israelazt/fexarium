//! Elsewhere there are no adapters: nothing is pretended.

use std::path::Path;

use fexarium_app::Services;

pub fn choose_language(_sandbox: Option<&Path>) {}

pub fn services(_sandbox: Option<&Path>) -> Result<Services, String> {
    Err(fexarium_domain::texts::only_on_windows().to_string())
}
