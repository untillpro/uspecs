//! The search of the files of the projects of a specifications hub, what the Scope of each takes, with the crates of ripgrep: the folders and the
//! files of each listed by a walk of `ignore` on several threads, what Git ignores left out, and kept, so that Names matches their names
//! in memory; their text searched by `grep-searcher` and `grep-regex`, case-insensitive and literal, on several threads, a search
//! cancelled by the next, its results sent in batches as they are found.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use grep_regex::RegexMatcherBuilder;
use grep_searcher::sinks::Lossy;
use grep_searcher::{BinaryDetection, SearcherBuilder};
use ignore::WalkState;

use crate::workspace::{self as ws, Scope, Workspace};

/// The search running, each one a number of its own; a search stops once another has begun.
pub static GENERATION: AtomicU64 = AtomicU64::new(0);

/// The names that match, at most, and the lines that match, in all and in a file.
pub const NAMES: usize = 1000;
pub const LINES: usize = 5000;
pub const PER_FILE: usize = 100;

/// How often the lines found are sent, as a batch.
const BATCH: Duration = Duration::from_millis(50);

/// What a line that matches shows at most, in characters.
const SHOWN: usize = 240;

/// The threads of a walk and of a search: one fewer than the cores, so that the window keeps one.
pub fn threads() -> usize {
    std::thread::available_parallelism().map_or(2, |cores| cores.get()).saturating_sub(1).max(1)
}

/// A folder or a file of a project, by its path from its root, with `/`.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub path: String,
    pub dir: bool,
}

impl Listed {
    fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
}

/// What the Scope of a project takes, its folders and its files, in the order of their paths.
#[derive(Clone, Debug, PartialEq)]
pub struct Files {
    pub project: String,
    pub scope: Arc<Scope>,
    pub entries: Vec<Listed>,
    known: HashSet<String>,
}

/// The folders and the files of every project; a project whose root is not there, as a repository not mounted, has none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileIndex {
    pub projects: Vec<Files>,
}

/// Lists what the Scope of each project takes, each project walked on several threads.
pub fn index(workspace: &Workspace) -> FileIndex {
    let started = Instant::now();
    let projects: Vec<Files> = workspace.projects.iter().filter(|project| project.matcher.root.is_dir()).map(|project| list(&project.name, &project.matcher)).collect();
    let count: usize = projects.iter().map(|files| files.entries.len()).sum();
    tracing::info!("listed {count} folders and files of {} projects in {:.0} ms", projects.len(), started.elapsed().as_secs_f64() * 1000.0);
    FileIndex { projects }
}

fn list(project: &str, scope: &Arc<Scope>) -> Files {
    let found: Mutex<Vec<Listed>> = Mutex::new(Vec::new());
    let root = scope.root.clone();
    scope.walker(&root).threads(threads()).build_parallel().run(|| {
        let found = &found;
        let root = &root;
        Box::new(move |entry| {
            let Ok(entry) = entry else { return WalkState::Continue };
            if entry.depth() == 0 {
                return WalkState::Continue;
            }
            let Ok(path) = entry.path().strip_prefix(root) else { return WalkState::Continue };
            let dir = entry.file_type().is_some_and(|kind| kind.is_dir() || (kind.is_symlink() && entry.path().is_dir()));
            if let Ok(mut found) = found.lock() {
                found.push(Listed { path: ws::slashed(path), dir });
            }
            WalkState::Continue
        })
    });
    let mut entries = found.into_inner().unwrap_or_default();
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    let known = entries.iter().map(|entry| entry.path.clone()).collect();
    Files { project: project.to_string(), scope: scope.clone(), entries, known }
}

impl FileIndex {
    /// The project that a full path is in, and its path from the root of the project.
    fn locate(&self, path: &Path) -> Option<(&Files, String)> {
        self.projects.iter().filter_map(|files| path.strip_prefix(&files.scope.root).ok().map(|rel| (files, ws::slashed(rel)))).max_by_key(|(files, _)| files.scope.root.as_os_str().len())
    }

    /// Whether paths that changed make the list stale: one listed is gone, or one that the scope admits came, in a folder listed.
    pub fn stale(&self, paths: &[PathBuf]) -> bool {
        paths.iter().any(|path| {
            let Some((files, rel)) = self.locate(path) else { return false };
            if rel.is_empty() {
                return false;
            }
            if files.known.contains(&rel) {
                return !path.exists();
            }
            let parent = rel.rsplit_once('/').map_or("", |(parent, _)| parent);
            path.exists() && (parent.is_empty() || files.known.contains(parent)) && files.scope.admits(&rel, path.is_dir())
        })
    }

