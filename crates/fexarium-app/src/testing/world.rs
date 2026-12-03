//! The pretend machine the fakes read and write.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use fexarium_domain::ports::{CheckOutput, Redirect, Running, ShortcutSpec};
use fexarium_domain::user_path::PathValue;

/// What is at a path of the pretend disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    File(Vec<u8>),
    Dir,
    Junction(PathBuf),
}

#[derive(Default)]
pub struct World {
    pub tree: BTreeMap<PathBuf, Node>,
    pub shortcuts: BTreeMap<PathBuf, ShortcutSpec>,
    pub recycled: Vec<PathBuf>,
    pub path: Option<PathValue>,
    pub announced: u32,

    pub redirects: BTreeMap<String, Redirect>,
    pub pages: BTreeMap<String, Vec<u8>>,
    /// Without a network every request fails.
    pub offline: bool,
    pub requests: Vec<String>,
    /// What each zip holds, by the bytes of the zip.
    pub zips: BTreeMap<Vec<u8>, Vec<(String, Vec<u8>)>>,

    pub running: Vec<Running>,
    /// Processes that stay open when asked to close.
    pub stubborn: BTreeSet<u32>,
    pub closed: Vec<u32>,
    /// What every check answers; without it, the line of the manifest in its folder.
    pub check_answer: Option<CheckOutput>,
    pub checked: Vec<PathBuf>,

    pub os_build: u32,
    pub locale: String,
    pub elevated: bool,
    pub now_unix: u64,
    pub locked: bool,
    pub warnings: Vec<String>,

    /// Every change asked of the machine, in order.
    pub changes: Vec<String>,
    /// Fail the change with this name (empty: any) when the count reaches zero.
    pub fault: Option<(String, usize)>,
    /// Files that cannot be removed.
    pub stuck: BTreeSet<PathBuf>,
}

impl World {
    /// Records a change and fails it when the test asked for that.
    pub fn change(&mut self, name: &str, path: &Path) -> Result<(), String> {
        self.changes.push(format!("{name} {}", path.display()));
        if let Some((wanted, left)) = &mut self.fault {
            if wanted.is_empty() || wanted == name {
                *left -= 1;
                if *left == 0 {
                    self.fault = None;
                    return Err(format!("fallo provocado en {name}"));
                }
            }
        }
        Ok(())
    }

    /// The path with every junction on the way followed; the last part too when
    /// `follow_last`.
    pub fn resolve(&self, path: &Path, follow_last: bool) -> PathBuf {
        let mut done = PathBuf::new();
        let mut parts = path.components().peekable();
        while let Some(part) = parts.next() {
            done.push(part);
            if parts.peek().is_none() && !follow_last {
                break;
            }
            if let Some(Node::Junction(target)) = self.tree.get(&done) {
                done = target.clone();
            }
        }
        done
    }

    pub fn node(&self, path: &Path) -> Option<&Node> {
        self.tree.get(&self.resolve(path, false))
    }

    pub fn make_dirs(&mut self, path: &Path) {
        let path = self.resolve(path, true);
        for folder in path.ancestors() {
            if !folder.as_os_str().is_empty() {
                self.tree.entry(folder.to_path_buf()).or_insert(Node::Dir);
            }
        }
    }

    pub fn put_file(&mut self, path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent() {
            self.make_dirs(parent);
        }
        let path = self.resolve(path, true);
        self.tree.insert(path, Node::File(bytes.to_vec()));
    }

    pub fn file(&self, path: &Path) -> Option<&[u8]> {
        match self.tree.get(&self.resolve(path, true))? {
            Node::File(bytes) => Some(bytes),
            _ => None,
        }
    }
}

/// The handle every fake keeps.
pub type Shared = Rc<RefCell<World>>;
