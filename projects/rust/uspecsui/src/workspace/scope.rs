//! The Scope of a project, the patterns that select its files, and its folders and its files, listed and read as it selects them.

use globset::Glob;
use ignore::overrides::{Override, OverrideBuilder};
use ignore::{Match, WalkBuilder};

use super::*;

/// The patterns of `## Scope` of a project, in the syntax of `.gitignore`, matched by the overrides of `ignore`, the crate of ripgrep,
/// so that the tree and the search take the same files: a pattern selects, `!` leaves out, the last that matches decides, a pattern
/// that matches a folder holding all under it; with no pattern that selects, the whole root, less what `!` leaves out.
#[derive(Clone, Debug)]
pub struct Scope {
    /// The root of the project, which the paths matched are from.
    pub root: PathBuf,
    /// The patterns, as written, those that `ignore` takes.
    pub lines: Vec<String>,
    overrides: Override,
    selecting: bool,
}

impl PartialEq for Scope {
    fn eq(&self, other: &Scope) -> bool {
        self.root == other.root && self.lines == other.lines
    }
}

impl Default for Scope {
    fn default() -> Scope {
        Scope { root: PathBuf::new(), lines: Vec::new(), overrides: Override::empty(), selecting: false }
    }
}

/// The names that a build or a tool makes, left out of a project unless a pattern selects them.
const MADE: [&str; 4] = [".git", "target", "node_modules", "dist"];

impl Scope {
    pub fn new(root: &Path, lines: &[String]) -> Scope {
        let mut builder = OverrideBuilder::new(root);
        let mut kept = Vec::new();
        for line in lines {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (bang, rest) = line.strip_prefix('!').map_or(("", line), |rest| ("!", rest));
            let body = rest.trim_end_matches('/');
            if body.trim_start_matches('/').is_empty() {
                continue;
            }
            // What is under a folder that a pattern matches, as Git takes it: `ignore` matches the path alone, and a walk need not
            // pass the folder, e.g. a listing of a folder under it
            let under = match (body.ends_with("/**"), body.contains('/')) {
                (true, _) => None,
                (false, true) => Some(format!("{bang}{body}/**")),
                (false, false) => Some(format!("{bang}**/{body}/**")),
            };
            if builder.add(line).is_ok() && under.is_none_or(|under| builder.add(&under).is_ok()) {
                kept.push(line.to_string());
            }
        }
        let overrides = builder.build().unwrap_or_else(|error| {
            tracing::warn!("the scope of {} is not read: {error}", root.display());
            Override::empty()
        });
        let selecting = kept.iter().any(|line| !line.starts_with('!'));
        Scope { root: root.to_path_buf(), lines: kept, overrides, selecting }
    }

    /// Whether a path from the root, with `/`, a folder or a file, is in the scope.
    pub fn holds(&self, path: &str, dir: bool) -> bool {
        match self.overrides.matched(path, dir) {
            Match::Whitelist(_) => true,
            Match::Ignore(_) => false,
            Match::None => !self.selecting,
        }
    }

    /// Whether a folder from the root leads to what a pattern selects under it, such as `projects` to `/projects/uspecs/`: a pattern
    /// with no `/` but at its end matches at any depth, and an anchored one whose first parts match those of the folder.
    fn leads(&self, dir: &str) -> bool {
        let parts: Vec<&str> = dir.split('/').collect();
        self.lines.iter().filter(|line| !line.starts_with('!')).any(|line| {
            let body = line.trim_end_matches('/');
            if !body.contains('/') {
                return true;
            }
            let globs: Vec<&str> = body.trim_start_matches('/').split('/').collect();
            for (at, part) in parts.iter().enumerate() {
                match globs.get(at) {
                    Some(&"**") => return true,
                    Some(glob) if Glob::new(glob).is_ok_and(|glob| glob.compile_matcher().is_match(part)) => {}
                    _ => return false,
                }
            }
            globs.len() > parts.len()
        })
    }

    /// Whether a folder or a file of the project, by its path from the root, shows in the tree and is searched: what the scope holds,
    /// or a folder that leads to it; a name with a dot first, or one that a build makes, only when a pattern selects it.
    pub fn admits(&self, path: &str, dir: bool) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        let shown = self.holds(path, dir) || (dir && self.selecting && self.leads(path));
        let hidden = name == ".git" || ((name.starts_with('.') || MADE.contains(&name)) && !(self.selecting && shown));
        shown && !hidden
    }

    /// A walk of the project from a folder of it, as ripgrep walks: what Git ignores left out, then what the scope does not admit, a
    /// folder it does not admit not entered.
    pub fn walker(&self, start: &Path) -> WalkBuilder {
        let mut builder = WalkBuilder::new(start);
        // Not by the overrides of the walk, which take what they select even when Git ignores it
        builder.hidden(false).follow_links(true);
        let scope = self.clone();
        builder.filter_entry(move |entry| {
            if entry.depth() == 0 {
                return true;
            }
            let Ok(path) = entry.path().strip_prefix(&scope.root) else { return false };
            scope.admits(&slashed(path), is_dir(entry.path(), entry.file_type()))
        });
        builder
    }
}

