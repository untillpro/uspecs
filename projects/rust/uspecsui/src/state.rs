//! What the app keeps between runs: its window, and what the window shows for each specification. It is kept in
//! `~/.local/state/uspecsui/state.json`, the place that the XDG Base Directory Specification gives to the state of an app, or in
//! `$XDG_STATE_HOME/uspecsui` when it is set.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

use crate::app::{Page, SearchBy, Tab};

/// The number of specifications whose status is kept, those saved last.
const KEPT: usize = 20;

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Saved {
    pub window: Option<Window>,
    /// The sizes that the sashes set, one for the app, as the window.
    pub layout: Layout,
    /// The status of each specification, the one saved last first.
    pub specs: Vec<Status>,
}

/// The width of the side bar until a sash is dragged, in pixels of the page.
pub const SIDEBAR: f64 = 288.0;

/// The sizes that the sashes set, in pixels of the page: the width of the side bar, and the height of the panel, none for a third of
/// the editor area; and whether the side bar is hidden, as the Specifications Hub icon of the Activity Bar leaves it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Layout {
    pub sidebar: f64,
    pub panel: Option<f64>,
    pub sidebar_hidden: bool,
}

impl Default for Layout {
    fn default() -> Self {
        Self { sidebar: SIDEBAR, panel: None, sidebar_hidden: false }
    }
}

/// The window, in pixels of the screen: its position and its size as it was last neither maximized nor minimized, and whether it is
/// maximized.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Window {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

/// What the window shows for a specification.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Status {
    /// The absolute folder of the specification, where it was opened last; its key when it is in no repo with an `origin`.
    pub folder: PathBuf,
    /// The repo of the specification, by the URL of its remote `origin`, as `normalize` has it, and its path in the repo, `/` between
    /// its folders and empty at its top: its key, so that every checkout of the repo has the same status; none outside a repo.
    pub repo: Option<String>,
    pub path: String,
    pub page: Page,
    /// The scroll position of the page.
    pub scroll: f64,
    /// The groups of the tree that are open, by their paths.
    pub expanded: Vec<String>,
    /// The filter of the tree, the text of the search by names, which no workset keeps.
    pub filter: String,
    pub search: Search,
    /// Whether the tree shows only what is starred.
    pub starred_only: bool,
    pub panel: Panel,
    /// The worksets; `null`, as the build before wrote it for the specifications it did not show, reads as none.
    #[serde(deserialize_with = "or_default")]
    pub worksets: Worksets,
    /// Starred, the one set of stars: the items, by their qualified IDs.
    pub stars: Vec<String>,
    /// The groups of the tree starred, a folder, a group of its items, a Feature, or a Context, by their paths, e.g. `contexts/payment`.
    pub star_groups: Vec<String>,
    /// The page last left in each product of a hub, by the name of the product, which a switch to the product opens.
    #[serde(deserialize_with = "or_default")]
    pub left: BTreeMap<String, Left>,
    /// The tabs of the editor, in their order, and the active one; a status of a build before the tabs has none, and its page opens
    /// in the preview tab.
    #[serde(deserialize_with = "or_default")]
    pub tabs: Vec<EditorTab>,
    pub active_tab: usize,
}

/// A page left, at its scroll position.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Left {
    pub page: Page,
    pub scroll: f64,
}

/// A tab of the editor: its page, at its scroll position, whether it is the preview tab, which the next click reuses, and whether it is
/// pinned, among the tabs pinned at the left; and, while the window is open, when it was last active, which picks the tab that a close
/// and a switch of products go to.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct EditorTab {
    pub page: Page,
    pub scroll: f64,
    pub preview: bool,
    pub pinned: bool,
    #[serde(skip)]
    pub used: u64,
}

/// The search of the tree: what it searches, the names or the contents, and the text of Contents; the text of Names is the filter.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Search {
    pub by: SearchBy,
    pub contents: String,
}

