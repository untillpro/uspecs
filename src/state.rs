//! What the app keeps between runs: its window, and what the window shows for each specification. It is kept in
//! `~/.local/state/uspecsui/state.json`, the place that the XDG Base Directory Specification gives to the state of an app, or in
//! `$XDG_STATE_HOME/uspecsui` when it is set.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::app::{Page, Tab};

/// The number of specifications whose status is kept, those saved last.
const KEPT: usize = 20;

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Saved {
    pub window: Option<Window>,
    /// The status of each specification, the one saved last first.
    pub specs: Vec<Status>,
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
    /// The filter of the tree.
    pub filter: String,
    pub panel: Panel,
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

/// Saves the window, when known, and the status of a specification, first among the specifications; the others, which another window
/// may have saved since this one started, stay as the file has them. A temporary file is renamed over `state.json`, so that a crash never
/// leaves half a file; a failure is ignored, since the state is a convenience.
pub fn save(window: Option<Window>, status: &Status) {
    let Some(path) = path() else { return };
    let Some(dir) = path.parent() else { return };
    let mut saved = read(&path);
    if window.is_some() {
        saved.window = window;
    }
    saved.specs.retain(|other| other.folder != status.folder);
    saved.specs.insert(0, status.clone());
    saved.specs.truncate(KEPT);
    let Ok(text) = serde_json::to_string_pretty(&saved) else { return };
    let temp = dir.join(format!("state.{}.tmp", std::process::id()));
    if std::fs::create_dir_all(dir).is_err() || std::fs::write(&temp, text).is_err() || std::fs::rename(&temp, &path).is_err() {
        let _ = std::fs::remove_file(&temp);
    }
}