/// A path with `/` between its parts.
pub fn slashed(path: &Path) -> String {
    path.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

/// Whether an entry is a folder, or a link to one.
fn is_dir(path: &Path, kind: Option<std::fs::FileType>) -> bool {
    kind.is_some_and(|kind| kind.is_dir() || (kind.is_symlink() && path.is_dir()))
}

/// The patterns of `## Scope`, the lines of its fenced block.
pub(super) fn scope_lines(doc: &Doc) -> Vec<String> {
    let Some(section) = doc.section("Scope") else { return Vec::new() };
    let mut fenced = false;
    let mut found = Vec::new();
    for line in &section.lines {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if fenced {
            found.push(line.clone());
        }
    }
    found
}

/// A folder or a file of a project: its name, and its size, a file's.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    pub size: u64,
}

/// A path from a root with `/`, as a path of the system, a part at a time, so that it compares with what the system gives.
pub fn join(root: &Path, path: &str) -> PathBuf {
    let mut full = root.to_path_buf();
    for part in path.split('/').filter(|part| !part.is_empty() && *part != ".") {
        full.push(part);
    }
    full
}

/// The folders, then the files, of a folder of a project, `dir` from its root, those that its scope admits and Git does not ignore,
/// as the walk of the search takes them.
pub fn list_dir(scope: &Scope, dir: &str) -> std::io::Result<Vec<Entry>> {
    let start = join(&scope.root, dir);
    std::fs::read_dir(&start)?;
    let mut found = Vec::new();
    for entry in scope.walker(&start).max_depth(Some(1)).build().flatten() {
        if entry.depth() == 0 {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let dir = is_dir(entry.path(), entry.file_type());
        let size = if dir { 0 } else { entry.metadata().map_or(0, |meta| meta.len()) };
        found.push(Entry { name, dir, size });
    }
    found.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(found)
}

/// A file of a project as its page shows it: its size, and its text, its first megabyte at most, or none when it is not text.
#[derive(Clone, Debug, PartialEq)]
pub struct FileText {
    pub size: u64,
    pub text: Option<String>,
    pub cut: bool,
}

/// What a page shows of a file at most.
pub const SHOWN: usize = 1024 * 1024;

pub fn read_file(path: &Path) -> std::io::Result<FileText> {
    use std::io::Read;
    let size = std::fs::metadata(path)?.len();
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.take(SHOWN as u64).read_to_end(&mut bytes)?;
    let cut = size > SHOWN as u64;
    if bytes.iter().take(8192).any(|&byte| byte == 0) {
        return Ok(FileText { size, text: None, cut });
    }
    // A character that the megabyte cuts in two is dropped
    let text = match String::from_utf8(bytes) {
        Ok(text) => Some(text),
        Err(error) => {
            let valid = error.utf8_error().valid_up_to();
            let bytes = error.into_bytes();
            if cut && bytes.len() - valid < 4 { Some(String::from_utf8_lossy(&bytes[..valid]).into_owned()) } else { None }
        }
    };
    Ok(FileText { size, text, cut })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_patterns() {
        let lines = |lines: &[&str]| lines.iter().map(|line| line.to_string()).collect::<Vec<_>>();
        let scope = Scope::new(Path::new("."), &lines(&["/.claude/", "/projects/uspecs/", "!tools/", "*.log", "# a comment"]));
        assert_eq!(scope.lines.len(), 4);
        assert!(scope.holds(".claude/skills/a.md", false));
        assert!(scope.holds("projects/uspecs/tests", true));
        assert!(!scope.holds("projects/other", true));
        assert!(!scope.holds("projects/uspecs/tools/gen.go", false));
        assert!(scope.leads("projects"));
        assert!(scope.admits("projects", true));
        assert!(scope.admits(".claude", true));
        assert!(scope.holds("deep/x.log", false));
        let leave = Scope::new(Path::new("."), &lines(&["!tools/"]));
        assert!(leave.holds("cmd/server/main.go", false));
        assert!(!leave.holds("tools", true));
        assert!(!leave.holds("tools/gen.go", false));
        assert!(!leave.admits(".hidden", true));
        assert!(!leave.admits("target", true));
        let globs = Scope::new(Path::new("."), &lines(&["/src/*/x/", "src/**/*.rs"]));
        assert!(globs.holds("src/app/mod.rs", false));
        assert!(!globs.holds("lib/mod.rs", false));
        assert!(globs.leads("src/app"));
        assert!(Scope::new(Path::new("."), &lines(&["/src/*/x/"])).leads("src/app"));
        assert!(!Scope::new(Path::new("."), &lines(&["/src/*/x/"])).leads("lib"));
    }

    #[test]
    fn a_folder_listed_by_its_scope() {
        let root = std::env::temp_dir().join(format!("uspecsui-list-{}", std::process::id()));
        for dir in ["src", "tools", ".hidden", "target"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(root.join("Cargo.toml"), "x").unwrap();
        std::fs::write(root.join("src").join("main.rs"), "x").unwrap();
        let leave = Scope::new(&root, &["!tools/".to_string()]);
        let names: Vec<String> = list_dir(&leave, "").unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["src", "Cargo.toml"]);
        let names: Vec<String> = list_dir(&leave, "src").unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["main.rs"]);
        let only = Scope::new(&root, &["/src/".to_string()]);
        let names: Vec<String> = list_dir(&only, "").unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["src"]);
        let names: Vec<String> = list_dir(&only, "src").unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["main.rs"]);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
