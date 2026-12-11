//! The window: the model browser on the left, with every product of the hub, and the page of the selected item on the right, with
//! what it links and what links it.
//!
//! The UI only reads snapshots of the hub that `watch` sends; nothing here reads a file. A page, a star, a workset, and a group of the
//! tree name their product first, `shop:UC-3`, and the pages of a product are drawn from its model alone.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use dioxus::desktop::tao;
use dioxus::desktop::tao::dpi::PhysicalPosition;
use dioxus::core::Task;
use dioxus::desktop::{use_wry_event_handler, LogicalSize, WindowEvent};
use dioxus::html::input_data::MouseButton;
use dioxus::html::point_interaction::{InteractionElementOffset, InteractionLocation, PointerInteraction};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use uspecs_model::text::{self, segments, todo as parse_todo, Segment, Todo};
use uspecs_model::{natural, version_key, Bullet, Container, Drawing, Item, Kind, Model, SPECSHUB};

use crate::hub::{self, key_of, name_of, Hub};
use crate::icons::{folder_icon, icon, large_icon};
use crate::settings::{self, Appearance, FolderIcons, Look, Settings};
use crate::state::{self, Place};
use crate::search;
use crate::workspace::{self as ws, Workspace};

mod bars;
mod body;
mod drawing;
mod glossary;
mod hubpages;
mod hubtree;
mod files;
mod find;
mod links;
mod menus;
mod pages;
mod panel;
mod saved;
mod sections;
mod tabs;
mod tree;
mod usecase;
mod worksets;

use bars::*;
use body::*;
use drawing::*;
use files::*;
use glossary::*;
use hubpages::*;
use hubtree::*;
use links::*;
use menus::*;
use pages::*;
use panel::*;
use saved::*;
use sections::*;
use tabs::*;
use tree::*;
use usecase::*;
use worksets::*;

/// The tokens, the type, and the components of the design system, then the layout of the app on them, in the head of the page.
pub const TOKENS: &str = include_str!("../uspecsui.css");
pub const CSS: &str = include_str!("../style.css");

/// What the right side shows: the Product page of a product, by its name, the first for an empty name; an item by its key, `shop:UC-3`;
/// or a folder, a group, or a Feature by its product and its path, `shop:actors/guests` or `shop:normative/pos`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    Product(String),
    Item(String),
    Collection(String),
    /// A page of the workspace, by its place in it, e.g. `library/code-rules/python#CR-2` or `project/uspecs3/architecture`.
    Hub(String),
}

impl Default for Page {
    fn default() -> Self {
        Page::Product(String::new())
    }
}

/// A page as the state keeps it: `{"product": "shop"}`; anything else, such as `"product"`, as a build of one product kept the Product
/// page, is the Product page of the first product.
impl<'de> Deserialize<'de> for Page {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "lowercase")]
        enum Kept {
            Product(String),
            Item(String),
            Collection(String),
            Hub(String),
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Either {
            Now(Kept),
            Before(serde::de::IgnoredAny),
        }
        Ok(match Either::deserialize(deserializer)? {
            Either::Before(_) => Page::Product(String::new()),
            Either::Now(Kept::Product(name)) => Page::Product(name),
            Either::Now(Kept::Item(key)) => Page::Item(key),
            Either::Now(Kept::Collection(key)) => Page::Collection(key),
            Either::Now(Kept::Hub(key)) => Page::Hub(key),
        })
    }
}

/// The page of an item of a product.
fn page_of(model: &Model, index: usize) -> Page {
    Page::Item(key_of(model, index))
}

/// The page of a folder, a group, or a Feature of a product, by its path in the product.
fn collection_page_of(model: &Model, path: &str) -> Page {
    Page::Collection(format!("{}:{path}", name_of(model)))
}

/// The key of the group of the tree that holds an item, its product left out: its Feature, for a Scenario, e.g.
/// `contexts/payment/verification/UC-TAB-2.feature`; else the group of the items of its folder, e.g. `normative/pos`, or its folder.
fn tree_place(model: &Model, index: usize) -> String {
    match model.feature_of(index) {
        Some(feature) => feature_key(model, feature),
        None => model.place_of(index).to_string(),
    }
}

/// The key of a Feature in the tree, its product left out: the path of the group or the folder that holds its `.feature` file, and the
/// name of the file.
fn feature_key(model: &Model, feature: usize) -> String {
    let file = model.features[feature].file;
    let name = model.files[file].rsplit('/').next().unwrap_or_default();
    format!("{}/{name}", model.place_of_file(file))
}

/// A page of the history, with the scroll position it was left at.
#[derive(Clone, Debug)]
struct Entry {
    page: Page,
    scroll: f64,
}

/// Which way through the history: to the pages before, or to those after.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Direction {
    Back,
    Forward,
}

/// A move of `steps` through the history, from the stack `from` to `to`: the page shown goes on `to`, then each page passed over, so
/// that a step the other way returns through them in order; the page returned to comes back. None, and nothing moved, when `from` holds
/// fewer pages than the steps, or the steps are none.
fn travel(from: &mut Vec<Entry>, to: &mut Vec<Entry>, current: Entry, steps: usize) -> Option<Entry> {
    if steps == 0 || steps > from.len() {
        return None;
    }
    to.push(current);
    for _ in 1..steps {
        to.push(from.pop()?);
    }
    from.pop()
}

/// Where a page opens, when no tab has it: in the preview tab, as a click opens it; in a new regular tab, as Ctrl+click opens it; or,
/// as Back, Forward, a click on a tab, and a switch of products show it, in the preview tab, a tab that has it staying as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Opening {
    Preview,
    Regular,
    Show,
}

/// The tabs as they are made active, in order: the tab used last has the highest.
static USES: AtomicU64 = AtomicU64::new(1);

fn next_use() -> u64 {
    USES.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy)]
