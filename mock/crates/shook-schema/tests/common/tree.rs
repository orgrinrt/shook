//! A tree of files under a fresh directory `mktemp -d` makes, removed when
//! the tree is dropped.

use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Tree {
    root: PathBuf,
}

impl Tree {
    /// A fresh, empty directory.
    pub fn new() -> Tree {
        let out = Command::new("mktemp")
            .arg("-d")
            .output()
            .expect("mktemp runs");
        assert!(out.status.success(), "mktemp -d makes a directory");
        let root = String::from_utf8(out.stdout).expect("a path that is text");
        Tree {
            root: PathBuf::from(root.trim_end()),
        }
    }

    /// The file `rel` written with `text`, its directories made.
    pub fn write(&self, rel: &str, text: &str) -> &Tree {
        let path = self.root.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("the directories are made");
        }
        std::fs::write(&path, text).expect("the file is written");
        self
    }

    /// The tree's directory.
    pub fn dir(&self) -> &Path {
        &self.root
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