/// A named list of items, by their qualified IDs, and of groups of the tree, by their paths, which show whole: what the tree shows
/// while the workset is shown.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Workset {
    pub name: String,
    /// The build before kept stars of its own in a workset: they read as its items and its groups.
    #[serde(alias = "stars")]
    pub items: Vec<String>,
    #[serde(alias = "star_groups")]
    pub groups: Vec<String>,
}

/// A value, or its default when it is `null`.
fn or_default<'de, D: Deserializer<'de>, T: Default + Deserialize<'de>>(deserializer: D) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// Where a workset is: on the bar of the tree, or in its menu Worksets.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Bar,
    Menu,
}

/// The worksets of a specification: the one shown, by its name, if any, and those made with `+`, in their order, on the bar of the
/// tree and in its menu Worksets.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Worksets {
    pub shown: Option<String>,
    pub bar: Vec<Workset>,
    pub menu: Vec<Workset>,
    /// The default set, Starred, of the build before, whose worksets had stars of their own: there only in the worksets of that build;
    /// read, never written.
    #[serde(skip_serializing)]
    default: Option<Workset>,
}

impl Worksets {
    pub fn list(&self, place: Place) -> &[Workset] {
        match place {
            Place::Bar => &self.bar,
            Place::Menu => &self.menu,
        }
    }

    fn list_mut(&mut self, place: Place) -> &mut Vec<Workset> {
        match place {
            Place::Bar => &mut self.bar,
            Place::Menu => &mut self.menu,
        }
    }

    /// Where the workset with a name is, if any.
    pub fn find(&self, name: &str) -> Option<(Place, usize)> {
        [Place::Bar, Place::Menu].into_iter().find_map(|place| self.list(place).iter().position(|set| set.name == name).map(|at| (place, at)))
    }

    pub fn get(&self, (place, at): (Place, usize)) -> Option<&Workset> {
        self.list(place).get(at)
    }

    pub fn get_mut(&mut self, (place, at): (Place, usize)) -> Option<&mut Workset> {
        self.list_mut(place).get_mut(at)
    }

    /// The workset shown, if any; none when the one named is gone.
    pub fn shown(&self) -> Option<&Workset> {
        self.shown.as_deref().and_then(|name| self.find(name)).and_then(|at| self.get(at))
    }

    /// The worksets as read, and, from the build whose worksets had stars of their own, its default set, whose stars go to Starred; the
    /// worksets of that build keep their stars as their items, and none is shown.
    pub fn current(mut self) -> (Worksets, Option<Workset>) {
        let starred = self.default.take();
        if starred.is_some() {
            self.shown = None;
        }
        (self, starred)
    }

    pub fn remove(&mut self, (place, at): (Place, usize)) -> Option<Workset> {
        let list = self.list_mut(place);
        (at < list.len()).then(|| list.remove(at))
    }

    /// Moves a workset before the workset at a place, or to the end of a place.
    pub fn move_to(&mut self, from: (Place, usize), to: Place, before: Option<usize>) {
        let Some(set) = self.remove(from) else { return };
        // Taken out of the same list before the place it goes to, the worksets after it moved up by one
        let before = before.map(|at| if from.0 == to && from.1 < at { at - 1 } else { at });
        let list = self.list_mut(to);
        let at = before.map_or(list.len(), |at| at.min(list.len()));
        list.insert(at, set);
    }

    /// Stores a workset, new or renamed, at a place, replacing the workset edited and the workset whose name it takes: where one of
    /// them was, when it was at that place, or else at its end.
    pub fn store(&mut self, edited: Option<(Place, usize)>, place: Place, view: Workset) {
        let taken = self.find(&view.name).filter(|&at| Some(at) != edited);
        let gone: Vec<(Place, usize)> = [edited, taken].into_iter().flatten().collect();
        let kept = gone.iter().copied().find(|at| at.0 == place);
        // Each removed from its end first, so that the places of the others hold
        let mut removing = gone.clone();
        removing.sort_by_key(|at| std::cmp::Reverse(at.1));
        for at in removing {
            self.remove(at);
        }
        let list = self.list_mut(place);
        let at = kept.map_or(list.len(), |kept| kept.1 - gone.iter().filter(|other| other.0 == kept.0 && other.1 < kept.1).count());
        list.insert(at.min(list.len()), view);
    }
}