struct State {
    /// The products of the hub, as `watch` read them last.
    hub: Signal<Option<Arc<Hub>>>,
    /// The page of the active tab, which the tree, the header, and the panel follow.
    page: Signal<Page>,
    /// The tabs of the editor, never none, and the active one.
    tabs: Signal<Vec<state::EditorTab>>,
    active: Signal<usize>,
    back: Signal<Vec<Entry>>,
    forward: Signal<Vec<Entry>>,
    /// The page last left in each product, by its name, at its scroll position, which a switch to the product opens.
    left: Signal<BTreeMap<String, state::Left>>,
    /// The search of the tree: the text of Names, the filter; what it searches; and the text of Contents; no workset keeps them.
    filter: Signal<String>,
    search_by: Signal<SearchBy>,
    contents: Signal<String>,
    /// What matches the search by contents, by product, then by the item whose page shows it, found off the UI thread after a pause in
    /// the typing; and the text, in lower case, it was found for, which differs from the text typed while a search runs.
    found: Signal<Arc<HashMap<String, HashMap<usize, Found>>>>,
    found_for: Signal<String>,
    /// The items whose lines that match in Contents are folded, by their qualified IDs.
    folded: Signal<HashSet<String>>,
    /// The groups of the browser that are open, by their paths; every group starts closed.
    expanded: Signal<HashSet<String>>,
    /// The panel at the bottom, open on a tab, or closed.
    panel: Signal<Option<Tab>>,
    /// The filters of the panel: who answers the open questions, an empty name for none, and the texts of its two tabs.
    todo_who: Signal<Option<String>>,
    todo_text: Signal<String>,
    problem_text: Signal<String>,
    /// The `// TODO` mark last clicked in the panel: the qualified ID of the item that holds it, and its place among its marks.
    todo_focus: Signal<Option<(String, usize)>>,
    /// The place of the glossary that an inline link opened last: the glossary of its product, then the anchor of a term or of a section,
    /// e.g. `shop:glossary#course`.
    glossary_at: Signal<Option<String>>,
    /// The sections folded on the pages of items, and the paths on the pages of use cases, each by the key of its page and its id on the
    /// page, e.g. `shop:Order#sec-fields` or `shop:UC-3#path-2a`, kept while the window is open, so that a page shows again as it was left.
    sections: Signal<BTreeSet<String>>,
    /// The worksets, on the bar of the tree and in its menu, with the one shown, whose items and groups the tree shows.
    worksets: Signal<state::Worksets>,
    /// Starred, the one set of stars: the items, by their qualified IDs, and the groups, by their paths, which show whole; and
    /// whether the tree shows only what is starred.
    stars: Signal<BTreeSet<String>>,
    star_groups: Signal<BTreeSet<String>>,
    starred_only: Signal<bool>,
    /// The look, the appearance, and the colours of the folder icons.
    settings: Signal<Settings>,
    /// The sizes that the sashes set, and the sash being dragged, if any.
    layout: Signal<state::Layout>,
    sash: Signal<Option<SashDrag>>,
    /// The notification at the bottom right, if any.
    notice: Signal<Option<Notice>>,
    /// The folders and the files of projects read so far, by their paths, each read when first shown, off the UI thread, and dropped
    /// when it changes, so that it is read again; and those being read.
    files: Signal<HashMap<PathBuf, Loaded>>,
    loading: Signal<HashSet<PathBuf>>,
    /// The folders and the files that match the search by names, and the files whose text matches the search by contents, found so far.
    by_name: Memo<Arc<search::FileFound>>,
    by_text: Signal<Arc<search::FileFound>>,
    /// Whether the files of the projects of a workspace are being listed, as after opening, which the search of files waits for.
    listing: Memo<bool>,
    /// The line of a file that a line found opens at: the key of the page of the file, the number of the line, and the text searched.
    file_line: Signal<Option<(String, usize, String)>>,
}

/// A folder or a file of a project, as it was read: its entries, its text, or why it was not read.
#[derive(Clone, Debug, PartialEq)]
enum Loaded {
    Dir(Arc<Vec<ws::Entry>>),
    /// Its text, and the lines of it colored by its language, as HTML, when its language is known
    File(Arc<ws::FileText>, Option<Arc<str>>),
    Failed(String),
}

/// What the window has open, beside its State: its menus, the dialog of a workset, the palette of Open on Remote From…, and what a drag
/// moves, a workset or a tab, with where it would go.
#[derive(Clone, Copy)]
struct Controls {
    /// The menu Worksets, open at a point of the window.
    menu: Signal<Option<(f64, f64)>>,
    /// The menu of a right click: the workset, and the point of the window clicked.
    actions: Signal<Option<(At, f64, f64)>>,
    dialog: Signal<Option<Dialog>>,
    /// The workset pressed, which a drag moves; it shows as dragged only once over another place.
    dragged: Signal<Option<(Place, usize)>>,
    /// Where the workset dragged would go: before a workset, or at the end of a place.
    over: Signal<Option<(Place, Option<usize>)>>,
    /// The Manage menu of the gear, open, and its submenu Themes, open.
    manage: Signal<bool>,
    themes: Signal<bool>,
    /// The menu of the switch of the product shown, open at a point of the window.
    products: Signal<Option<(f64, f64)>>,
    /// The list of the history, Back or Forward, open under its button, at the left of the button.
    history: Signal<Option<(Direction, f64)>>,
    /// The menu of a right click, on the page or on a row of the tree, and its submenu Open on Remote (Web), open.
    context: Signal<Option<ContextMenu>>,
    remote: Signal<bool>,
    /// The palette of Open on Remote From…, open.
    picker: Signal<Option<Picker>>,
    /// The tab pressed, which a drag moves, and the tab it is over, by their positions.
    tab_drag: Signal<Option<(usize, Option<usize>)>>,
}

impl Controls {
    fn close_menus(mut self) {
        if self.menu.peek().is_some() {
            self.menu.set(None);
        }
        if self.actions.peek().is_some() {
            self.actions.set(None);
        }
        if *self.manage.peek() {
            self.manage.set(false);
        }
        if *self.themes.peek() {
            self.themes.set(false);
        }
        if self.products.peek().is_some() {
            self.products.set(None);
        }
        if self.history.peek().is_some() {
            self.history.set(None);
        }
        if self.context.peek().is_some() {
            self.context.set(None);
        }
        if *self.remote.peek() {
            self.remote.set(false);
        }
    }

    fn end_drag(mut self) {
        if self.tab_drag.peek().is_some() {
            self.tab_drag.set(None);
        }
        if self.dragged.peek().is_some() {
            self.dragged.set(None);
        }
        if self.over.peek().is_some() {
            self.over.set(None);
        }
    }
}

/// The sashes: between the side bar and the editor, and between the editor and the panel.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sash {
    Side,
    Panel,
}

/// A sash being dragged: where the pointer started, on the axis of the sash, and, once measured on the page, the size its part started
/// from and the largest it may take.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SashDrag {
    sash: Sash,
    from: f64,
    size: Option<(f64, f64)>,
}

/// The least a side bar, a panel, and the editor above a panel may take, and the width of a sash, in pixels of the page.
const SIDEBAR_MIN: f64 = 170.0;
const PANEL_MIN: f64 = 100.0;
const EDITOR_MIN: f64 = 160.0;
const SASH: f64 = 6.0;

/// The longest between the two presses of a double click, as Windows has it by default.
const DOUBLE_CLICK: Duration = Duration::from_millis(500);

/// The pause in the typing after which a search by contents begins, so that it begins when one stops, not between two keys.
const SEARCH_PAUSE: Duration = Duration::from_millis(300);

/// What a star stars: an item, by its qualified ID, or a group of the tree, by its path.
#[derive(Clone, Debug, PartialEq)]
enum Star {
    Item(String),
    Group(String),
    /// A page of the workspace, by its key: the Library, a rule set, a rule, a deliverable, or a project, kept among the items of
    /// Starred, `@hub:` before its key.
    Hub(String),
}

