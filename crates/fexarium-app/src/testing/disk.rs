//! The fakes of the files, the zips, the junctions and the shortcuts.

use std::path::{Path, PathBuf};

use fexarium_domain::layout::Layout;
use fexarium_domain::names;
use fexarium_domain::ports::{Files, Links, LockGuard, ShortcutSpec};

use super::world::{Node, Shared, World};

pub struct FakeFiles {
    pub world: Shared,
    pub layout: Layout,
}

struct Held(Shared);

impl LockGuard for Held {}

impl Drop for Held {
    fn drop(&mut self) {
        self.0.borrow_mut().locked = false;
    }
}

/// Moves a node and everything below it.
fn move_tree(world: &mut World, from: &Path, to: &Path) {
    let moved: Vec<PathBuf> = world
        .tree
        .keys()
        .filter(|p| p.starts_with(from))
        .cloned()
        .collect();
    for path in moved {
        if let Some(node) = world.tree.remove(&path) {
            let rest = path.strip_prefix(from).unwrap_or(Path::new(""));
            let new = if rest.as_os_str().is_empty() {
                to.to_path_buf()
            } else {
                to.join(rest)
            };
            world.tree.insert(new, node);
        }
    }
}

fn remove_tree(world: &mut World, path: &Path) {
    world.tree.retain(|p, _| !p.starts_with(path));
    world.shortcuts.retain(|p, _| !p.starts_with(path));
}

impl FakeFiles {
    fn copy_bytes(&self, name: &str, from: &Path, to: &Path) -> Result<(), String> {
        let mut world = self.world.borrow_mut();
        world.change(name, to)?;
        let bytes = world
            .file(from)
            .ok_or_else(|| format!("no está {}", from.display()))?
            .to_vec();
        let parent = to.parent().ok_or("sin carpeta")?;
        if world.node(&world.resolve(parent, true)).is_none() {
            return Err(format!("no está la carpeta de {}", to.display()));
        }
        world.put_file(to, &bytes);
        Ok(())
    }
}

impl Files for FakeFiles {
    fn read_text(&self, path: &Path) -> Result<Option<String>, String> {
        let world = self.world.borrow();
        Ok(world
            .file(path)
            .map(|b| String::from_utf8_lossy(b).into_owned()))
    }

    fn read_head(&self, path: &Path, max: usize) -> Result<Vec<u8>, String> {
        let world = self.world.borrow();
        let bytes = world
            .file(path)
            .ok_or_else(|| format!("no está {}", path.display()))?;
        Ok(bytes[..bytes.len().min(max)].to_vec())
    }

    fn write_atomic(&self, path: &Path, text: &str) -> Result<(), String> {
        let mut world = self.world.borrow_mut();
        world.change("write_atomic", path)?;
        world.put_file(path, text.as_bytes());
        Ok(())
    }

    fn exists(&self, path: &Path) -> bool {
        let world = self.world.borrow();
        world.node(path).is_some()
    }

    fn list(&self, dir: &Path) -> Result<Vec<String>, String> {
        let world = self.world.borrow();
        let dir = world.resolve(dir, true);
        Ok(world
            .tree
            .keys()
            .filter(|p| p.parent() == Some(dir.as_path()))
            .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .collect())
    }

    fn create_dir(&self, path: &Path) -> Result<(), String> {
        let mut world = self.world.borrow_mut();
        if world.node(path).is_none() {
            world.change("create_dir", path)?;
            world.make_dirs(path);
        }
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), String> {
        let mut world = self.world.borrow_mut();
        world.change("rename", to)?;
        let (from, to) = (world.resolve(from, false), world.resolve(to, false));
        if world.tree.contains_key(&to) || !world.tree.contains_key(&from) {
            return Err(format!("no se puede mover a {}", to.display()));
        }
        move_tree(&mut world, &from, &to);
        Ok(())
    }

    fn copy(&self, from: &Path, to: &Path) -> Result<(), String> {
        self.copy_bytes("copy", from, to)
    }