/// The panel at the bottom: the tab it is open on, if any, and its filters.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Panel {
    pub tab: Option<Tab>,
    pub who: Option<String>,
    pub todo_text: String,
    pub problem_text: String,
}

impl Saved {
    /// The status saved for a specification, if any.
    /// The status of a specification: by its repo and its path in it, saved from any checkout; else by its folder, as a status with no
    /// repo has it, which a specification in a repo takes over.
    pub fn status(&self, folder: &Path, repo: Option<&str>, path: &str) -> Option<&Status> {
        let by_repo = repo.and_then(|repo| self.specs.iter().find(|status| status.repo.as_deref() == Some(repo) && status.path == path));
        by_repo.or_else(|| self.specs.iter().find(|status| status.folder == folder && (repo.is_none() || status.repo.is_none())))
    }
}

impl Status {
    /// Whether another status is of the same specification: of the same repo and path, or, outside a repo, of the same folder; or a
    /// status of its folder that it took over.
    fn same(&self, other: &Status) -> bool {
        let by_repo = self.repo.is_some() && other.repo == self.repo && other.path == self.path;
        by_repo || other.folder == self.folder
    }
}

/// What git prints, run in a folder, trimmed; none when it fails, as in a folder in no repo, or cannot be run, which is logged.
pub fn git(folder: &Path, args: &[&str]) -> Option<String> {
    let mut command = std::process::Command::new("git");
    command.arg("-C").arg(folder).args(args);
    // No console window flashes up, as one would for a program of the console started by a window
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    let output = command.output().inspect_err(|error| tracing::warn!("git cannot be run: {error}")).ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// The repo of a folder, by the URL of its remote `origin`, normalized, and the path of the folder in the repo, as git says them;
/// none when the folder is in no repo, its repo has no `origin`, or git cannot be run, when the state is kept by the folder.
pub fn repo_of(folder: &Path) -> Option<(String, String)> {
    let url = git(folder, &["remote", "get-url", "origin"]).filter(|url| !url.is_empty())?;
    let path = git(folder, &["rev-parse", "--show-prefix"]).unwrap_or_default();
    Some((normalize(&url), path.trim_end_matches('/').to_string()))
}

/// The URL of a remote, so that its forms over HTTPS and SSH are the same: no scheme, no user, no port, no `.git` at its end, and its
/// host in lower case, e.g. `github.com/acme/specs` for `git@github.com:acme/specs.git`.
pub fn normalize(url: &str) -> String {
    let url = url.trim().trim_end_matches('/');
    let url = url.strip_suffix(".git").unwrap_or(url);
    let (rest, scp) = match url.split_once("://") {
        Some((_, rest)) => (rest, false),
        None => (url, true),
    };
    // A user, if any, before the host
    let rest = match rest.split_once('@') {
        Some((user, host)) if !user.contains('/') => host,
        _ => rest,
    };
    // The host, then its path: after `/`; after `:` in the form of scp; or after a port, which `:` begins otherwise
    let (host, path) = match rest.find(['/', ':']) {
        None => (rest, ""),
        Some(at) => {
            let tail = &rest[at..];
            let path = match tail.strip_prefix(':') {
                Some(after) if scp => after,
                Some(after) => after.split_once('/').map_or("", |(_, path)| path),
                None => &tail[1..],
            };
            (&rest[..at], path)
        }
    };
    let host = host.to_lowercase();
    if path.is_empty() { host } else { format!("{host}/{}", path.trim_start_matches('/')) }
}

/// The folder of the state of uspecsui, which holds `state.json` and the logs; none with no home folder.
pub fn dir() -> Option<PathBuf> {
    // A relative path in XDG_STATE_HOME is ignored, as the specification has it
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|base| base.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".local").join("state")))?;
    Some(base.join("uspecsui"))
}