/// The tabs of the panel at the bottom.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tab {
    Todo,
    Problems,
    Output,
}

/// What the search of the tree searches: the IDs and the names of the items, or their text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchBy {
    #[default]
    Names,
    Contents,
}

impl State {
    /// Opens a page as a click on a row or a link does: in the preview tab, or in the tab that has it.
    fn open(self, page: Page) {
        self.open_as(page, 0.0, Opening::Preview);
    }

    /// Opens a page as a click asks: Ctrl+click in a new regular tab, a click in the preview tab; either goes to the tab that has it.
    fn click(self, event: &MouseEvent, page: Page) {
        let opening = if event.modifiers().ctrl() { Opening::Regular } else { Opening::Preview };
        self.open_as(page, 0.0, opening);
    }

    /// Opens a page: the page left goes on Back at its scroll position, Forward empties, and the page opened shows in its tab, or in
    /// the tab that `opening` asks for, at `top`; the page open again, by a second click or a double click, makes its preview tab a
    /// regular tab.
    fn open_as(self, page: Page, top: f64, opening: Opening) {
        if *self.page.peek() == page {
            if opening != Opening::Show {
                self.keep(*self.active.peek());
            }
            return;
        }
        spawn(async move {
            let scroll = page_scroll().await;
            let mut state = self;
            let current = state.page.peek().clone();
            state.leave(&current, scroll);
            state.back.write().push(Entry { page: current, scroll });
            state.forward.write().clear();
            state.place(page, top, opening);
        });
    }

    /// Makes a page the page of the active tab: the tab that has it, a regular one too, once a click asks for it again; else the
    /// preview tab, which takes it, at `top`, unless a regular tab is asked for; else a new tab, after the active one. The tab shows at
    /// its scroll position.
    fn place(mut self, page: Page, top: f64, opening: Opening) {
        let mut tabs = self.tabs.write();
        let at = match tabs.iter().position(|tab| tab.page == page) {
            Some(at) => {
                if opening != Opening::Show {
                    tabs[at].preview = false;
                }
                at
            }
            None => match tabs.iter().position(|tab| tab.preview).filter(|_| opening != Opening::Regular) {
                Some(at) => {
                    tabs[at].page = page.clone();
                    tabs[at].scroll = top;
                    at
                }
                // A new tab after the active one, but after the tabs pinned, which stay together at the left
                None => {
                    let pinned = tabs.iter().take_while(|tab| tab.pinned).count();
                    let at = (*self.active.peek() + 1).max(pinned).min(tabs.len());
                    tabs.insert(at, state::EditorTab { page: page.clone(), scroll: top, preview: opening != Opening::Regular, pinned: false, used: 0 });
                    at
                }
            },
        };
        tabs[at].used = next_use();
        let top = tabs[at].scroll;
        drop(tabs);
        self.active.set(at);
        self.page.set(page);
        scroll_page_to(top);
    }

    /// Keeps a page left: its scroll position in its tab, and it as the page last left in its product, which a switch to the product
    /// opens when no tab has the product.
    fn leave(mut self, page: &Page, scroll: f64) {
        let active = *self.active.peek();
        if let Some(tab) = self.tabs.write().get_mut(active).filter(|tab| tab.page == *page) {
            tab.scroll = scroll;
        }
        let product = product_of(page);
        if !product.is_empty() {
            self.left.write().insert(product.to_string(), state::Left { page: page.clone(), scroll });
        }
    }

    /// Makes a tab a regular tab, as a double click on it, or a second click on its item, does.
    fn keep(mut self, at: usize) {
        if let Some(tab) = self.tabs.write().get_mut(at).filter(|tab| tab.preview) {
            tab.preview = false;
        }
    }

    /// Closes a tab, but the last one; closing the active tab is a step of the history, to the tab used before it.
    fn close_tab(self, at: usize) {
        let mut state = self;
        if state.tabs.peek().len() < 2 || at >= state.tabs.peek().len() {
            return;
        }
        let active = *state.active.peek();
        if at != active {
            state.tabs.write().remove(at);
            if at < active {
                state.active.set(active - 1);
            }
            return;
        }
        spawn(async move {
            let scroll = page_scroll().await;
            let current = state.page.peek().clone();
            state.leave(&current, scroll);
            state.back.write().push(Entry { page: current, scroll });
            state.forward.write().clear();
            let next = {
                let mut tabs = state.tabs.write();
                tabs.remove(at);
                tabs.iter().enumerate().max_by_key(|(_, tab)| tab.used).map_or(0, |(next, _)| next)
            };
            let page = state.tabs.peek()[next].page.clone();
            state.place(page, 0.0, Opening::Show);
        });
    }

    /// Pins the tab `at`, or unpins it, as VS Code does, the active tab staying the one it was.
    fn set_pinned(self, at: usize, pinned: bool) {
        self.rearrange(|tabs| pin_tab(tabs, at, pinned));
    }

    /// Moves a tab dragged onto another, the active tab staying the one it was.
    fn move_tab(self, from: usize, to: usize) {
        self.rearrange(|tabs| move_tab(tabs, from, to));
    }

    /// Changes the order of the tabs, and keeps the active one active, wherever it went: a tab is known by its page (Tab-BR-1).
    fn rearrange(mut self, change: impl FnOnce(&mut Vec<state::EditorTab>)) {
        let mut tabs = self.tabs.write();
        let shown = tabs.get(*self.active.peek()).map(|tab| tab.page.clone());
        change(&mut tabs);
        let active = shown.and_then(|shown| tabs.iter().position(|tab| tab.page == shown)).unwrap_or(0);
        drop(tabs);
        self.active.set(active);
    }

    /// Closes the tabs around the tab `at`, from its menu: Close Others, every tab but it, or Close to the Right, those after it; the tabs
    /// pinned stay, as in VS Code. When the active tab goes, that is a step of the history, as closing it alone is, to the tab `at`, as
    /// VS Code shows the tab of its menu.
    fn close_around(self, at: usize, around: Around) {
        let mut state = self;
        let pinned: Vec<bool> = state.tabs.peek().iter().map(|tab| tab.pinned).collect();
        let active = *state.active.peek();
        let Some((kept, stays)) = closing(&pinned, active, at, around) else { return };
        let keep = move |tabs: &mut Vec<state::EditorTab>| {
            let mut position = 0;
            tabs.retain(|_| {
                let kept = kept.contains(&position);
                position += 1;
                kept
            });
        };
        if let Some(active) = stays {
            keep(&mut state.tabs.write());
            state.active.set(active);
            return;
        }
        spawn(async move {
            let scroll = page_scroll().await;
            let current = state.page.peek().clone();
            state.leave(&current, scroll);
            state.back.write().push(Entry { page: current, scroll });
            state.forward.write().clear();
            let page = state.tabs.peek()[at].page.clone();
            keep(&mut state.tabs.write());
            state.place(page, 0.0, Opening::Show);
        });
    }

