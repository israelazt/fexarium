//! The real adapters of Windows, wired into the application.

use std::path::Path;

use fexarium_app::{Host, Ports, Services};
use fexarium_domain::layout::Layout;
use fexarium_platform as platform;

/// Speaks the language the user chose, or the one of Windows. Where the places cannot
/// be found, `services` says why a moment later.
pub fn choose_language(sandbox: Option<&Path>) {
    let places = match sandbox {
        Some(folder) => platform::sandbox_places(folder),
        None => platform::real_places(),
    };
    if let Ok(places) = places {
        platform::choose_language(&Layout::new(places).settings_file());
    }
}

/// With `sandbox`, nothing outside that folder and the scratch branch of the registry
/// is touched.
pub fn services(sandbox: Option<&Path>) -> Result<Services, String> {
    let (places, user_path) = match sandbox {
        Some(folder) => (
            platform::sandbox_places(folder)?,
            platform::RegistryUserPath::sandbox(),
        ),
        None => (platform::real_places()?, platform::RegistryUserPath::real()),
    };
    let layout = Layout::new(places);
    platform::install_file_log(layout.log_file());
    let ports = Ports {
        web: Box::new(platform::WinHttpWeb::new()?),
        files: Box::new(platform::LocalFiles::new(layout.clone())),
        links: Box::new(platform::WindowsLinks),
        user_path: Box::new(user_path),
        programs: Box::new(platform::WindowsPrograms),
        machine: Box::new(platform::WindowsMachine),
        clock: Box::new(platform::SystemClock::new()),
        notices: Box::new(platform::ConsoleNotices::default()),
    };
    let host = Host {
        exe_dir: platform::own_dir()?,
        pid: std::process::id(),
    };
    Ok(Services {
        ports,
        layout,
        host,
    })
}
