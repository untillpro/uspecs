//! The Scope of a project as the checks read it, the patterns of `.gitignore`, and what git lists: the files of a folder, and the hubs of a
//! repository.

use std::process::Command;

use super::*;

pattern!(GLOB, r"[*?\[]");

/// Whether a path is a pattern, not a name.
pub(super) fn is_glob(path: &str) -> bool {
    GLOB.is_match(path)
}

/// A pattern, without its `!`, as a regex over paths relative to the root, and whether it matches folders only.
pub(super) fn pattern_regex(pattern: &str) -> (Regex, bool) {
    let folder_only = pattern.ends_with('/');
    let body = pattern.trim_end_matches('/');
    let anchored = body.contains('/');
    let mut rest = body.trim_start_matches('/');
    let mut out = String::from(if anchored { "^(?:" } else { "^(?:(?:.*/)?" });
    while let Some(next) = rest.chars().next() {
        let (text, length) = if rest.starts_with("**/") {
            ("(?:.*/)?".to_string(), 3)
        } else if rest.starts_with("**") {
            (".*".to_string(), 2)
        } else if next == '*' {
            ("[^/]*".to_string(), 1)
        } else if next == '?' {
            ("[^/]".to_string(), 1)
        } else {
            (regex::escape(&next.to_string()), next.len_utf8())
        };
        out.push_str(&text);
        rest = &rest[length..];
    }
    out.push_str(")$");
    (re(&out), folder_only)
}

struct Pattern {
    negated: bool,
    regex: Regex,
    folder_only: bool,
}

/// A pattern selects, `!` leaves out, the last that matches decides; with no pattern that selects, the whole root, less those left out.
#[derive(Default)]
pub(super) struct Scope(Vec<Pattern>);

impl Scope {
    pub(super) fn parse<'a>(lines: impl IntoIterator<Item = &'a str>) -> Scope {
        let lines = lines.into_iter().map(str::trim).filter(|text| !text.is_empty() && !text.starts_with('#'));
        let patterns = lines.map(|text| {
            let (regex, folder_only) = pattern_regex(text.strip_prefix('!').unwrap_or(text));
            Pattern { negated: text.starts_with('!'), regex, folder_only }
        });
        Scope(patterns.collect())
    }

    /// Whether a path relative to the root, a file or a folder, is in the scope.
    pub(super) fn holds(&self, rel: &str, is_dir: bool) -> bool {
        let rel = rel.trim_matches('/');
        if rel.is_empty() {
            return true;
        }
        let ends = rel.match_indices('/').map(|(at, _)| (&rel[..at], true)).chain(std::iter::once((rel, is_dir)));
        let prefixes: Vec<(&str, bool)> = ends.collect();
        let mut inside = self.0.iter().all(|pattern| pattern.negated);
        for pattern in &self.0 {
            if prefixes.iter().any(|(prefix, folder)| (*folder || !pattern.folder_only) && pattern.regex.is_match(prefix)) {
                inside = !pattern.negated;
            }
        }
        inside
    }
}

/// Whether a pattern names something under a folder, a part of it at a time, `**` any folders.
pub(super) fn names_something(folder: &Path, pattern: &str) -> bool {
    let (part, rest) = pattern.split_once('/').map_or((pattern, None), |(part, rest)| (part, Some(rest)));
    let further = |path: &Path| rest.is_none_or(|rest| names_something(path, rest));
    if part == "**" {
        return further(folder) || entries(folder).iter().any(|path| path.is_dir() && names_something(path, pattern));
    }
    if !is_glob(part) {
        let path = folder.join(part);
        return path.exists() && further(&path);
    }
    let mut regex = String::from("^");
    let mut rest_of = part;
    while let Some(next) = rest_of.chars().next() {
        let set = rest_of[1.min(rest_of.len())..].find(']').filter(|_| next == '[').map(|at| &rest_of[1..=at]);
        let (text, length) = match (next, set) {
            ('*', _) => (".*".to_string(), 1),
            ('?', _) => (".".to_string(), 1),
            (_, Some(set)) => (format!("[{}]", set.strip_prefix('!').map_or_else(|| set.to_string(), |set| format!("^{set}"))), set.len() + 2),
            _ => (regex::escape(&next.to_string()), next.len_utf8()),
        };
        regex.push_str(&text);
        rest_of = &rest_of[length..];
    }
    regex.push('$');
    let Ok(regex) = Regex::new(&regex) else { return false };
    entries(folder).iter().any(|path| regex.is_match(&name_of(path)) && further(path))
}

/// What git prints for a folder; none when the folder is in no repository, or git cannot be run.
fn git(folder: &Path, args: &[&str]) -> Option<String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(folder).args(args);
    // No console window flashes up, as one would for a program of the console started by a window
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    let output = command.output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The files under a folder, relative to it, as git lists them, tracked or not, but ignored; by a walk when it is in no repository.
pub(super) fn list_files(folder: &Path) -> Vec<String> {
    let mut found = match git(folder, &["ls-files", "--cached", "--others", "--exclude-standard", "-z"]) {
        Some(listed) => {
            let names: Vec<&str> = listed.split('\0').filter(|name| !name.is_empty()).collect();
            names.par_iter().filter(|name| folder.join(name).is_file()).map(|name| name.to_string()).collect()
        }
        None => {
            let mut found = Vec::new();
            walk(folder, "", &mut found);
            found
        }
    };
    found.sort();
    found.dedup();
    found
}

fn walk(folder: &Path, above: &str, found: &mut Vec<String>) {
    for path in entries(folder) {
        let name = name_of(&path);
        if !path.is_dir() {
            found.push(format!("{above}{name}"));
        } else if !name.starts_with('.') {
            walk(&path, &format!("{above}{name}/"), found);
        }
    }
}

/// The root of the repository of a folder.
pub(super) fn repository_of(folder: &Path) -> Option<PathBuf> {
    git(folder, &["rev-parse", "--show-toplevel"]).map(|top| normal(Path::new(top.trim())))
}

/// The first files of the hubs of the repository of a folder, those that git tracks.
pub(super) fn hubs_of(folder: &Path) -> Vec<PathBuf> {
    let paths = [":(top,glob)**/.specshub/hub.yml", ":(top).specshub/hub.yml", ":(top,glob)**/.uspecs/specshub.yml", ":(top).uspecs/specshub.yml"];
    let Some(listed) = git(folder, &[&["ls-files", "--full-name", "--"], paths.as_slice()].concat()) else { return Vec::new() };
    let mut names: Vec<&str> = listed.lines().filter(|name| !name.is_empty()).collect();
    names.sort_unstable();
    names.dedup();
    let top = if names.is_empty() { None } else { repository_of(folder) };
    top.map_or_else(Vec::new, |top| names.iter().map(|name| top.join(name)).collect())
}