    /// Puts a page in place of the page of the active tab, with no step of the history: the page that `--open` names more exactly, or
    /// the one that the hub names by its name.
    fn replace_active(mut self, page: Page) {
        let active = *self.active.peek();
        if let Some(tab) = self.tabs.write().get_mut(active) {
            tab.page = page.clone();
        }
        self.page.set(page);
    }

    fn go_back(self) {
        self.go(Direction::Back, 1);
    }

    fn go_forward(self) {
        self.go(Direction::Forward, 1);
    }

    /// Back or Forward by a number of steps, one, or more from the list of the history: the page left goes on the other stack at its
    /// scroll position, with the pages passed over, and the page returned to shows in its tab, or in the preview tab, where it was left.
    fn go(self, direction: Direction, steps: usize) {
        let (mut from, mut to) = match direction {
            Direction::Back => (self.back, self.forward),
            Direction::Forward => (self.forward, self.back),
        };
        spawn(async move {
            let scroll = page_scroll().await;
            let state = self;
            let current = state.page.peek().clone();
            let Some(entry) = travel(&mut from.write(), &mut to.write(), Entry { page: current.clone(), scroll }, steps) else { return };
            state.leave(&current, scroll);
            state.place(entry.page, entry.scroll, Opening::Show);
        });
    }

    /// Closes a row, `own`, and every row under it, those whose keys begin with one of `under`; a section and a kind of the Library,
    /// open until closed, stay as they are, as Collapse all leaves them.
    fn collapse(self, own: Option<&str>, under: &[String]) {
        let mut expanded = self.expanded;
        expanded.write().retain(|key| key.starts_with(CLOSED) || (Some(key.as_str()) != own && !under.iter().any(|start| key.starts_with(start.as_str()))));
    }

    fn toggle(mut self, key: &str) {
        let mut expanded = self.expanded.write();
        if !expanded.remove(key) {
            expanded.insert(key.to_string());
        }
    }

    fn toggle_star(self, star: &Star) {
        let (mut set, key) = match star {
            Star::Item(qid) => (self.stars, qid.clone()),
            Star::Group(path) => (self.star_groups, path.clone()),
            Star::Hub(page) => (self.stars, format!("{HUB_STAR}{page}")),
        };
        let mut set = set.write();
        if !set.remove(&key) {
            set.insert(key);
        }
    }

    fn is_starred(&self, star: &Star) -> bool {
        match star {
            Star::Item(qid) => self.stars.read().contains(qid),
            Star::Group(path) => self.star_groups.read().contains(path),
            Star::Hub(page) => self.stars.read().contains(&format!("{HUB_STAR}{page}")),
        }
    }

    /// Starts to drag a sash from where the pointer is, on its axis; the size its part starts from, and the largest it may take, half
    /// the window for the side bar and all of the editor area but its least for the panel, are measured on the page a moment later.
    fn start_sash(self, sash: Sash, from: f64) {
        let mut drag = self.sash;
        drag.set(Some(SashDrag { sash, from, size: None }));
        spawn(async move {
            let measure = document::eval(
                "const body = document.querySelector('.body').getBoundingClientRect();
                const editor = document.querySelector('.editor').getBoundingClientRect();
                const panel = document.querySelector('.panel')?.getBoundingClientRect();
                return [body.width, editor.height, panel ? panel.height : 0];",
            );
            let Ok([width, height, panel]) = measure.join::<[f64; 3]>().await else { return };
            let size = match sash {
                Sash::Side => (self.layout.peek().sidebar.min(width / 2.0).max(SIDEBAR_MIN), width / 2.0),
                Sash::Panel => (panel, height - EDITOR_MIN - SASH),
            };
            let mut drag = drag.write();
            if let Some(current) = drag.as_mut()
                && current.sash == sash
            {
                current.size = Some(size);
            }
        });
    }

    /// Drags the sash to where the pointer is, within the sizes its part may take.
    fn drag_sash(self, x: f64, y: f64) {
        let Some(SashDrag { sash, from, size: Some((size, largest)) }) = *self.sash.peek() else { return };
        let mut layout = self.layout;
        match sash {
            Sash::Side => layout.write().sidebar = (size + x - from).min(largest).max(SIDEBAR_MIN),
            Sash::Panel => layout.write().panel = Some((size - (y - from)).min(largest).max(PANEL_MIN)),
        }
    }

    fn end_sash(self) {
        let mut drag = self.sash;
        drag.set(None);
    }

    /// Gives the part of a sash its default size back: the side bar its width, and the panel a third of the editor area; a drag that the
    /// first press of the double click started stops.
    fn reset_sash(self, sash: Sash) {
        self.end_sash();
        let mut layout = self.layout;
        match sash {
            Sash::Side => layout.write().sidebar = state::SIDEBAR,
            Sash::Panel => layout.write().panel = None,
        }
    }
}

/// The lists of the files of the projects, each a number of its own, so that one that ends after a later one is dropped.
static LISTS: AtomicU64 = AtomicU64::new(0);

/// Lists the folders and the files of the Scope of every project again, off the UI thread, in the scope of the window, which owns the
/// signals it sets.
fn reindex(hub: Signal<Option<Arc<Hub>>>, mut file_index: Signal<Option<Arc<search::FileIndex>>>) {
    let Some(workspace) = hub.peek().as_ref().and_then(|hub| hub.workspace.clone()) else {
        file_index.set(None);
        return;
    };
    let list = LISTS.fetch_add(1, Ordering::Relaxed) + 1;
    spawn(async move {
        let Ok(index) = tokio::task::spawn_blocking(move || search::index(&workspace)).await else { return };
        if LISTS.load(Ordering::Relaxed) == list && file_index.peek().as_deref() != Some(&index) {
            file_index.set(Some(Arc::new(index)));
        }
    });
}

/// A key of a folder of a project, `project/<p>/dir/<path>`, which has no page: the Scope of its project, and the rows of the tree
/// that open down to the folder, the folder too.
fn folder_scope(key: &str) -> Option<(String, Vec<String>)> {
    let rest = key.strip_prefix("project/")?;
    let (project, path) = rest.split_once("/dir/")?;
    let mut open = vec![hubtree::section_key("Projects"), hubtree::ws_key(&format!("project/{project}")), hubtree::ws_key(&format!("project/{project}/scope"))];
    let names: Vec<&str> = path.split('/').collect();
    for count in 1..=names.len() {
        open.push(hubtree::ws_key(&format!("project/{project}/dir/{}", names[..count].join("/"))));
    }
    Some((format!("project/{project}/scope"), open))
}

