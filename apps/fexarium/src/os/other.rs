//! Elsewhere there are no adapters: nothing is pretended.

use std::path::Path;

use fexarium_app::Services;

pub fn services(_sandbox: Option<&Path>) -> Result<Services, String> {
    Err(fexarium_domain::texts::ONLY_ON_WINDOWS.to_string())
}