    /// Whether paths that changed are files listed, whose text a search by contents finds again.
    pub fn touches(&self, paths: &[PathBuf]) -> bool {
        paths.iter().any(|path| self.locate(path).is_some_and(|(files, rel)| files.known.contains(&rel) && !path.is_dir()))
    }
}

/// A line of a file that matches: its number, from 1, and its text, trimmed, and cut around the match when long.
#[derive(Clone, Debug, PartialEq)]
pub struct LineHit {
    pub number: usize,
    pub text: String,
}

/// A folder or a file that matches, by its path from the root of its project, and, by contents, its lines that match.
#[derive(Clone, Debug, PartialEq)]
pub struct FileHit {
    pub path: String,
    pub dir: bool,
    pub lines: Vec<LineHit>,
}

/// What a search of the files found: the text searched, in lower case, the folders and the files that match by project, whether it is
/// done, and whether it stopped at its limit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileFound {
    pub text: String,
    pub generation: u64,
    pub projects: BTreeMap<String, Vec<FileHit>>,
    pub done: bool,
    pub capped: bool,
}

impl FileFound {
    pub fn new(text: &str, generation: u64) -> FileFound {
        FileFound { text: text.to_string(), generation, ..FileFound::default() }
    }

    pub fn files(&self) -> usize {
        self.projects.values().map(Vec::len).sum()
    }

    pub fn lines(&self) -> usize {
        self.projects.values().flatten().map(|hit| hit.lines.len()).sum()
    }

    pub fn of(&self, project: &str) -> &[FileHit] {
        self.projects.get(project).map_or(&[], Vec::as_slice)
    }

    /// Takes a batch, each file in the order of its path.
    pub fn take(&mut self, batch: Vec<(String, FileHit)>) {
        for (project, hit) in batch {
            let hits = self.projects.entry(project).or_default();
            let at = hits.partition_point(|one| one.path < hit.path);
            hits.insert(at, hit);
        }
    }
}

/// The folders and the files whose names hold a text, in lower case, with no regard to case; at most `NAMES`.
pub fn by_name(index: &FileIndex, text: &str) -> FileFound {
    let mut found = FileFound::new(text, 0);
    found.done = true;
    let mut count = 0;
    for files in &index.projects {
        for entry in &files.entries {
            if entry.name().to_lowercase().contains(text) {
                if count == NAMES {
                    found.capped = true;
                    return found;
                }
                count += 1;
                found.projects.entry(files.project.clone()).or_default().push(FileHit { path: entry.path.clone(), dir: entry.dir, lines: Vec::new() });
            }
        }
    }
    found
}

/// What a search by contents sends: the files found since the last batch, each with its project, and its end, whether it stopped at
/// its limit.
pub enum Batch {
    Hits(Vec<(String, FileHit)>),
    Done { capped: bool },
}