#[component]
pub fn App() -> Element {
    // What the last run left for this specification; --open wins over its page, which then opens at its top
    let saved = use_hook(saved_status);
    let opened = crate::OPEN.get().cloned();
    let hub = use_signal(|| None::<Arc<Hub>>);
    let first = first_product();
    // The tabs the last run left, or its page in the preview tab, as a build before the tabs left it; --open opens its page in the
    // tab that has it, or in the active tab, at its top
    let (start_tabs, start_active, start_open) = use_hook(|| {
        let mut tabs = saved.tabs.clone();
        if tabs.is_empty() {
            tabs.push(state::EditorTab { page: saved.page.clone(), scroll: saved.scroll, preview: true, pinned: false, used: 0 });
        }
        let mut active = saved.active_tab.min(tabs.len() - 1);
        // A folder has no page: a tab of one, left by an older build, shows the Scope of its project, once
        let was = tabs[active].page.clone();
        for tab in tabs.iter_mut() {
            if let Page::Hub(key) = &tab.page
                && let Some((scope, _)) = folder_scope(key)
            {
                tab.page = Page::Hub(scope);
            }
        }
        let shown_page = match &was {
            Page::Hub(key) => folder_scope(key).map_or(was.clone(), |(scope, _)| Page::Hub(scope)),
            other => other.clone(),
        };
        let mut seen: Vec<Page> = Vec::new();
        tabs.retain(|tab| {
            let first = !seen.contains(&tab.page);
            seen.push(tab.page.clone());
            first
        });
        active = tabs.iter().position(|tab| tab.page == shown_page).unwrap_or(0);
        let mut start_open: Vec<String> = Vec::new();
        // The tabs pinned first, in their order, as a state written by hand may not have them; the active tab where it went
        let shown = tabs[active].page.clone();
        tabs.sort_by_key(|tab| !tab.pinned);
        active = tabs.iter().position(|tab| tab.page == shown).unwrap_or(0);
        if let Some(key) = &opened {
            // A page of the workspace by its place, e.g. `library/code-rules/python#CR-2` or `project/uspecsui`; else an item of a product
            let hub_page = ["library", "deliverable/", "project/"].iter().any(|start| key.starts_with(start));
            // A folder, which has no page, the Scope of its project, the folder open in the tree
            let page = match folder_scope(key) {
                Some((scope, open)) => {
                    start_open = open;
                    Page::Hub(scope)
                }
                None if hub_page => Page::Hub(key.clone()),
                None => Page::Item(hub::qualify(key, &first)),
            };
            match tabs.iter().position(|tab| tab.page == page) {
                Some(at) => active = at,
                None => tabs[active].page = page,
            }
            tabs[active].scroll = 0.0;
        }
        for tab in tabs.iter_mut() {
            tab.used = next_use();
        }
        tabs[active].used = next_use();
        (tabs, active, start_open)
    });
    let page = use_signal(|| start_tabs[start_active].page.clone());
    let tabs = use_signal(|| start_tabs.clone());
    let active = use_signal(|| start_active);
    let back = use_signal(Vec::<Entry>::new);
    let forward = use_signal(Vec::<Entry>::new);
    let left = use_signal(|| saved.left.clone());
    let filter = use_signal(|| saved.filter.clone());
    let search_by = use_signal(|| saved.search.by);
    let contents = use_signal(|| saved.search.contents.clone());
    let found = use_signal(|| Arc::new(HashMap::<String, HashMap<usize, Found>>::new()));
    let found_for = use_signal(String::new);
    let folded = use_signal(HashSet::<String>::new);
    let expanded = use_signal(|| saved.expanded.iter().chain(&start_open).cloned().collect::<HashSet<String>>());
    let panel = use_signal(|| saved.panel.tab);
    let todo_who = use_signal(|| saved.panel.who.clone());
    let todo_text = use_signal(|| saved.panel.todo_text.clone());
    let problem_text = use_signal(|| saved.panel.problem_text.clone());
    let todo_focus = use_signal(|| None::<(String, usize)>);
    let glossary_at = use_signal(|| None::<String>);
    let sections = use_signal(BTreeSet::<String>::new);
    // The stars of 0.3.0 stay, Starred; the worksets of the build whose worksets had stars of their own keep them as their items, and
    // the stars of its default set go back to Starred
    let (sets, before) = saved.worksets.clone().current();
    let before = before.unwrap_or_default();
    let worksets = use_signal(|| sets.clone());
    let stars = use_signal(|| saved.stars.iter().chain(&before.items).cloned().collect::<BTreeSet<String>>());
    let star_groups = use_signal(|| saved.star_groups.iter().chain(&before.groups).cloned().collect::<BTreeSet<String>>());
    let starred_only = use_signal(|| saved.starred_only);
    let settings = use_signal(|| crate::SETTINGS.get().copied().unwrap_or_default());
    let layout = use_signal(|| crate::SAVED.get().map(|saved| saved.layout).unwrap_or_default());
    let sash = use_signal(|| None::<SashDrag>);
    let notice = use_signal(|| None::<Notice>);
    let files = use_signal(HashMap::<PathBuf, Loaded>::new);
    let loading = use_signal(HashSet::<PathBuf>::new);
    let file_index = use_signal(|| None::<Arc<search::FileIndex>>);
    let file_changes = use_signal(|| 0u64);
    let by_name = use_memo(move || {
        let text = filter.read().to_lowercase();
        match (*file_index.read()).clone() {
            Some(index) if *search_by.read() == SearchBy::Names && !text.is_empty() => Arc::new(search::by_name(&index, &text)),
            _ => Arc::new(search::FileFound::default()),
        }
    });
    let by_text = use_signal(|| Arc::new(search::FileFound::default()));
    let listing = use_memo(move || file_index.read().is_none() && hub.read().as_ref().is_some_and(|hub| hub.workspace.is_some()));
    let file_line = use_signal(|| None::<(String, usize, String)>);
    let state = use_context_provider(|| State {
        hub,
        page,
        tabs,
        active,
        back,
        forward,
        left,
        filter,
        search_by,
        contents,
        found,
        found_for,
        folded,
        expanded,
        panel,
        todo_who,
        todo_text,
        problem_text,
        todo_focus,
        glossary_at,
        sections,
        worksets,
        stars,
        star_groups,
        starred_only,
        settings,
        layout,
        sash,
        notice,
        files,
        loading,
        by_name,
        by_text,
        listing,
        file_line,
    });
    let controls = use_context_provider(|| Controls {
        menu: Signal::new(None),
        dialog: Signal::new(None),
        actions: Signal::new(None),
        dragged: Signal::new(None),
        over: Signal::new(None),
        manage: Signal::new(false),
        themes: Signal::new(false),
        products: Signal::new(None),
        history: Signal::new(None),
        context: Signal::new(None),
        remote: Signal::new(false),
        picker: Signal::new(None),
        tab_drag: Signal::new(None),
    });
    // The scroll position of the page as it scrolls, for the state saved, and the one to restore once the model is read
    let scroll = use_signal(|| start_tabs[start_active].scroll);
    let mut restore = use_signal(|| Some(start_tabs[start_active].scroll));
    use_saver(state, scroll);
    // The errors of the JavaScript of the page, and the promises it does not handle, to the log
    use_hook(move || {
        spawn(async move {
            let mut errors = document::eval(
                r#"
                window.addEventListener('error', (event) => dioxus.send(`${event.message} at ${event.filename || 'the page'}:${event.lineno || 0}`));
                window.addEventListener('unhandledrejection', (event) => dioxus.send(`a promise not handled: ${event.reason}`));
                await new Promise(() => {});
                "#,
            );
            while let Ok(message) = errors.recv::<String>().await {
                tracing::error!(target: "page", "{message}");
            }
        });
    });
    // The keys of Back and Forward of the system, and Escape, which closes the menus and the dialog of the worksets, wherever the focus is
    use_hook(move || {
        spawn(async move {
            let (back, forward) = (HISTORY_KEYS.back_test, HISTORY_KEYS.forward_test);
            let mut keys = document::eval(&format!(
                r#"
                window.addEventListener('keydown', (event) => {{
                    if ({back}) {{ event.preventDefault(); dioxus.send('back'); }}
                    if ({forward}) {{ event.preventDefault(); dioxus.send('forward'); }}
                    if (event.key === 'Escape') {{ dioxus.send('escape'); }}
                }});
                await new Promise(() => {{}});
                "#
            ));
            while let Ok(key) = keys.recv::<String>().await {
                match key.as_str() {
                    "back" => state.go_back(),
                    "forward" => state.go_forward(),
                    "escape" => {
                        controls.close_menus();
                        let mut dialog = controls.dialog;
                        dialog.set(None);
                        let mut picker = controls.picker;
                        picker.set(None);
                    }
                    _ => {}
                }
            }
        });
    });
    // Find in the page, Ctrl+F, and the search of the tree by contents, Ctrl+Shift+F
    find::use_find(state);
    use_hook(move || {
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<Arc<Hub>>();
        let (changes, mut changed) = tokio::sync::mpsc::unbounded_channel::<Vec<PathBuf>>();
        let root = crate::ROOT.get().cloned().expect("ROOT is set before launch");
        std::thread::spawn(move || crate::watch::run(root, sender, changes));
        // A folder or a file of a project that changed is read again, a folder when what it holds changed
        let mut files = files;
        let mut file_changes = file_changes;
        spawn(async move {
            while let Some(paths) = changed.recv().await {
                // The list of the files again when one came or went, and a search by contents again when the text of one changed
                let index = (*file_index.peek()).clone();
                if let Some(index) = index {
                    let checked = paths.clone();
                    let (stale, touched) = tokio::task::spawn_blocking(move || (index.stale(&checked), index.touches(&checked))).await.unwrap_or((false, false));
                    if stale {
                        reindex(hub, file_index);
                    } else if touched {
                        *file_changes.write() += 1;
                    }
                }
                let stale: Vec<PathBuf> = {
                    let read = files.peek();
                    paths.iter().flat_map(|path| [Some(path.clone()), path.parent().map(Path::to_path_buf)]).flatten().filter(|path| read.contains_key(path)).collect()
                };
                if !stale.is_empty() {
                    let mut write = files.write();
                    for path in stale {
                        write.remove(&path);
                    }
                }
            }
        });
        let mut hub = hub;
        let mut notice = notice;
        spawn(async move {
            while let Some(next) = receiver.recv().await {
                // A product written in a version of the format newer than uspecsui reads says so once it is read, and again when its
                // version changes
                let version = |model: &Model| model.product.as_ref().and_then(|product| product.specshub.clone());
                let before = hub.peek().clone();
                let newer = next.products.iter().find(|model| {
                    let was = before.as_ref().map(|before| before.product(&name_of(model)).and_then(|model| version(model)));
                    version(model).as_deref().and_then(version_key) > version_key(SPECSHUB) && was != Some(version(model))
                });
                if let Some(model) = newer {
                    let (product, version) = (product_title(model), version(model).unwrap_or_default());
                    tracing::warn!("{product} is written in SpecsHub {version}; uspecsui reads {SPECSHUB}, and may miss what is new");
                    notice.set(Some(Notice::Format { product, version }));
                }
                hub.set(Some(next));
            }
        });
    });
    // The files of the projects listed again whenever the hub is read again, as a project or its Scope may have changed
    use_effect(move || {
        let _ = hub.read();
        reindex(hub, file_index);
    });
    // The search by contents, of the items and of the files: after a pause in the typing, off the UI thread, the files on threads of
    // their own, their results taken as they come; each change of the text, of the hub, of the files listed, or of their text, stopping
    // the search running; what the last search found stays until this one finds, so that the tree does not flicker as one types
    use_effect(move || {
        let text = contents.read().to_lowercase();
        let by = *search_by.read();
        let index = (*file_index.read()).clone();
        let searched_hub = (*hub.read()).clone();
        let _ = file_changes.read();
        let generation = search::GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
        let (mut by_text, mut found, mut found_for) = (by_text, found, found_for);
        if by != SearchBy::Contents || text.is_empty() {
            if !found.peek().is_empty() {
                found.set(Arc::new(HashMap::new()));
            }
            if !found_for.peek().is_empty() {
                found_for.set(String::new());
            }
        }
        let index = index.filter(|_| by == SearchBy::Contents && !text.is_empty());
        if index.is_none() && (!by_text.peek().projects.is_empty() || !by_text.peek().text.is_empty()) {
            by_text.set(Arc::new(search::FileFound::default()));
        }
        let Some(searched_hub) = searched_hub.filter(|_| by == SearchBy::Contents && !text.is_empty()) else { return };
        spawn(async move {
            tokio::time::sleep(SEARCH_PAUSE).await;
            if search::GENERATION.load(Ordering::Relaxed) != generation {
                return;
            }
            let mut batches = index.map(|index| {
                let (sender, batches) = tokio::sync::mpsc::unbounded_channel::<search::Batch>();
                let searched = text.clone();
                std::thread::spawn(move || search::by_contents(&index, &searched, generation, |batch| {
                    let _ = sender.send(batch);
                }));
                batches
            });
            // The items, on a thread of their own, while the files are searched
            let searched = text.clone();
            let items = tokio::task::spawn_blocking(move || {
                let started = Instant::now();
                let items: HashMap<String, HashMap<usize, Found>> = searched_hub.products.iter().map(|model| (name_of(model), search_contents(model, &searched))).collect();
                tracing::info!("searched the items of {} products for {searched:?} in {:.0} ms", searched_hub.products.len(), started.elapsed().as_secs_f64() * 1000.0);
                items
            })
            .await;
            if search::GENERATION.load(Ordering::Relaxed) != generation {
                return;
            }
            let Ok(items) = items else { return };
            // The files, whole, then what both found, at once, so that the tree is built once a search; what the last search found
            // stays until then
            let mut files = None;
            if let Some(batches) = batches.as_mut() {
                let mut found_files = search::FileFound::new(&text, generation);
                while let Some(batch) = batches.recv().await {
                    if search::GENERATION.load(Ordering::Relaxed) != generation {
                        return;
                    }
                    match batch {
                        search::Batch::Hits(hits) => found_files.take(hits),
                        search::Batch::Done { capped } => {
                            found_files.done = true;
                            found_files.capped = capped;
                            break;
                        }
                    }
                }
                if !found_files.done {
                    return;
                }
                files = Some(found_files);
            }
            if search::GENERATION.load(Ordering::Relaxed) != generation {
                return;
            }
            found.set(Arc::new(items));
            found_for.set(text.clone());
            if let Some(files) = files {
                by_text.set(Arc::new(files));
            }
        });
    });
    // The page opened, from a link, the browser, or --open: its groups open down to it, and it scrolls into view
    use_effect(move || {
        let page = state.page.read().clone();
        let Some(hub) = (*state.hub.read()).clone() else { return };
        // --open with the path of a folder, a group, or a Feature opens its page, and with `glossary` the glossary
        if let Page::Item(key) = &page
            && hub.item(key).is_none()
            && hub.resolve(key).is_some_and(|(model, path)| (path == GLOSSARY && model.glossary.is_some()) || find_group(&groups(model), path).is_some())
        {
            state.replace_active(Page::Collection(key.clone()));
            return;
        }
        // A tab whose product, item, folder, group, or Feature is gone, such as by a switch of the branch, is dropped, and the tab used
        // before it becomes active, or, with none left, the Product page of the first product; the Product page of the first product,
        // with nothing saved, takes its name, so that the switch of the tree names it
        let first = hub.products.first().map(|model| name_of(model)).unwrap_or_default();
        let named = |page: &Page| match page {
            Page::Product(name) if name.is_empty() => Page::Product(first.clone()),
            _ => page.clone(),
        };
        if state.tabs.peek().iter().any(|tab| !exists(&hub, &tab.page) || named(&tab.page) != tab.page) {
            let mut tabs = state.tabs;
            let mut tabs = tabs.write();
            tabs.retain(|tab| exists(&hub, &tab.page));
            let mut seen: Vec<Page> = Vec::new();
            tabs.retain_mut(|tab| {
                tab.page = named(&tab.page);
                let again = seen.contains(&tab.page);
                seen.push(tab.page.clone());
                !again
            });
            if tabs.is_empty() {
                tabs.push(state::EditorTab { page: Page::Product(first.clone()), scroll: 0.0, preview: true, pinned: false, used: next_use() });
            }
            let at = tabs
                .iter()
                .position(|tab| tab.page == named(&page))
                .unwrap_or_else(|| tabs.iter().enumerate().max_by_key(|(_, tab)| tab.used).map_or(0, |(at, _)| at));
            let (next, top) = (tabs[at].page.clone(), tabs[at].scroll);
            drop(tabs);
            let mut active = state.active;
            active.set(at);
            if next != page {
                let mut current = state.page;
                current.set(next);
                if !exists(&hub, &page) {
                    restore.write().take();
                    scroll_page_to(top);
                }
                return;
            }
        }
        // The page saved by the last run, once, at its scroll position
        if let Some(top) = restore.write().take() {
            scroll_page_to(top);
        }
        let mut expanded = state.expanded;
        // The groups down to it open, and the sections and the kinds of the Library down to it, closed by a key of their own, too
        let shown = reveal(&hub, &page);
        let missing: Vec<String> = shown.iter().filter(|key| !expanded.peek().contains(*key)).cloned().collect();
        let closed: Vec<String> = shown.iter().map(|key| format!("{CLOSED}{key}")).filter(|key| expanded.peek().contains(key)).collect();
        if !missing.is_empty() || !closed.is_empty() {
            let mut expanded = expanded.write();
            expanded.extend(missing);
            for key in closed {
                expanded.remove(&key);
            }
        }
        let _ = document::eval("setTimeout(() => document.querySelector('.browser .sh-row.sel')?.scrollIntoView({ block: 'nearest' }), 60);");
    });
    // The sizes that the sashes set, as the page reads them: the panel takes a third of the editor area until its sash is dragged
    let sizes = *state.layout.read();
    let panel_height = sizes.panel.map(|height| format!("--panel-h: {height}px")).unwrap_or_default();
    let dragged = *state.sash.read();

    rsx! {
        div {
            class: "app",
            // The back and forward buttons of a mouse; a workset dragged and let go of anywhere else stays where it was; a sash let go of
            // before the cover of its drag is drawn stops there
            onmouseup: move |event| {
                match event.trigger_button() {
                    Some(MouseButton::Fourth) => state.go_back(),
                    Some(MouseButton::Fifth) => state.go_forward(),
                    _ => {}
                }
                controls.end_drag();
                if state.sash.peek().is_some() {
                    state.end_sash();
                }
            },
            // A click anywhere else closes the menu Worksets and the menu of a right click
            onclick: move |_| controls.close_menus(),
            Header {}
            // The Activity Bar, then the side bar and its sash, unless the Specifications Hub icon hid them, then the editor
            div { class: if sizes.sidebar_hidden { "body bare" } else { "body" }, style: "--sidebar-w: {sizes.sidebar}px",
                ActivityBar {}
                if !sizes.sidebar_hidden {
                    nav { class: "browser", Browser {} }
                    SashHandle { sash: Sash::Side }
                }
                div { class: "editor", style: "{panel_height}",
                    EditorTabs {}
                    // A right click on the page shows its menu, Back and Forward; with Shift, the menu of the webview, as a browser lets
                    // it, which a debug build has, with Inspect Element
                    main {
                        class: "page",
                        oncontextmenu: move |event| {
                            if event.modifiers().shift() {
                                return;
                            }
                            event.prevent_default();
                            let (page, point) = (state.page.peek().clone(), event.client_coordinates());
                            open_context(controls, point.x, point.y, page, MenuOn::Page);
                        },
                        PageView {}
                    }
                    Panel {}
                }
            }
            // While a sash drags, a cover over the window takes the pointer, so that nothing under it hovers or selects; a button let go
            // of outside the window ends the drag when the pointer comes back
            if let Some(drag) = dragged {
                div {
                    class: if drag.sash == Sash::Side { "sash-cover ew" } else { "sash-cover ns" },
                    onmousemove: move |event| {
                        if !event.held_buttons().contains(MouseButton::Primary) {
                            state.end_sash();
                            return;
                        }
                        let at = event.client_coordinates();
                        state.drag_sash(at.x, at.y);
                    },
                    onmouseup: move |_| state.end_sash(),
                }
            }
            WorksetActions {}
            HistoryMenu {}
            PageMenu {}
            WorksetDialog {}
            RemotePicker {}
            ManageMenu {}
            Notification {}
        }
    }
}

