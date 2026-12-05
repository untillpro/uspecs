//! Open on Remote, as VS Code has it: the web page of a file, or of a folder, of a specification, on the remote `origin` of the repo
//! that holds it, on GitHub or GitLab; on the branch that the checkout tracks, or on a branch or a tag picked.

use std::path::{Path, PathBuf};

use crate::state::{git, normalize};

/// A host whose web pages of files are known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Host {
    GitHub,
    GitLab,
}

impl Host {
    /// The host of a remote, as `normalize` writes it, by the name of its server, so that GitHub Enterprise and a GitLab of its own
    /// count too.
    pub fn of(remote: &str) -> Option<Host> {
        let server = remote.split('/').next().unwrap_or_default();
        if server.contains("github") {
            Some(Host::GitHub)
        } else if server.contains("gitlab") {
            Some(Host::GitLab)
        } else {
            None
        }
    }
}

/// What a page opens on the remote, by its path on the disk: a file, at a line of it, or a folder.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    File { path: PathBuf, line: usize },
    Folder(PathBuf),
}

impl Target {
    /// The folder that git runs in for it.
    fn folder(&self) -> &Path {
        match self {
            Target::File { path, .. } => path.parent().unwrap_or(path),
            Target::Folder(path) => path,
        }
    }
}

/// A target, placed in its repo: the web page of the repo, `https://github.com/acme/specs`, its host, the folder that git runs in, the
/// path of the target in the repo, `/` between, empty for the folder of the repo, its line, past the first, and whether it is a folder.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub web: String,
    pub host: Host,
    pub folder: PathBuf,
    pub path: String,
    pub line: Option<usize>,
    pub is_folder: bool,
}

/// A branch of the remote, by its name there, or a tag.
#[derive(Clone, Debug, PartialEq)]
pub struct Ref {
    pub name: String,
    pub tag: bool,
}

/// A target placed in its repo, as git says where it is; or why it is not, in words that follow "Open on Remote: ".
pub fn place(target: &Target) -> Result<Placed, String> {
    let folder = target.folder();
    let remote = git(folder, &["remote", "get-url", "origin"])
        .filter(|url| !url.is_empty())
        .ok_or_else(|| format!("{} is in no repo with a remote origin", folder.display()))?;
    let remote = normalize(&remote);
    let host = Host::of(&remote).ok_or_else(|| format!("{remote} is neither on GitHub nor on GitLab"))?;
    // The path of the folder in the repo, with `/` at its end, or empty at its top
    let prefix = git(folder, &["rev-parse", "--show-prefix"]).unwrap_or_default();
    let (path, line) = match target {
        Target::File { path, line } => {
            let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            (format!("{prefix}{name}"), (*line > 1).then_some(*line))
        }
        Target::Folder(_) => (prefix.trim_end_matches('/').to_string(), None),
    };
    Ok(Placed { web: format!("https://{remote}"), host, folder: folder.to_path_buf(), path, line, is_folder: matches!(target, Target::Folder(_)) })
}