/// `state.json`; none with no home folder.
fn path() -> Option<PathBuf> {
    dir().map(|dir| dir.join("state.json"))
}

/// What the last run saved; nothing when the file is missing or unreadable, which the next save replaces.
pub fn load() -> Saved {
    path().map_or_else(Saved::default, |path| read(&path))
}

/// What a file saved, each part on its own, and each specification, so that one that this build cannot read is lost alone; a file
/// that is there and cannot be read is logged.
fn read(path: &Path) -> Saved {
    let Ok(text) = std::fs::read_to_string(path) else { return Saved::default() };
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(value) => parts(&value),
        Err(error) => {
            tracing::warn!("{} not read, and replaced by the next save: {error}", path.display());
            Saved::default()
        }
    }
}

fn parts(value: &serde_json::Value) -> Saved {
    fn part<T: DeserializeOwned + Default>(value: &serde_json::Value, key: &str) -> T {
        value.get(key).and_then(|part| T::deserialize(part).ok()).unwrap_or_default()
    }
    let specs = value.get("specs").and_then(|specs| specs.as_array()).map(|specs| specs.iter().filter_map(|spec| Status::deserialize(spec).ok()).collect());
    Saved { window: part(value, "window"), layout: part(value, "layout"), specs: specs.unwrap_or_default() }
}

