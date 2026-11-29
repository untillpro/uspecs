//! What the app keeps between runs: its window, and what the window shows for each specification. It is kept in
//! `~/.local/state/uspecsui/state.json`, the place that the XDG Base Directory Specification gives to the state of an app, or in
//! `$XDG_STATE_HOME/uspecsui` when it is set.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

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
/// the editor area.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Layout {
    pub sidebar: f64,
    pub panel: Option<f64>,
}

impl Default for Layout {
    fn default() -> Self {
        Self { sidebar: SIDEBAR, panel: None }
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
    /// The absolute folder of the specification.
    pub folder: PathBuf,
    pub page: Page,
    /// The scroll position of the page.
    pub scroll: f64,
    /// The groups of the tree that are open, by their paths.
    pub expanded: Vec<String>,
    /// The filter of the tree, the text of the search by names.
    pub filter: String,
    pub search: Search,
    /// Whether the tree shows only the items starred.
    pub starred_only: bool,
    pub panel: Panel,
    pub views: Views,
    /// The items starred, by their qualified IDs.
    pub stars: Vec<String>,
    /// The groups of the tree starred, a collection, a topic, or a Context, by their paths, e.g. `contexts/payment`.
    pub star_groups: Vec<String>,
}

/// The search of the tree: what it searches, the names or the contents, and the text of Contents, which no view keeps.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Search {
    pub by: SearchBy,
    pub contents: String,
}

/// A state of the tree saved under a name: the groups that are open, the filter, and whether it shows only the items starred.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct View {
    pub name: String,
    pub expanded: Vec<String>,
    pub filter: String,
    pub starred_only: bool,
}

/// Where a view is: on the bar of the tree, or in its menu Views.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Bar,
    Menu,
}

/// The views of a specification, in their order: on the bar of the tree, and in its menu Views.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Views {
    pub bar: Vec<View>,
    pub menu: Vec<View>,
}

impl Views {
    pub fn list(&self, place: Place) -> &[View] {
        match place {
            Place::Bar => &self.bar,
            Place::Menu => &self.menu,
        }
    }

    fn list_mut(&mut self, place: Place) -> &mut Vec<View> {
        match place {
            Place::Bar => &mut self.bar,
            Place::Menu => &mut self.menu,
        }
    }

    /// Where the view with a name is, if any.
    pub fn find(&self, name: &str) -> Option<(Place, usize)> {
        [Place::Bar, Place::Menu].into_iter().find_map(|place| self.list(place).iter().position(|view| view.name == name).map(|at| (place, at)))
    }

    pub fn get(&self, (place, at): (Place, usize)) -> Option<&View> {
        self.list(place).get(at)
    }

    pub fn get_mut(&mut self, (place, at): (Place, usize)) -> Option<&mut View> {
        self.list_mut(place).get_mut(at)
    }

    pub fn remove(&mut self, (place, at): (Place, usize)) -> Option<View> {
        let list = self.list_mut(place);
        (at < list.len()).then(|| list.remove(at))
    }

    /// Moves a view before the view at a place, or to the end of a place.
    pub fn move_to(&mut self, from: (Place, usize), to: Place, before: Option<usize>) {
        let Some(view) = self.remove(from) else { return };
        // Taken out of the same list before the place it goes to, the views after it moved up by one
        let before = before.map(|at| if from.0 == to && from.1 < at { at - 1 } else { at });
        let list = self.list_mut(to);
        let at = before.map_or(list.len(), |at| at.min(list.len()));
        list.insert(at, view);
    }

    /// Stores a view, new or renamed, at a place, replacing the view edited and the view whose name it takes: where one of them was,
    /// when it was at that place, or else at its end.
    pub fn store(&mut self, edited: Option<(Place, usize)>, place: Place, view: View) {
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
    pub fn status(&self, folder: &Path) -> Option<&Status> {
        self.specs.iter().find(|status| status.folder == folder)
    }
}

/// `state.json`; none with no home folder.
fn path() -> Option<PathBuf> {
    // A relative path in XDG_STATE_HOME is ignored, as the specification has it
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|base| base.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".local").join("state")))?;
    Some(base.join("uspecsui").join("state.json"))
}

/// What the last run saved; nothing when the file is missing or unreadable, which the next save replaces.
pub fn load() -> Saved {
    path().map_or_else(Saved::default, |path| read(&path))
}

fn read(path: &Path) -> Saved {
    std::fs::read_to_string(path).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

/// Saves the window, when known, the layout, and the status of a specification, first among the specifications; the others, which
/// another window may have saved since this one started, stay as the file has them. A temporary file is renamed over `state.json`, so
/// that a crash never leaves half a file; a failure is ignored, since the state is a convenience.
pub fn save(window: Option<Window>, layout: Layout, status: &Status) {
    let Some(path) = path() else { return };
    let Some(dir) = path.parent() else { return };
    let mut saved = read(&path);
    if window.is_some() {
        saved.window = window;
    }
    saved.layout = layout;
    saved.specs.retain(|other| other.folder != status.folder);
    saved.specs.insert(0, status.clone());
    saved.specs.truncate(KEPT);
    let Ok(text) = serde_json::to_string_pretty(&saved) else { return };
    let temp = dir.join(format!("state.{}.tmp", std::process::id()));
    if std::fs::create_dir_all(dir).is_err() || std::fs::write(&temp, text).is_err() || std::fs::rename(&temp, &path).is_err() {
        let _ = std::fs::remove_file(&temp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn views(bar: &[&str], menu: &[&str]) -> Views {
        let named = |names: &[&str]| names.iter().map(|name| View { name: name.to_string(), ..View::default() }).collect();
        Views { bar: named(bar), menu: named(menu) }
    }

    fn names(views: &Views) -> (Vec<&str>, Vec<&str>) {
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
        stored.store(None, Place::Bar, View { name: "e".into(), ..View::default() });
        assert_eq!(names(&stored), (vec!["a", "b", "c", "e"], vec!["d"]));
        // A new view with a name that is taken replaces that view where it is
        stored.store(None, Place::Bar, View { name: "b".into(), filter: "new".into(), ..View::default() });
        assert_eq!(names(&stored), (vec!["a", "b", "c", "e"], vec!["d"]));
        assert_eq!(stored.bar[1].filter, "new");
        // Renamed, a view stays where it is
        stored.store(Some((Place::Bar, 2)), Place::Bar, View { name: "x".into(), ..View::default() });
        assert_eq!(names(&stored), (vec!["a", "b", "x", "e"], vec!["d"]));
        // Renamed to a name that is taken, it stays where it is, and the other is gone
        stored.store(Some((Place::Bar, 3)), Place::Bar, View { name: "a".into(), ..View::default() });
        assert_eq!(names(&stored), (vec!["b", "x", "a"], vec!["d"]));
        // Renamed into the menu, it goes to its end
        stored.store(Some((Place::Bar, 0)), Place::Menu, View { name: "y".into(), ..View::default() });
        assert_eq!(names(&stored), (vec!["x", "a"], vec!["d", "y"]));
    }

    #[test]
    fn layout() {
        // The state of 0.3.0 has no layout: the side bar at its default width, and the panel at a third of the editor area
        let old: Saved = serde_json::from_str(r#"{ "window": null, "specs": [] }"#).unwrap();
        assert_eq!(old.layout, Layout { sidebar: SIDEBAR, panel: None });
        let dragged: Saved = serde_json::from_str(r#"{ "layout": { "sidebar": 360.5, "panel": 240 } }"#).unwrap();
        assert_eq!(dragged.layout, Layout { sidebar: 360.5, panel: Some(240.0) });
    }
}