/// The branch that a target opens on: the branch of the remote that the checkout tracks; else the default branch of the remote; else
/// `HEAD`, which GitHub and GitLab take for their default branch.
pub fn tracked(placed: &Placed) -> String {
    let branch = |args: &[&str]| git(&placed.folder, args).and_then(|name| name.strip_prefix("origin/").map(str::to_string));
    branch(&["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"])
        .or_else(|| branch(&["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]))
        .unwrap_or_else(|| "HEAD".to_string())
}

/// The branches of the remote, then the tags, each the newest first, as the checkout knows them since it last fetched.
pub fn refs(placed: &Placed) -> Vec<Ref> {
    let listed = git(&placed.folder, &["for-each-ref", "--sort=-creatordate", "--format=%(refname)", "refs/remotes/origin", "refs/tags"]);
    parse_refs(&listed.unwrap_or_default())
}

/// The refs that `git for-each-ref` lists, by their full names: the branches of `origin`, but `origin/HEAD`, which names the default
/// branch, then the tags.
fn parse_refs(listed: &str) -> Vec<Ref> {
    let mut branches = Vec::new();
    let mut tags = Vec::new();
    for line in listed.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix("refs/remotes/origin/") {
            if name != "HEAD" {
                branches.push(Ref { name: name.to_string(), tag: false });
            }
        } else if let Some(name) = line.strip_prefix("refs/tags/") {
            tags.push(Ref { name: name.to_string(), tag: true });
        }
    }
    branches.extend(tags);
    branches
}

/// The web page of a target placed, on a branch or a tag: on GitHub `…/blob/<ref>/<path>`, or `…/tree/<ref>/<path>` for a folder, and
/// on GitLab the same after `/-`; its line as `#L12`, with `?plain=1` before it in a Markdown file, which both hosts show rendered, with
/// no line in it.
pub fn url(placed: &Placed, reference: &str) -> String {
    let view = if placed.is_folder { "tree" } else { "blob" };
    let dash = match placed.host {
        Host::GitHub => "",
        Host::GitLab => "/-",
    };
    let mut url = format!("{}{dash}/{view}/{}", placed.web, encode(reference));
    if !placed.path.is_empty() {
        url.push('/');
        url.push_str(&encode(&placed.path));
    }
    if let Some(line) = placed.line {
        let lower = placed.path.to_lowercase();
        if lower.ends_with(".md") || lower.ends_with(".markdown") {
            url.push_str("?plain=1");
        }
        url.push_str(&format!("#L{line}"));
    }
    url
}

/// A path or a ref in a URL: its bytes but the unreserved characters and `/` percent-encoded, so that a space, a `#`, or a letter
/// beyond ASCII stays in it.
fn encode(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(host: Host, path: &str, line: Option<usize>, is_folder: bool) -> Placed {
        let web = match host {
            Host::GitHub => "https://github.com/acme/specs",
            Host::GitLab => "https://gitlab.com/acme/specs",
        };
        Placed { web: web.to_string(), host, folder: PathBuf::new(), path: path.to_string(), line, is_folder }
    }

    #[test]
    fn hosts() {
        assert_eq!(Host::of("github.com/acme/specs"), Some(Host::GitHub));
        assert_eq!(Host::of("github.acme.com/acme/specs"), Some(Host::GitHub));
        assert_eq!(Host::of("gitlab.com/acme/group/specs"), Some(Host::GitLab));
        assert_eq!(Host::of("bitbucket.org/acme/specs"), None);
        // By the server alone, not by a word of its path
        assert_eq!(Host::of("example.com/github/specs"), None);
    }

    #[test]
    fn urls() {
        // An item of its own file, rendered; one inside a file, at its line, in the source of the Markdown
        let file = placed(Host::GitHub, "specs/uc/UC-6.md", None, false);
        assert_eq!(url(&file, "main"), "https://github.com/acme/specs/blob/main/specs/uc/UC-6.md");
        let inner = placed(Host::GitHub, "specs/model/Tab.md", Some(12), false);
        assert_eq!(url(&inner, "main"), "https://github.com/acme/specs/blob/main/specs/model/Tab.md?plain=1#L12");
        // A Scenario at its line, in a file that no host renders
        let scenario = placed(Host::GitHub, "specs/UC-6.feature", Some(9), false);
        assert_eq!(url(&scenario, "v1.0"), "https://github.com/acme/specs/blob/v1.0/specs/UC-6.feature#L9");
        // A folder, and the folder of the repo
        assert_eq!(url(&placed(Host::GitHub, "specs/goals", None, true), "main"), "https://github.com/acme/specs/tree/main/specs/goals");
        assert_eq!(url(&placed(Host::GitHub, "", None, true), "main"), "https://github.com/acme/specs/tree/main");
        // GitLab, after `/-`
        let gitlab = placed(Host::GitLab, "specs/model/Tab.md", Some(3), false);
        assert_eq!(url(&gitlab, "main"), "https://gitlab.com/acme/specs/-/blob/main/specs/model/Tab.md?plain=1#L3");
        assert_eq!(url(&placed(Host::GitLab, "specs", None, true), "main"), "https://gitlab.com/acme/specs/-/tree/main/specs");
        // A branch with `/` keeps it; a space, a `#`, and a letter beyond ASCII are encoded
        let odd = placed(Host::GitHub, "specs/Ünit tests/#1.md", None, false);
        assert_eq!(url(&odd, "feature/x"), "https://github.com/acme/specs/blob/feature/x/specs/%C3%9Cnit%20tests/%231.md");
    }

    #[test]
    fn listed_refs() {
        let listed = "refs/remotes/origin/HEAD\nrefs/remotes/origin/main\nrefs/tags/v1.0\nrefs/remotes/origin/feature/x\nrefs/heads/local\n";
        let found = parse_refs(listed);
        let names: Vec<(&str, bool)> = found.iter().map(|found| (found.name.as_str(), found.tag)).collect();
        assert_eq!(names, [("main", false), ("feature/x", false), ("v1.0", true)]);
    }

    /// A repo of its own, with an `origin` on GitHub over SSH, a branch that tracks it, and a tag: where a file and a folder of it are,
    /// what they open on, and what can be picked.
    #[test]
    fn in_a_repo() {
        let repo = std::env::temp_dir().join(format!("uspecsui-remote-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&repo);
        let folder = repo.join("specs/uc");
        std::fs::create_dir_all(&folder).expect("the folder");
        std::fs::write(folder.join("UC-1.md"), "# UC-1\n").expect("the file");
        let run = |args: &[&str]| {
            let status = std::process::Command::new("git").arg("-C").arg(&repo).args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).output().expect("git runs");
            assert!(status.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&status.stderr));
        };
        run(&["init", "-q", "-b", "work"]);
        run(&["remote", "add", "origin", "git@github.com:acme/specs.git"]);
        run(&["add", "."]);
        run(&["commit", "-q", "-m", "one"]);
        run(&["tag", "v1"]);
        run(&["update-ref", "refs/remotes/origin/work", "HEAD"]);
        run(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        run(&["symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/main"]);

        let file = place(&Target::File { path: folder.join("UC-1.md"), line: 1 }).expect("placed");
        assert_eq!((file.web.as_str(), file.host, file.path.as_str(), file.line), ("https://github.com/acme/specs", Host::GitHub, "specs/uc/UC-1.md", None));
        // No branch tracked yet: the default branch of the remote; then the one tracked
        assert_eq!(tracked(&file), "main");
        run(&["branch", "-q", "--set-upstream-to", "origin/work"]);
        assert_eq!(tracked(&file), "work");
        assert_eq!(url(&file, &tracked(&file)), "https://github.com/acme/specs/blob/work/specs/uc/UC-1.md");

        let top = place(&Target::Folder(repo.clone())).expect("placed");
        assert_eq!((top.path.as_str(), top.is_folder), ("", true));
        let names: Vec<String> = refs(&top).into_iter().map(|found| found.name).collect();
        assert!(names.contains(&"main".to_string()) && names.contains(&"work".to_string()) && names.ends_with(&["v1".to_string()]), "{names:?}");

        std::fs::remove_dir_all(&repo).expect("the repo gone");
        assert!(place(&Target::Folder(std::env::temp_dir())).is_err());
    }
}