/// Searches the text of the files listed for a text, case-insensitive and literal, on several threads, sending what it finds in
/// batches; it stops, sending no end, once another search has begun, `generation` being no longer the one running.
pub fn by_contents(index: &FileIndex, text: &str, generation: u64, mut send: impl FnMut(Batch)) {
    let started = Instant::now();
    let Ok(matcher) = RegexMatcherBuilder::new().case_insensitive(true).fixed_strings(true).build(text) else { return };
    let files: Vec<(&str, &Path, &str)> =
        index.projects.iter().flat_map(|files| files.entries.iter().filter(|entry| !entry.dir).map(move |entry| (files.project.as_str(), files.scope.root.as_path(), entry.path.as_str()))).collect();
    let next = AtomicUsize::new(0);
    let total = AtomicUsize::new(0);
    let capped = AtomicBool::new(false);
    let running = AtomicUsize::new(threads());
    let pending: Mutex<Vec<(String, FileHit)>> = Mutex::new(Vec::new());
    let cancelled = || GENERATION.load(Ordering::Relaxed) != generation;
    std::thread::scope(|scope| {
        for _ in 0..threads() {
            let matcher = matcher.clone();
            let (next, total, capped, running, pending, files) = (&next, &total, &capped, &running, &pending, &files);
            scope.spawn(move || {
                let mut searcher = SearcherBuilder::new().binary_detection(BinaryDetection::quit(0)).line_number(true).build();
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some((project, root, path)) = files.get(at) else { break };
                    if cancelled() || capped.load(Ordering::Relaxed) {
                        break;
                    }
                    let mut lines: Vec<LineHit> = Vec::new();
                    let full = ws::join(root, path);
                    let _ = searcher.search_path(
                        &matcher,
                        &full,
                        Lossy(|number, line| {
                            if total.fetch_add(1, Ordering::Relaxed) >= LINES {
                                capped.store(true, Ordering::Relaxed);
                                return Ok(false);
                            }
                            lines.push(LineHit { number: number as usize, text: excerpt(line, text) });
                            Ok(lines.len() < PER_FILE && !cancelled())
                        }),
                    );
                    if !lines.is_empty()
                        && let Ok(mut pending) = pending.lock()
                    {
                        pending.push((project.to_string(), FileHit { path: path.to_string(), dir: false, lines }));
                    }
                }
                running.fetch_sub(1, Ordering::Relaxed);
            });
        }
        // The batches, every 50 ms, from this thread, while the others search
        loop {
            let finished = running.load(Ordering::Relaxed) == 0;
            let batch = pending.lock().map(|mut pending| std::mem::take(&mut *pending)).unwrap_or_default();
            if cancelled() {
                return;
            }
            if !batch.is_empty() {
                send(Batch::Hits(batch));
            }
            if finished {
                break;
            }
            std::thread::sleep(BATCH);
        }
        let capped = capped.load(Ordering::Relaxed);
        tracing::info!("searched {} files for {text:?} in {:.0} ms", files.len(), started.elapsed().as_secs_f64() * 1000.0);
        send(Batch::Done { capped });
    });
}

/// A line that matches, trimmed, and, when long, cut around its first match.
fn excerpt(line: &str, text: &str) -> String {
    let line = line.trim();
    if line.chars().count() <= SHOWN {
        return line.to_string();
    }
    let lower = line.to_lowercase();
    let at = lower.find(&text.to_lowercase()).filter(|_| lower.len() == line.len()).unwrap_or(0);
    let mut start = at.saturating_sub(60);
    while !line.is_char_boundary(start) {
        start -= 1;
    }
    let shown: String = line[start..].chars().take(SHOWN).collect();
    if start > 0 { format!("…{shown}") } else { shown }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_contents() {
        let root = std::env::temp_dir().join(format!("uspecsui-search-{}", std::process::id()));
        std::fs::create_dir_all(root.join("src").join("app")).unwrap();
        std::fs::create_dir_all(root.join("tools")).unwrap();
        std::fs::write(root.join("src").join("app").join("Tree.rs"), "fn tree() {}\n// the TREE again\n").unwrap();
        std::fs::write(root.join("src").join("main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(root.join("tools").join("tree.rs"), "tree\n").unwrap();
        let scope = Arc::new(Scope::new(&root, &["!tools/".to_string()]));
        let index = FileIndex { projects: vec![list("p", &scope)] };
        let paths: Vec<&str> = index.projects[0].entries.iter().map(|entry| entry.path.as_str()).collect();
        assert_eq!(paths, ["src", "src/app", "src/app/Tree.rs", "src/main.rs"]);
        let names = by_name(&index, "tree");
        assert_eq!(names.of("p").iter().map(|hit| hit.path.as_str()).collect::<Vec<_>>(), ["src/app/Tree.rs"]);
        let generation = GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
        let mut found = FileFound::new("tree", generation);
        by_contents(&index, "tree", generation, |batch| match batch {
            Batch::Hits(hits) => found.take(hits),
            Batch::Done { capped } => {
                found.done = true;
                found.capped = capped;
            }
        });
        assert!(found.done);
        assert_eq!(found.of("p").len(), 1);
        assert_eq!(found.of("p")[0].lines.iter().map(|line| line.number).collect::<Vec<_>>(), [1, 2]);
        assert!(!index.stale(&[root.join("src").join("gone.rs")]));
        std::fs::write(root.join("src").join("new.rs"), "x").unwrap();
        assert!(index.stale(&[root.join("src").join("new.rs")]));
        assert!(!index.stale(&[root.join("tools").join("new.rs")]));
        assert!(index.touches(&[root.join("src").join("main.rs")]));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn long_lines_cut_around_the_match() {
        let line = format!("{}needle{}", "a".repeat(400), "b".repeat(400));
        let shown = excerpt(&line, "NEEDLE");
        assert!(shown.starts_with('…'));
        assert!(shown.contains("needle"));
        assert!(shown.chars().count() <= SHOWN + 1);
    }
}