/// Saves the window, when known, the layout, and the status of a specification, first among the specifications; the others, which
/// another window may have saved since this one started, stay as the file has them. A temporary file is renamed over `state.json`, so
/// that a crash never leaves half a file; a failure is logged, and the window goes on, since the state is a convenience.
pub fn save(window: Option<Window>, layout: Layout, status: &Status) {
    let Some(path) = path() else { return };
    let Some(dir) = path.parent() else { return };
    let mut saved = read(&path);
    if window.is_some() {
        saved.window = window;
    }
    saved.layout = layout;
    saved.specs.retain(|other| !status.same(other));
    saved.specs.insert(0, status.clone());
    saved.specs.truncate(KEPT);
    let Ok(text) = serde_json::to_string_pretty(&saved) else { return };
    let temp = dir.join(format!("state.{}.tmp", std::process::id()));
    if let Err(error) = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&temp, text)).and_then(|()| std::fs::rename(&temp, &path)) {
        tracing::error!("{} not saved: {error}", path.display());
        let _ = std::fs::remove_file(&temp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn views(bar: &[&str], menu: &[&str]) -> Worksets {
        let named = |names: &[&str]| names.iter().map(|name| Workset { name: name.to_string(), ..Workset::default() }).collect();
        Worksets { bar: named(bar), menu: named(menu), ..Worksets::default() }
    }

    fn names(views: &Worksets) -> (Vec<&str>, Vec<&str>) {
        (views.bar.iter().map(|view| view.name.as_str()).collect(), views.menu.iter().map(|view| view.name.as_str()).collect())
    }

    #[test]
    fn move_to() {
        let mut moved = views(&["a", "b", "c"], &["d"]);
        moved.move_to((Place::Bar, 0), Place::Bar, Some(2));
        assert_eq!(names(&moved), (vec!["b", "a", "c"], vec!["d"]));
        moved.move_to((Place::Bar, 2), Place::Bar, Some(0));
        assert_eq!(names(&moved), (vec!["c", "b", "a"], vec!["d"]));
        moved.move_to((Place::Bar, 1), Place::Menu, None);
        assert_eq!(names(&moved), (vec!["c", "a"], vec!["d", "b"]));
        moved.move_to((Place::Menu, 1), Place::Bar, Some(0));
        assert_eq!(names(&moved), (vec!["b", "c", "a"], vec!["d"]));
    }

    #[test]
    fn store() {
        let mut stored = views(&["a", "b", "c"], &["d"]);
        stored.store(None, Place::Bar, Workset { name: "e".into(), ..Workset::default() });
        assert_eq!(names(&stored), (vec!["a", "b", "c", "e"], vec!["d"]));
        // A new workset with a name that is taken replaces that workset where it is
        stored.store(None, Place::Bar, Workset { name: "b".into(), items: vec!["new".into()], ..Workset::default() });
        assert_eq!(names(&stored), (vec!["a", "b", "c", "e"], vec!["d"]));
        assert_eq!(stored.bar[1].items, ["new"]);
        // Renamed, a workset stays where it is
        stored.store(Some((Place::Bar, 2)), Place::Bar, Workset { name: "x".into(), ..Workset::default() });
        assert_eq!(names(&stored), (vec!["a", "b", "x", "e"], vec!["d"]));
        // Renamed to a name that is taken, it stays where it is, and the other is gone
        stored.store(Some((Place::Bar, 3)), Place::Bar, Workset { name: "a".into(), ..Workset::default() });
        assert_eq!(names(&stored), (vec!["b", "x", "a"], vec!["d"]));
        // Renamed into the menu, it goes to its end
        stored.store(Some((Place::Bar, 0)), Place::Menu, Workset { name: "y".into(), ..Workset::default() });
        assert_eq!(names(&stored), (vec!["x", "a"], vec!["d", "y"]));
    }

    #[test]
    fn shown() {
        let mut sets = views(&["a"], &["b"]);
        assert_eq!(sets.shown(), None);
        sets.shown = Some("b".into());
        assert_eq!(sets.shown().map(|set| set.name.as_str()), Some("b"));
        // A workset gone, none is shown
        sets.remove((Place::Menu, 0));
        assert_eq!(sets.shown(), None);
    }

    #[test]
    fn carried() {
        // 0.3.0: the views are dropped, and the stars stay, Starred
        let old: Status = serde_json::from_str(
            r#"{ "filter": "pay", "starred_only": true, "stars": ["UC-1"], "star_groups": ["contexts/payment"],
                 "views": { "bar": [{ "name": "Payments", "expanded": ["contexts"], "filter": "", "starred_only": true }] } }"#,
        )
        .unwrap();
        assert_eq!((old.stars, old.star_groups, old.filter, old.starred_only), (vec!["UC-1".into()], vec!["contexts/payment".into()], "pay".into(), true));
        assert_eq!(old.worksets.current(), (Worksets::default(), None));
        // The build whose worksets had stars of their own: each keeps its stars as its items, none is shown, and the stars of its
        // default set go back to Starred
        let before: Status = serde_json::from_str(
            r#"{ "worksets": { "active": "Fiscal", "default": { "stars": ["UC-1"] },
                 "bar": [{ "name": "Fiscal", "stars": ["UC-2"], "star_groups": ["actors"], "filter": "x", "starred_only": true }], "menu": [] } }"#,
        )
        .unwrap();
        let (sets, starred) = before.worksets.current();
        assert_eq!(sets, Worksets { bar: vec![Workset { name: "Fiscal".into(), items: vec!["UC-2".into()], groups: vec!["actors".into()] }], ..Worksets::default() });
        assert_eq!(starred.map(|set| set.items), Some(vec!["UC-1".into()]));
        // That build wrote `null` for the worksets of the specifications it did not show
        let blank: Saved = serde_json::from_str(r#"{ "specs": [{ "folder": "a", "worksets": null }] }"#).unwrap();
        assert_eq!(blank.specs[0].worksets, Worksets::default());
        // A specification that this build cannot read is lost alone, and the window stays
        let mixed = parts(&serde_json::json!({ "window": { "x": 1, "y": 2, "width": 3, "height": 4, "maximized": false }, "specs": [{ "folder": "a", "scroll": "much" }, { "folder": "b" }] }));
        assert_eq!(mixed.window.map(|window| window.width), Some(3));
        assert_eq!(mixed.specs.iter().map(|spec| spec.folder.to_string_lossy().into_owned()).collect::<Vec<_>>(), ["b"]);
        // Written, the worksets of now are read back as they are
        let now = Worksets { shown: Some("Fiscal".into()), bar: vec![Workset { name: "Fiscal".into(), items: vec!["UC-2".into()], groups: Vec::new() }], ..Worksets::default() };
        let read: Worksets = serde_json::from_value(serde_json::to_value(&now).unwrap()).unwrap();
        assert_eq!(read.current(), (now, None));
    }

    #[test]
    fn layout() {
        // The state of 0.3.0 has no layout: the side bar at its default width, and the panel at a third of the editor area
        let old: Saved = serde_json::from_str(r#"{ "window": null, "specs": [] }"#).unwrap();
        assert_eq!(old.layout, Layout { sidebar: SIDEBAR, panel: None, sidebar_hidden: false });
        let dragged: Saved = serde_json::from_str(r#"{ "layout": { "sidebar": 360.5, "panel": 240 } }"#).unwrap();
        assert_eq!(dragged.layout, Layout { sidebar: 360.5, panel: Some(240.0), sidebar_hidden: false });
    }

    #[test]
    fn normalized() {
        let crm = "github.com/acme/specs";
        for url in [
            "https://github.com/acme/specs.git",
            "https://github.com/acme/specs",
            "https://GitHub.com/acme/specs/",
            "https://user:token@github.com/acme/specs.git",
            "https://github.com:443/acme/specs.git",
            "git@github.com:acme/specs.git",
            "ssh://git@github.com/acme/specs.git",
            "ssh://git@github.com:22/acme/specs.git",
        ] {
            assert_eq!(normalize(url), crm, "{url}");
        }
        // A path that begins with a number keeps it, since no port is there
        assert_eq!(normalize("https://host/123/repo.git"), "host/123/repo");
    }

    #[test]
    fn by_repo() {
        let status = |folder: &str, repo: Option<&str>, path: &str, filter: &str| Status {
            folder: folder.into(),
            repo: repo.map(String::from),
            path: path.into(),
            filter: filter.into(),
            ..Status::default()
        };
        let saved = Saved {
            specs: vec![status("D:/one/specs/products/shop", Some("github.com/a/specs"), "products/shop", "one"), status("D:/old/shop", None, "", "old")],
            ..Saved::default()
        };
        // Another checkout of the repo has the status of the first
        let found = saved.status(Path::new("E:/two/specs/products/shop"), Some("github.com/a/specs"), "products/shop");
        assert_eq!(found.map(|status| status.filter.as_str()), Some("one"));
        // A folder in a repo whose status was saved by its folder takes it over; with no repo, the folder is the key
        assert_eq!(saved.status(Path::new("D:/old/shop"), Some("github.com/a/shop"), "").map(|status| status.filter.as_str()), Some("old"));
        assert_eq!(saved.status(Path::new("D:/old/shop"), None, "").map(|status| status.filter.as_str()), Some("old"));
        // Another path of the same repo is another specification
        assert!(saved.status(Path::new("E:/two/specs/products/crm"), Some("github.com/a/specs"), "products/crm").is_none());
        // Saved again, the status replaces the one of its repo and path, and the one of its folder that it took over
        let next = status("E:/two/specs/products/shop", Some("github.com/a/specs"), "products/shop", "two");
        assert!(next.same(&saved.specs[0]));
        assert!(!next.same(&saved.specs[1]));
        assert!(status("D:/old/shop", Some("github.com/a/shop"), "", "").same(&saved.specs[1]));
    }
}
