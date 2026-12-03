//! The services built on the fakes, with a machine that has had `self install`.

use std::path::PathBuf;

use fexarium_domain::layout::{Layout, Places};
use fexarium_domain::release::urls;
use fexarium_domain::user_path::PathValue;

use super::publish::catalog_page;
use super::*;
use crate::services::{Host, Ports, Services};

pub struct Rig {
    pub services: Services,
    pub world: Shared,
}

pub fn places() -> Places {
    let base = PathBuf::from("T");
    Places {
        root: base.join("root"),
        start_menu: base.join("start"),
        temp: base.join("temp"),
        portable_root: None,
    }
}

impl Rig {
    pub fn new() -> Self {
        let layout = Layout::new(places());
        let exe_dir = PathBuf::from("T").join("exe");
        let world = Shared::default();
        {
            let mut w = world.borrow_mut();
            for folder in [
                layout.bin(),
                layout.apps(),
                layout.downloads(),
                layout.temp().into(),
            ] {
                w.make_dirs(&folder);
            }
            w.make_dirs(&PathBuf::from("T").join("start"));
            w.put_file(&exe_dir.join("fexarium-shim.exe"), b"shim");
            w.path = Some(PathValue {
                expand: true,
                text: format!("a;{}", layout.path_entry_text()),
            });
            w.os_build = 26200;
            w.pages.insert(urls::catalog(), catalog_page());
            w.now_unix = 1_000_000;
        }
        let ports = Ports {
            web: Box::new(FakeWeb(world.clone())),
            files: Box::new(FakeFiles {
                world: world.clone(),
                layout: layout.clone(),
            }),
            links: Box::new(FakeLinks(world.clone())),
            user_path: Box::new(FakeUserPath(world.clone())),
            programs: Box::new(FakePrograms(world.clone())),
            machine: Box::new(FakeMachine(world.clone())),
            clock: Box::new(FakeClock::ticking(1, world.clone())),
            notices: Box::new(FakeNotices(world.clone())),
        };
        let host = Host { exe_dir, pid: 1 };
        Self {
            services: Services {
                ports,
                layout,
                host,
            },
            world,
        }
    }

    pub fn layout(&self) -> &fexarium_domain::layout::Layout {
        &self.services.layout
    }
}