/// The scroll position of the page on the right.
async fn page_scroll() -> f64 {
    document::eval("return document.querySelector('main.page')?.scrollTop ?? 0;").join::<f64>().await.unwrap_or(0.0)
}

/// Scrolls the page on the right to a position, once the page has been drawn.
fn scroll_page_to(top: f64) {
    let _ = document::eval(&format!("setTimeout(() => {{ const page = document.querySelector('main.page'); if (page) page.scrollTop = {top}; }}, 50);"));
}

/// The groups of the browser down to a page: the folder, the group, or the Feature of an item, and those that hold it.
fn reveal(hub: &Hub, page: &Page) -> Vec<String> {
    let (model, path) = match page {
        Page::Item(key) => match hub.item(key) {
            Some((model, index)) => (model, tree_place(model, model.top(index))),
            None => return Vec::new(),
        },
        Page::Collection(key) => match hub.resolve(key) {
            Some((model, path)) => (model, path.to_string()),
            None => return Vec::new(),
        },
        Page::Product(name) => return vec![section_key("Products"), product_key(name)],
        Page::Hub(key) => return hub_reveal(hub, key),
    };
    let name = name_of(model);
    let mut keys = vec![section_key("Products"), product_key(&name)];
    let mut prefix = String::new();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(part);
        keys.push(format!("{name}:{prefix}"));
    }
    keys
}