    fn replace_in_use(&self, from: &Path, to: &Path) -> Result<(), String> {
        self.copy_bytes("replace_in_use", from, to)
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        let mut world = self.world.borrow_mut();
        let real = world.resolve(path, false);
        if !world.tree.contains_key(&real) {
            return Ok(());
        }
        world.change("remove", path)?;
        if !self.layout.is_inside(path) || matches!(world.tree.get(&real), Some(Node::Junction(_)))
        {
            return Err(format!("me niego a borrar {}", path.display()));
        }
        if world.stuck.iter().any(|s| s.starts_with(&real)) {
            return Err(format!("{} está en uso", path.display()));
        }
        remove_tree(&mut world, &real);
        Ok(())
    }

    fn extract_zip(&self, zip: &Path, dest: &Path) -> Result<Vec<String>, String> {
        let mut world = self.world.borrow_mut();
        world.change("extract_zip", dest)?;
        let bytes = world.file(zip).ok_or("no está el zip")?.to_vec();
        let entries = world.zips.get(&bytes).ok_or("no es un zip")?.clone();
        if entries.iter().any(|(n, _)| !names::zip_entry_is_safe(n)) {
            return Err("nombre peligroso en el zip".into());
        }
        let mut written = Vec::new();
        for (name, content) in entries {
            let target = name
                .split('/')
                .fold(dest.to_path_buf(), |p, part| p.join(part));
            world.put_file(&target, &content);
            written.push(name);
        }
        Ok(written)
    }

    fn recycle(&self, path: &Path) -> Result<(), String> {
        let mut world = self.world.borrow_mut();
        world.change("recycle", path)?;
        let real = world.resolve(path, false);
        remove_tree(&mut world, &real);
        world.recycled.push(path.to_path_buf());
        Ok(())
    }

    fn lock(&self) -> Result<Box<dyn LockGuard>, String> {
        let mut world = self.world.borrow_mut();
        if world.locked {
            return Err("otra orden de fexarium está en marcha".into());
        }
        world.locked = true;
        Ok(Box::new(Held(self.world.clone())))
    }
}

pub struct FakeLinks(pub Shared);

impl Links for FakeLinks {
    fn point_junction(&self, link: &Path, target: &Path) -> Result<(), String> {
        let mut world = self.0.borrow_mut();
        world.change("point_junction", link)?;
        if world.node(target).is_none() {
            return Err(format!("no está {}", target.display()));
        }
        if let Some(parent) = link.parent() {
            world.make_dirs(parent);
        }
        match world.tree.get(link) {
            None | Some(Node::Junction(_)) => {
                let node = Node::Junction(target.to_path_buf());
                world.tree.insert(link.to_path_buf(), node);
                Ok(())
            }
            Some(_) => Err("ahí hay otra cosa".into()),
        }
    }

    fn junction_target(&self, link: &Path) -> Result<Option<PathBuf>, String> {
        Ok(match self.0.borrow().tree.get(link) {
            Some(Node::Junction(target)) => Some(target.clone()),
            _ => None,
        })
    }

    fn remove_junction(&self, link: &Path) -> Result<(), String> {
        let mut world = self.0.borrow_mut();
        match world.tree.get(link) {
            None => Ok(()),
            Some(Node::Junction(_)) => {
                world.change("remove_junction", link)?;
                world.tree.remove(link);
                Ok(())
            }
            Some(_) => Err("no es un enlace".into()),
        }
    }

    fn write_shortcut(&self, lnk: &Path, shortcut: &ShortcutSpec) -> Result<(), String> {
        let mut world = self.0.borrow_mut();
        world.change("write_shortcut", lnk)?;
        world.put_file(lnk, b"lnk");
        world.shortcuts.insert(lnk.to_path_buf(), shortcut.clone());
        Ok(())
    }

    fn shortcut_target(&self, lnk: &Path) -> Result<Option<PathBuf>, String> {
        Ok(self.0.borrow().shortcuts.get(lnk).map(|s| s.target.clone()))
    }

    fn remove_shortcut(&self, lnk: &Path) -> Result<(), String> {
        let mut world = self.0.borrow_mut();
        if world.tree.contains_key(lnk) {
            world.change("remove_shortcut", lnk)?;
            world.tree.remove(lnk);
            world.shortcuts.remove(lnk);
        }
        Ok(())
    }
}
