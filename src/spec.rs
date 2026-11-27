//! Reads a specification from its folder, with no UI: its Markdown files by folder, each with its first heading.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct Spec {
    pub root: PathBuf,
    pub folders: Vec<Folder>,
}

pub struct Folder {
    /// The path relative to the root, with `/`; empty for the root itself.
    pub path: String,
    pub files: Vec<File>,
}

pub struct File {
    pub name: String,
    /// The text of the first `# ` heading outside a code block.
    pub title: Option<String>,
}

impl Spec {
    pub fn file_count(&self) -> usize {
        self.folders.iter().map(|f| f.files.len()).sum()
    }
}

/// Reads the folders under `root`, skipping those whose name starts with a dot, such as `.git`; files that start with a dot, such as `.overview.md`, are read.
pub fn read(root: &Path) -> io::Result<Spec> {
    let mut folders = Vec::new();
    walk(root, root, &mut folders)?;
    folders.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Spec { root: root.to_path_buf(), folders })
}

fn walk(root: &Path, dir: &Path, folders: &mut Vec<Folder>) -> io::Result<()> {
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            if !name.starts_with('.') {
                dirs.push(entry.path());
            }
        } else if kind.is_file() && name.ends_with(".md") {
            files.push(File { title: first_heading(&entry.path()), name });
        }
    }
    if !files.is_empty() {
        files.sort_by(|a, b| a.name.cmp(&b.name));
        folders.push(Folder { path: relative(root, dir), files });
    }
    for dir in dirs {
        walk(root, &dir, folders)?;
    }
    Ok(())
}

fn first_heading(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        } else if !in_code && let Some(title) = line.strip_prefix("# ") {
            return Some(title.trim().to_string());
        }
    }
    None
}

fn relative(root: &Path, dir: &Path) -> String {
    let rel = dir.strip_prefix(root).unwrap_or(dir);
    let parts: Vec<_> = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect();
    parts.join("/")
}
