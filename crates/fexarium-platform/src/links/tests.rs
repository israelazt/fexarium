//! Real junctions and shortcuts, in a folder whose name has a space and an accent.

use std::fs;

use super::*;
use crate::scratch::Scratch;

#[test]
fn a_junction_points_moves_and_reads_back() {
    let scratch = Scratch::new("junction");
    let (one, two) = (scratch.0.join("v 1"), scratch.0.join("v ñ 2"));
    for (folder, text) in [(&one, "1"), (&two, "2")] {
        fs::create_dir(folder).unwrap();
        fs::write(folder.join("n"), text).unwrap();
    }
    let link = scratch.0.join("app").join("current");
    let links = WindowsLinks;
    assert_eq!(links.junction_target(&link).unwrap(), None);
    links.point_junction(&link, &one).unwrap();
    assert_eq!(fs::read_to_string(link.join("n")).unwrap(), "1");
    links.point_junction(&link, &two).unwrap();
    assert_eq!(links.junction_target(&link).unwrap(), Some(two.clone()));
    assert_eq!(fs::read_to_string(link.join("n")).unwrap(), "2");
    links.remove_junction(&link).unwrap();
    links.remove_junction(&link).unwrap();
    assert!(!link.exists());
    assert!(one.join("n").exists() && two.join("n").exists());
}

#[test]
fn a_real_folder_is_never_taken_for_a_junction() {
    let scratch = Scratch::new("folder");
    let (target, real) = (scratch.0.join("target"), scratch.0.join("real"));
    fs::create_dir(&target).unwrap();
    fs::create_dir(&real).unwrap();
    assert!(WindowsLinks.remove_junction(&real).is_err());
    assert!(WindowsLinks.point_junction(&real, &target).is_err());
    assert!(real.is_dir() && !scratch.0.join("real.new").exists());
}

#[test]
fn a_shortcut_reads_back_its_target() {
    let scratch = Scratch::new("shortcut");
    let target = scratch.0.join("programa ñ.exe");
    fs::write(&target, "x").unwrap();
    let lnk = scratch
        .0
        .join("start")
        .join("Fexarium")
        .join("Prueba ñ.lnk");
    let spec = ShortcutSpec {
        target: target.clone(),
        workdir: scratch.0.clone(),
        description: "Una prueba".into(),
    };
    assert_eq!(WindowsLinks.shortcut_target(&lnk).unwrap(), None);
    WindowsLinks.write_shortcut(&lnk, &spec).unwrap();
    assert_eq!(WindowsLinks.shortcut_target(&lnk).unwrap(), Some(target));
    WindowsLinks.remove_shortcut(&lnk).unwrap();
    assert!(!lnk.exists());
}