/// The product shown, in the tree, the panel, and the header: the product of the page open, or the first, while the page names none
/// of the hub.
fn shown_product<'a>(hub: &'a Hub, page: &Page) -> Option<&'a Arc<Model>> {
    hub.product(product_of(page)).or_else(|| hub.products.first())
}

/// The product of a page, by its name.
fn product_of(page: &Page) -> &str {
    match page {
        Page::Product(name) => name,
        Page::Item(key) | Page::Collection(key) => hub::split(key).0,
        Page::Hub(_) => "",
    }
}

/// Whether a page is still in the hub: its product, its item, or its folder, group, or Feature.
fn exists(hub: &Hub, page: &Page) -> bool {
    match page {
        Page::Product(name) => hub.product(name).is_some(),
        Page::Item(key) => hub.item(key).is_some(),
        Page::Hub(key) => hub.workspace.as_ref().is_some_and(|workspace| workspace.place(key).is_some()),
        Page::Collection(key) => {
            hub.resolve(key).is_some_and(|(model, path)| (path == GLOSSARY && model.glossary.is_some()) || find_group(&groups(model), path).is_some())
        }
    }
}

/// The name of the first product of the hub, which a key that names no product, as a build of one product kept them, is of.
fn first_product() -> String {
    let root = crate::ROOT.get().expect("ROOT is set before launch");
    hub::products(root).first().and_then(|folder| folder.file_name()).map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// The keys of a status that name no product, as a build of one product kept them, with the first product before them.
fn qualify_status(status: &mut state::Status, first: &str) {
    let qualify = |keys: &mut Vec<String>| {
        for key in keys.iter_mut() {
            *key = if key == PRODUCT_KEY { product_key(first) } else { hub::qualify(key, first) };
        }
    };
    qualify(&mut status.expanded);
    qualify(&mut status.stars);
    qualify(&mut status.star_groups);
    for set in status.worksets.bar.iter_mut().chain(status.worksets.menu.iter_mut()) {
        qualify(&mut set.items);
        qualify(&mut set.groups);
    }
    status.page = match &status.page {
        Page::Item(key) => Page::Item(hub::qualify(key, first)),
        Page::Collection(key) => Page::Collection(hub::qualify(key, first)),
        Page::Product(name) => Page::Product(name.clone()),
        Page::Hub(key) => Page::Hub(key.clone()),
    };
}

/// A sash: the gap between two parts, dragged to resize them, and double-clicked to give them their default size back.
#[component]
fn SashHandle(sash: Sash) -> Element {
    let state = use_context::<State>();
    let dragging = state.sash.read().is_some_and(|drag| drag.sash == sash);
    // When it was last pressed: the second press of a double click, since the cover of the drag that the first one starts takes the
    // double click from the sash
    let mut pressed = use_signal(|| None::<Instant>);
    let (class, orientation, label) = match sash {
        Sash::Side => ("sh-sash v", "vertical", "Resize the side bar"),
        Sash::Panel => ("sh-sash h", "horizontal", "Resize the panel"),
    };
    rsx! {
        div {
            class: if dragging { "{class} on" } else { "{class}" },
            role: "separator",
            "aria-orientation": orientation,
            "aria-label": label,
            onmousedown: move |event| {
                if event.trigger_button() != Some(MouseButton::Primary) {
                    return;
                }
                // No text is selected as it drags
                event.prevent_default();
                let now = Instant::now();
                let last = *pressed.peek();
                if last.is_some_and(|last| now - last < DOUBLE_CLICK) {
                    pressed.set(None);
                    state.reset_sash(sash);
                    return;
                }
                pressed.set(Some(now));
                let at = event.client_coordinates();
                state.start_sash(sash, if sash == Sash::Side { at.x } else { at.y });
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn travelled() {
        let entry = |name: &str, scroll: f64| Entry { page: Page::Item(format!("shop:{name}")), scroll };
        let names = |stack: &[Entry]| stack.iter().map(|entry| entry.page.clone()).collect::<Vec<_>>();
        let page = |name: &str| Page::Item(format!("shop:{name}"));

        // A, B, C seen before D: three steps back go to A, and B, C, D wait on Forward, B the next
        let mut back = vec![entry("A", 1.0), entry("B", 2.0), entry("C", 3.0)];
        let mut forward = Vec::new();
        let to = travel(&mut back, &mut forward, entry("D", 4.0), 3).expect("A");
        assert_eq!((to.page, to.scroll), (page("A"), 1.0));
        assert!(back.is_empty());
        assert_eq!(names(&forward), [page("D"), page("C"), page("B")]);

        // One step forward from A is B, and its scroll is kept
        let to = travel(&mut forward, &mut back, entry("A", 5.0), 1).expect("B");
        assert_eq!((to.page, to.scroll), (page("B"), 2.0));
        assert_eq!(names(&back), [page("A")]);
        assert_eq!(names(&forward), [page("D"), page("C")]);

        // More steps than pages, or none, move nothing
        assert!(travel(&mut back, &mut forward, entry("B", 0.0), 2).is_none());
        assert!(travel(&mut back, &mut forward, entry("B", 0.0), 0).is_none());
        assert_eq!(names(&back), [page("A")]);
        assert_eq!(names(&forward), [page("D"), page("C")]);
    }
}
