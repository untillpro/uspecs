//! The window: the model browser on the left, with every product of the hub, and the page of the selected item on the right, with
//! what it links and what links it.
//!
//! The UI only reads snapshots of the hub that `watch` sends; nothing here reads a file. A page, a star, a workset, and a group of the
//! tree name their product first, `shop:UC-3`, and the pages of a product are drawn from its model alone.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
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

/// The tokens, the type, and the components of the design system, then the layout of the app on them, in the head of the page.
pub const TOKENS: &str = include_str!("uspecsui.css");
pub const CSS: &str = include_str!("style.css");

/// What the right side shows: the Product page of a product, by its name, the first for an empty name; an item by its key, `shop:UC-3`;
/// or a folder, a group, or a Feature by its product and its path, `shop:actors/guests` or `shop:normative/pos`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    Product(String),
    Item(String),
    Collection(String),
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

/// Which tabs a menu of a tab closes around it: every other one, or those to its right.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Around {
    Others,
    Right,
}

/// What closing around the tab `at` leaves, of the tabs whose pins `pinned` gives, `active` the active one: the positions of the tabs
/// kept, in order, the tabs pinned among them, and the position among them of the active tab when it stays; none when the tab `at` is
/// no tab, or nothing would close.
fn closing(pinned: &[bool], active: usize, at: usize, around: Around) -> Option<(Vec<usize>, Option<usize>)> {
    let count = pinned.len();
    let closes = |position: usize| position != at && !pinned[position] && (around == Around::Others || position > at);
    if at >= count || !(0..count).any(closes) {
        return None;
    }
    let kept: Vec<usize> = (0..count).filter(|&position| !closes(position)).collect();
    let stays = kept.iter().position(|&position| position == active);
    Some((kept, stays))
}

/// Pins the tab `at`, or unpins it: pinned, it is no preview, and goes after the tabs pinned; unpinned, first after them, so that the
/// tabs pinned stay together at the left.
fn pin_tab(tabs: &mut Vec<state::EditorTab>, at: usize, pinned: bool) {
    if tabs.get(at).is_none_or(|tab| tab.pinned == pinned) {
        return;
    }
    let mut tab = tabs.remove(at);
    tab.pinned = pinned;
    tab.preview &= !pinned;
    let end = tabs.iter().take_while(|tab| tab.pinned).count();
    tabs.insert(end, tab);
}

/// Moves the tab `from` to the place of the tab `to`: before it when it moves left, after it when it moves right; pinned when the tab
/// `to` is, as a tab dropped among the tabs pinned is pinned, and unpinned among the others, so that the tabs pinned stay together.
fn move_tab(tabs: &mut Vec<state::EditorTab>, from: usize, to: usize) {
    if from == to || from >= tabs.len() || to >= tabs.len() {
        return;
    }
    let pinned = tabs[to].pinned;
    let mut tab = tabs.remove(from);
    tab.pinned = pinned;
    tab.preview &= !pinned;
    tabs.insert(to, tab);
}

/// The keys of Back and Forward, as they are named, and as a keydown of the page is tested for them.
struct HistoryKeys {
    back: &'static str,
    forward: &'static str,
    back_test: &'static str,
    forward_test: &'static str,
}

/// On macOS, ⌘[ and ⌘], as Safari and Chrome have them there, where Alt+Left moves the caret by a word; the key by where it is, so that
/// a layout that types another character there keeps it.
#[cfg(target_os = "macos")]
const HISTORY_KEYS: HistoryKeys = HistoryKeys {
    back: "⌘[",
    forward: "⌘]",
    back_test: "event.metaKey && !event.altKey && !event.ctrlKey && event.code === 'BracketLeft'",
    forward_test: "event.metaKey && !event.altKey && !event.ctrlKey && event.code === 'BracketRight'",
};

/// Elsewhere, Alt+Left and Alt+Right, as Windows and its browsers have them.
#[cfg(not(target_os = "macos"))]
const HISTORY_KEYS: HistoryKeys = HistoryKeys {
    back: "Alt+Left",
    forward: "Alt+Right",
    back_test: "event.altKey && event.key === 'ArrowLeft'",
    forward_test: "event.altKey && event.key === 'ArrowRight'",
};

/// How long the button Back or Forward is held before it shows the list of the history, as in Chrome.
const HOLD: Duration = Duration::from_millis(500);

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
    /// What matches the search by contents, by product, then by the item whose page shows it; found again only when the hub or the
    /// text changes.
    found: Memo<Arc<HashMap<String, HashMap<usize, Found>>>>,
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

/// What a star stars: an item, by its qualified ID, or a group of the tree, by its path.
#[derive(Clone, Debug, PartialEq)]
enum Star {
    Item(String),
    Group(String),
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

    /// Shows another product: the tab last active in it; else the page last left in it, at its scroll position, while it is there,
    /// or its Product page, in the preview tab.
    fn switch(self, product: &str) {
        let tab = self.tabs.peek().iter().filter(|tab| product_of(&tab.page) == product).max_by_key(|tab| tab.used).map(|tab| tab.page.clone());
        if let Some(page) = tab {
            self.open_as(page, 0.0, Opening::Show);
            return;
        }
        let left = self.left.peek().get(product).cloned();
        let there = |left: &state::Left| self.hub.peek().as_ref().is_some_and(|hub| exists(hub, &left.page));
        match left.filter(there) {
            Some(left) => self.open_as(left.page, left.scroll, Opening::Show),
            None => self.open_as(Page::Product(product.to_string()), 0.0, Opening::Show),
        }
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

    fn toggle(mut self, key: &str) {
        let mut expanded = self.expanded.write();
        if !expanded.remove(key) {
            expanded.insert(key.to_string());
        }
    }

    fn toggle_star(self, star: &Star) {
        let (mut set, key) = match star {
            Star::Item(qid) => (self.stars, qid),
            Star::Group(path) => (self.star_groups, path),
        };
        let mut set = set.write();
        if !set.remove(key) {
            set.insert(key.clone());
        }
    }

    fn is_starred(&self, star: &Star) -> bool {
        match star {
            Star::Item(qid) => self.stars.read().contains(qid),
            Star::Group(path) => self.star_groups.read().contains(path),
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

#[component]
pub fn App() -> Element {
    // What the last run left for this specification; --open wins over its page, which then opens at its top
    let saved = use_hook(saved_status);
    let opened = crate::OPEN.get().cloned();
    let hub = use_signal(|| None::<Arc<Hub>>);
    let first = first_product();
    // The tabs the last run left, or its page in the preview tab, as a build before the tabs left it; --open opens its page in the
    // tab that has it, or in the active tab, at its top
    let (start_tabs, start_active) = use_hook(|| {
        let mut tabs = saved.tabs.clone();
        if tabs.is_empty() {
            tabs.push(state::EditorTab { page: saved.page.clone(), scroll: saved.scroll, preview: true, pinned: false, used: 0 });
        }
        let mut active = saved.active_tab.min(tabs.len() - 1);
        // The tabs pinned first, in their order, as a state written by hand may not have them; the active tab where it went
        let shown = tabs[active].page.clone();
        tabs.sort_by_key(|tab| !tab.pinned);
        active = tabs.iter().position(|tab| tab.page == shown).unwrap_or(0);
        if let Some(key) = &opened {
            let page = Page::Item(hub::qualify(key, &first));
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
        (tabs, active)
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
    let found = use_memo(move || {
        let hub = (*hub.read()).clone();
        let text = contents.read().to_lowercase();
        match hub {
            Some(hub) if *search_by.read() == SearchBy::Contents && !text.is_empty() => {
                Arc::new(hub.products.iter().map(|model| (name_of(model), search_contents(model, &text))).collect())
            }
            _ => Arc::new(HashMap::new()),
        }
    });
    let folded = use_signal(HashSet::<String>::new);
    let expanded = use_signal(|| saved.expanded.iter().cloned().collect::<HashSet<String>>());
    let panel = use_signal(|| saved.panel.tab);
    let todo_who = use_signal(|| saved.panel.who.clone());
    let todo_text = use_signal(|| saved.panel.todo_text.clone());
    let problem_text = use_signal(|| saved.panel.problem_text.clone());
    let todo_focus = use_signal(|| None::<(String, usize)>);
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
        folded,
        expanded,
        panel,
        todo_who,
        todo_text,
        problem_text,
        todo_focus,
        worksets,
        stars,
        star_groups,
        starred_only,
        settings,
        layout,
        sash,
        notice,
    });
    let controls = use_context_provider(|| WorksetControls {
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
    use_hook(move || {
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<Arc<Hub>>();
        let root = crate::ROOT.get().cloned().expect("ROOT is set before launch");
        std::thread::spawn(move || crate::watch::run(root, sender));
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
                    tracing::warn!("{product} is written in specshub {version}; uspecsui reads {SPECSHUB}, and may miss what is new");
                    notice.set(Some(Notice::Format { product, version }));
                }
                hub.set(Some(next));
            }
        });
    });
    // The page opened, from a link, the browser, or --open: its groups open down to it, and it scrolls into view
    use_effect(move || {
        let page = state.page.read().clone();
        let Some(hub) = (*state.hub.read()).clone() else { return };
        // --open with the path of a folder, a group, or a Feature opens its page
        if let Page::Item(key) = &page
            && hub.item(key).is_none()
            && hub.resolve(key).is_some_and(|(model, path)| find_group(&groups(model), path).is_some())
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
        let missing: Vec<String> = reveal(&hub, &page).into_iter().filter(|key| !expanded.peek().contains(key)).collect();
        if !missing.is_empty() {
            expanded.write().extend(missing);
        }
        let _ = document::eval("setTimeout(() => document.querySelector('.browser .selected')?.scrollIntoView({ block: 'nearest' }), 60);");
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
            // The Activity Bar, then the side bar and its sash, unless the Spec Hub icon hid them, then the editor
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
        Page::Product(_) => return Vec::new(),
    };
    let name = name_of(model);
    let mut keys = Vec::new();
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
    }
}

/// Whether a page is still in the hub: its product, its item, or its folder, group, or Feature.
fn exists(hub: &Hub, page: &Page) -> bool {
    match page {
        Page::Product(name) => hub.product(name).is_some(),
        Page::Item(key) => hub.item(key).is_some(),
        Page::Collection(key) => hub.resolve(key).is_some_and(|(model, path)| find_group(&groups(model), path).is_some()),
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
    };
}

// --- the state between runs

/// The status that a run saved for this specification, from this checkout or another of its repo, or none; with the folder, the repo,
/// and the path of now, which are its key when it is saved.
fn saved_status() -> state::Status {
    let root = crate::ROOT.get().expect("ROOT is set before launch");
    let (repo, path) = crate::REPO.get().cloned().flatten().map_or((None, String::new()), |(repo, path)| (Some(repo), path));
    let found = crate::SAVED.get().and_then(|saved| saved.status(root, repo.as_deref(), &path)).cloned();
    let mut status = state::Status { folder: root.clone(), repo, path, ..found.unwrap_or_default() };
    qualify_status(&mut status, &first_product());
    status
}

/// What the window saves between runs, and when.
#[derive(Clone, Copy)]
struct Saver {
    /// The status of the specification, as last changed.
    status: Signal<state::Status>,
    /// The window, with its position and its size as it was last neither maximized nor minimized.
    window: Signal<Option<state::Window>>,
    /// The sizes that the sashes set.
    layout: Signal<state::Layout>,
    /// The save that waits for the changes to stop.
    pending: Signal<Option<Task>>,
}

impl Saver {
    /// Saves about a second after the last change, so that a process killed loses little.
    fn schedule(mut self) {
        if let Some(task) = self.pending.take() {
            task.cancel();
        }
        let task = spawn(async move {
            tokio::time::sleep(Duration::from_secs(1)).await;
            self.save();
        });
        self.pending.set(Some(task));
    }

    fn save(mut self) {
        let window = window_bounds(&dioxus::desktop::window().window, *self.window.peek());
        self.window.set(window);
        state::save(window, *self.layout.peek(), &self.status.peek());
    }
}

/// Puts the window where the last run left it, before it shows, and saves the window and the status of the specification as they
/// change, and when the window closes.
fn use_saver(state: State, mut scroll: Signal<f64>) {
    let saved = crate::SAVED.get().and_then(|saved| saved.window);
    let status = use_signal(saved_status);
    let window = use_signal(|| {
        let desktop = dioxus::desktop::window();
        let window = &desktop.window;
        if let Some(saved) = saved {
            if !on_screen(window, saved) {
                center(window);
            }
            if saved.maximized {
                window.set_maximized(true);
            }
        }
        window_bounds(window, saved)
    });
    let pending = use_signal(|| None::<Task>);
    let saver = Saver { status, window, layout: state.layout, pending };
    // The page reports its scroll position as it scrolls, a moment after it stops
    use_hook(move || {
        spawn(async move {
            let mut tops = document::eval(
                r#"
                let timer;
                document.addEventListener('scroll', (event) => {
                    if (!event.target.matches?.('main.page')) return;
                    clearTimeout(timer);
                    timer = setTimeout(() => dioxus.send(event.target.scrollTop), 200);
                }, true);
                await new Promise(() => {});
                "#,
            );
            while let Ok(top) = tops.recv::<f64>().await {
                scroll.set(top);
            }
        });
    });
    use_effect(move || {
        let mut expanded: Vec<String> = state.expanded.read().iter().cloned().collect();
        expanded.sort();
        // The tabs, the active one at the scroll position of the page now
        let active_tab = *state.active.read();
        let mut tabs = state.tabs.read().clone();
        if let Some(tab) = tabs.get_mut(active_tab) {
            tab.scroll = *scroll.read();
        }
        let next = state::Status {
            folder: saver.status.peek().folder.clone(),
            repo: saver.status.peek().repo.clone(),
            path: saver.status.peek().path.clone(),
            page: state.page.read().clone(),
            scroll: *scroll.read(),
            expanded,
            filter: state.filter.read().clone(),
            search: state::Search { by: *state.search_by.read(), contents: state.contents.read().clone() },
            starred_only: *state.starred_only.read(),
            panel: state::Panel {
                tab: *state.panel.read(),
                who: state.todo_who.read().clone(),
                todo_text: state.todo_text.read().clone(),
                problem_text: state.problem_text.read().clone(),
            },
            worksets: state.worksets.read().clone(),
            stars: state.stars.read().iter().cloned().collect(),
            star_groups: state.star_groups.read().iter().cloned().collect(),
            left: state.left.read().clone(),
            tabs,
            active_tab,
        };
        let mut status = saver.status;
        status.set(next);
        saver.schedule();
    });
    // The sizes that the sashes set, apart from the status, which a drag would build again at every move
    use_effect(move || {
        let _ = state.layout.read();
        saver.schedule();
    });
    // The events of the main window, not of a window of a page; as it closes, the windows of the pages close with it
    let main = dioxus::desktop::window().window.id();
    use_wry_event_handler(move |event, _| {
        if let tao::event::Event::WindowEvent { event, window_id, .. } = event
            && *window_id == main
        {
            match event {
                WindowEvent::Moved(_) | WindowEvent::Resized(_) => saver.schedule(),
                WindowEvent::CloseRequested => {
                    saver.save();
                    crate::anatomy::close_all();
                }
                _ => {}
            }
        }
    });
}

/// The window to save: its position and its size when it is neither maximized nor minimized; else as it was last so, maximized or not.
fn window_bounds(window: &tao::window::Window, last: Option<state::Window>) -> Option<state::Window> {
    if window.is_minimized() {
        return last;
    }
    if window.is_maximized() {
        return last.map(|last| state::Window { maximized: true, ..last });
    }
    let at = window.outer_position().ok()?;
    let size = window.inner_size();
    Some(state::Window { x: at.x, y: at.y, width: size.width, height: size.height, maximized: false })
}

/// Whether the top of a window, where it is dragged from, is on a monitor; a monitor gone, e.g. from a laptop undocked, leaves it on none.
fn on_screen(window: &tao::window::Window, saved: state::Window) -> bool {
    let (left, right, top, bottom) = (saved.x, saved.x + saved.width as i32, saved.y, saved.y + 32);
    window.available_monitors().any(|monitor| {
        let (at, size) = (monitor.position(), monitor.size());
        left < at.x + size.width as i32 && right > at.x && top < at.y + size.height as i32 && bottom > at.y
    })
}

/// Gives a window its size of a first run, in the middle of the primary monitor.
fn center(window: &tao::window::Window) {
    window.set_inner_size(LogicalSize::new(crate::WINDOW_SIZE.0, crate::WINDOW_SIZE.1));
    let Some(monitor) = window.primary_monitor().or_else(|| window.available_monitors().next()) else { return };
    let (at, area, size) = (monitor.position(), monitor.size(), window.outer_size());
    let x = at.x + (area.width.saturating_sub(size.width) / 2) as i32;
    let y = at.y + (area.height.saturating_sub(size.height) / 2) as i32;
    window.set_outer_position(PhysicalPosition::new(x, y));
}

/// The button Back or Forward of the header: a click goes one step, and a hold, or a right click, shows the list of the history that
/// way, as in Chrome; its tip names its key and says so.
#[component]
fn HistoryButton(direction: Direction) -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let stack = match direction {
        Direction::Back => state.back,
        Direction::Forward => state.forward,
    };
    let empty = stack.read().is_empty();
    let (name, key, way) = match direction {
        Direction::Back => ("Back", HISTORY_KEYS.back, "back"),
        Direction::Forward => ("Forward", HISTORY_KEYS.forward, "forward"),
    };
    // The press that a hold counts, by its number, which a press let go of, or left, ends; and whether the hold showed the list, so that
    // the click that ends the press does not step too
    let mut press = use_signal(|| 0u64);
    let mut held = use_signal(|| false);
    let show = move |left: f64| {
        controls.close_menus();
        let mut history = controls.history;
        history.set(Some((direction, left)));
    };
    let mut release = move || {
        let next = *press.peek() + 1;
        press.set(next);
    };
    rsx! {
        button {
            class: "sh-iconbtn",
            disabled: empty,
            title: "{name} ({key})\nClick to go {way}, hold to see history",
            onmousedown: move |event| {
                if event.trigger_button() != Some(MouseButton::Primary) {
                    return;
                }
                held.set(false);
                let token = *press.peek() + 1;
                press.set(token);
                let left = event.client_coordinates().x;
                spawn(async move {
                    tokio::time::sleep(HOLD).await;
                    if *press.peek() == token {
                        held.set(true);
                        show(left);
                    }
                });
            },
            onmouseup: move |_| release(),
            onmouseleave: move |_| release(),
            onclick: move |event| {
                if *held.peek() {
                    held.set(false);
                    event.stop_propagation();
                    return;
                }
                state.go(direction, 1);
            },
            oncontextmenu: move |event| {
                event.prevent_default();
                event.stop_propagation();
                show(event.client_coordinates().x);
            },
            {icon(way)}
        }
    }
}

/// The list of the history, Back or Forward, under its button: the pages that way, the nearest first, each with its mark and its label,
/// as its tab names it; a click goes there in one move.
#[component]
fn HistoryMenu() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let Some((direction, left)) = *controls.history.read() else {
        return rsx! {};
    };
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! {};
    };
    let stack = match direction {
        Direction::Back => state.back,
        Direction::Forward => state.forward,
    };
    let entries: Vec<Element> = stack
        .read()
        .iter()
        .rev()
        .enumerate()
        .map(|(at, entry)| {
            let (mark, label, title) = tab_label(&hub, &entry.page);
            // A page whose product went is named by its key
            let label = if label.is_empty() {
                let (Page::Product(key) | Page::Item(key) | Page::Collection(key)) = &entry.page;
                key.clone()
            } else {
                label
            };
            rsx! {
                button {
                    key: "{at}",
                    title: "{title}",
                    onclick: move |_| {
                        controls.close_menus();
                        state.go(direction, at + 1);
                    },
                    {mark}
                    span { "{label}" }
                }
            }
        })
        .collect();
    rsx! {
        div {
            class: "actions history",
            style: "left: {left}px; top: var(--titlebar-h)",
            onclick: move |event| event.stop_propagation(),
            {entries.into_iter()}
        }
    }
}

/// Opens the menu of a right click at a point of the window, for a page; its submenu to the left when it would run off the window.
fn open_context(controls: WorksetControls, x: f64, y: f64, page: Page, on: MenuOn) {
    controls.close_menus();
    let window = dioxus::desktop::window();
    let width = window.inner_size().to_logical::<f64>(window.scale_factor()).width;
    let mut context = controls.context;
    context.set(Some(ContextMenu { x, y, page, on, flip: x + 480.0 > width }));
}

/// A right click on a row of the tree: its menu, Open on Remote (Web), where the specification has a remote it opens on; else nothing.
fn row_context(controls: WorksetControls, event: MouseEvent, page: Page) {
    event.stop_propagation();
    if remote_known() {
        event.prevent_default();
        let point = event.client_coordinates();
        open_context(controls, point.x, point.y, page, MenuOn::Row);
    }
}

/// Whether the specification is in a repo whose remote `origin` is on a host that Open on Remote knows.
fn remote_known() -> bool {
    crate::REPO.get().cloned().flatten().is_some_and(|(remote, _)| crate::remote::Host::of(&remote).is_some())
}

/// The menu of a right click: on the page, Back and Forward, each with its key, as a browser has them; then, on the page and on a row
/// of the tree, Open on Remote (Web), as VS Code has it, with Open File on Remote, or Open Folder on Remote, and From….
#[component]
fn PageMenu() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let Some(menu) = controls.context.read().clone() else {
        return rsx! {};
    };
    let can_go_back = !state.back.read().is_empty();
    let can_go_forward = !state.forward.read().is_empty();
    let (back, forward) = (HISTORY_KEYS.back, HISTORY_KEYS.forward);
    // A tab closes, as its × does, but the last one; the others, or those to its right, close while any of them is not pinned
    let pins: Vec<bool> = state.tabs.read().iter().map(|tab| tab.pinned).collect();
    let active = *state.active.read();
    let tab = match menu.on {
        MenuOn::Tab(at) => Some(at),
        _ => None,
    };
    let (can_close, can_close_others, can_close_right) = tab.map_or((false, false, false), |at| {
        (pins.len() > 1, closing(&pins, active, at, Around::Others).is_some(), closing(&pins, active, at, Around::Right).is_some())
    });
    let pinned = tab.is_some_and(|at| pins.get(at).copied().unwrap_or(false));
    let mut remote = controls.remote;
    let remote_open = *remote.read();
    let known = remote_known();
    // A folder or a Product page opens a folder, and says so; anything else a file
    let hub = (*state.hub.read()).clone();
    let folder = hub.as_ref().and_then(|hub| remote_target(hub, &menu.page)).is_some_and(|target| matches!(target, crate::remote::Target::Folder(_)));
    let thing = if folder { "Folder" } else { "File" };
    let (on_now, on_picked) = (menu.page.clone(), menu.page.clone());
    let sub_class = if menu.flip { "sh-menu sub left" } else { "sh-menu sub" };
    rsx! {
        div {
            class: "sh-menu context",
            role: "menu",
            style: "left: {menu.x}px; top: {menu.y}px",
            onclick: move |event| event.stop_propagation(),
            if let Some(at) = tab {
                div {
                    class: if can_close { "mi" } else { "mi off" },
                    role: "menuitem",
                    onmouseenter: move |_| remote.set(false),
                    onclick: move |_| {
                        if can_close {
                            controls.close_menus();
                            state.close_tab(at);
                        }
                    },
                    "Close"
                }
                div {
                    class: if can_close_others { "mi" } else { "mi off" },
                    role: "menuitem",
                    onmouseenter: move |_| remote.set(false),
                    onclick: move |_| {
                        if can_close_others {
                            controls.close_menus();
                            state.close_around(at, Around::Others);
                        }
                    },
                    "Close Others"
                }
                div {
                    class: if can_close_right { "mi" } else { "mi off" },
                    role: "menuitem",
                    onmouseenter: move |_| remote.set(false),
                    onclick: move |_| {
                        if can_close_right {
                            controls.close_menus();
                            state.close_around(at, Around::Right);
                        }
                    },
                    "Close to the Right"
                }
                hr {}
                div {
                    class: "mi",
                    role: "menuitem",
                    onmouseenter: move |_| remote.set(false),
                    onclick: move |_| {
                        controls.close_menus();
                        state.set_pinned(at, !pinned);
                    },
                    if pinned { "Unpin" } else { "Pin" }
                }
                if known { hr {} }
            }
            if menu.on == MenuOn::Page {
                div {
                    class: if can_go_back { "mi" } else { "mi off" },
                    role: "menuitem",
                    onmouseenter: move |_| remote.set(false),
                    onclick: move |_| {
                        if can_go_back {
                            controls.close_menus();
                            state.go_back();
                        }
                    },
                    "Back"
                    span { class: "kbd", "{back}" }
                }
                div {
                    class: if can_go_forward { "mi" } else { "mi off" },
                    role: "menuitem",
                    onmouseenter: move |_| remote.set(false),
                    onclick: move |_| {
                        if can_go_forward {
                            controls.close_menus();
                            state.go_forward();
                        }
                    },
                    "Forward"
                    span { class: "kbd", "{forward}" }
                }
                if known { hr {} }
            }
            if known {
                div {
                    class: if remote_open { "mi on" } else { "mi" },
                    role: "menuitem",
                    "aria-haspopup": "menu",
                    onmouseenter: move |_| remote.set(true),
                    onclick: move |_| remote.set(true),
                    "Open on Remote (Web)"
                    span { class: "chev", {icon("twisty")} }
                    if remote_open {
                        div { class: "{sub_class}", role: "menu",
                            div {
                                class: "mi",
                                role: "menuitem",
                                title: "On the branch that the checkout tracks",
                                onclick: move |event| {
                                    event.stop_propagation();
                                    controls.close_menus();
                                    open_on_remote(state, on_now.clone());
                                },
                                "Open {thing} on Remote"
                            }
                            div {
                                class: "mi",
                                role: "menuitem",
                                title: "On a branch or a tag picked",
                                onclick: move |event| {
                                    event.stop_propagation();
                                    controls.close_menus();
                                    pick_remote(state, controls, on_picked.clone());
                                },
                                "Open {thing} on Remote From…"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// What a page opens on the remote: an item, its file, at its line; a group, the README.md of its folder, at its header; a Feature, its
/// file; a folder, and a Product, the folder.
fn remote_target(hub: &Hub, page: &Page) -> Option<crate::remote::Target> {
    use crate::remote::Target;
    match page {
        Page::Product(name) => Some(Target::Folder(hub.product(name)?.root.clone())),
        Page::Item(key) => {
            let (model, index) = hub.item(key)?;
            let item = &model.items[index];
            Some(Target::File { path: model.root.join(&model.files[item.file]), line: item.line })
        }
        Page::Collection(key) => {
            let (model, path) = hub.resolve(key)?;
            if let Some((index, group)) = model.group(path) {
                return Some(Target::File { path: model.root.join(&index.path).join("README.md"), line: group.line });
            }
            if let Some(feature) = (0..model.features.len()).find(|&at| feature_key(model, at) == path) {
                return Some(Target::File { path: model.root.join(&model.files[model.features[feature].file]), line: 1 });
            }
            Some(Target::Folder(model.root.join(path)))
        }
    }
}

/// Opens a page on its remote, on the branch that the checkout tracks, git asked off the window; or says why it does not.
fn open_on_remote(state: State, page: Page) {
    let Some(target) = (*state.hub.peek()).clone().and_then(|hub| remote_target(&hub, &page)) else { return };
    let mut notice = state.notice;
    spawn(async move {
        let found = tokio::task::spawn_blocking(move || {
            let placed = crate::remote::place(&target)?;
            Ok::<String, String>(crate::remote::url(&placed, &crate::remote::tracked(&placed)))
        })
        .await;
        match found {
            Ok(Ok(url)) => open_url(&url),
            Ok(Err(why)) => {
                tracing::warn!("Open on Remote: {why}");
                notice.set(Some(Notice::Remote(why)));
            }
            Err(error) => tracing::warn!("Open on Remote: {error}"),
        }
    });
}

/// Opens the palette of Open on Remote From…, with the branches and the tags of the remote of a page, git asked off the window; or says
/// why it does not.
fn pick_remote(state: State, controls: WorksetControls, page: Page) {
    let Some(target) = (*state.hub.peek()).clone().and_then(|hub| remote_target(&hub, &page)) else { return };
    let mut notice = state.notice;
    let mut picker = controls.picker;
    spawn(async move {
        let found = tokio::task::spawn_blocking(move || {
            let placed = crate::remote::place(&target)?;
            let refs = crate::remote::refs(&placed);
            let tracked = crate::remote::tracked(&placed);
            Ok::<Picker, String>(Picker { placed, refs, tracked, query: String::new(), chosen: 0 })
        })
        .await;
        match found {
            Ok(Ok(found)) => {
                picker.set(Some(found));
                let _ = document::eval("setTimeout(() => document.getElementById('remote-pick')?.focus(), 30);");
            }
            Ok(Err(why)) => {
                tracing::warn!("Open on Remote From…: {why}");
                notice.set(Some(Notice::Remote(why)));
            }
            Err(error) => tracing::warn!("Open on Remote From…: {error}"),
        }
    });
}

/// The palette of Open on Remote From…, as VS Code's quick pick: the branches of the remote, then its tags, filtered by what is typed;
/// the arrows move the choice, Enter or a click opens the page there, and Escape, or a click beside it, closes it.
#[component]
fn RemotePicker() -> Element {
    let controls = use_context::<WorksetControls>();
    let mut picker = controls.picker;
    let Some(open) = picker.read().clone() else {
        return rsx! {};
    };
    let query = open.query.trim().to_lowercase();
    let matches: Vec<crate::remote::Ref> = open.refs.iter().filter(|found| found.name.to_lowercase().contains(&query)).cloned().collect();
    let chosen = open.chosen.min(matches.len().saturating_sub(1));
    let what = open.placed.path.rsplit('/').next().filter(|name| !name.is_empty()).unwrap_or("the repo").to_string();
    let host = match open.placed.host {
        crate::remote::Host::GitHub => "GitHub",
        crate::remote::Host::GitLab => "GitLab",
    };
    let mut choose = move |reference: String| {
        let placed = picker.peek().as_ref().map(|open| open.placed.clone());
        picker.set(None);
        if let Some(placed) = placed {
            open_url(&crate::remote::url(&placed, &reference));
        }
    };
    let names: Vec<String> = matches.iter().map(|found| found.name.clone()).collect();
    let count = names.len();
    let mut rows: Vec<Element> = Vec::new();
    for (at, found) in matches.iter().enumerate() {
        // A heading before the first branch and the first tag
        if at == 0 || matches[at - 1].tag != found.tag {
            rows.push(rsx! { div { key: "grp-{found.tag}", class: "grp", if found.tag { "Tags" } else { "Branches" } } });
        }
        let name = found.name.clone();
        let tracked = !found.tag && found.name == open.tracked;
        rows.push(rsx! {
            div {
                key: "{found.tag}-{found.name}",
                class: if at == chosen { "opt on" } else { "opt" },
                onmouseenter: move |_| {
                    if let Some(open) = picker.write().as_mut() {
                        open.chosen = at;
                    }
                },
                onclick: move |_| choose(name.clone()),
                span { {icon(if found.tag { "tag" } else { "branch" })} }
                span { {highlighted(&found.name, &query)} }
                if tracked { span { class: "where", "tracked" } }
            }
        });
    }
    rsx! {
        div { class: "overlay", onclick: move |_| picker.set(None),
            div { class: "sh-palette remote-pick", onclick: move |event| event.stop_propagation(),
                div { class: "q",
                    input {
                        id: "remote-pick",
                        r#type: "text",
                        placeholder: "Choose a branch or tag to open {what} on {host}",
                        value: "{open.query}",
                        oninput: move |event| {
                            if let Some(open) = picker.write().as_mut() {
                                open.query = event.value();
                                open.chosen = 0;
                            }
                        },
                        onkeydown: move |event| {
                            let step = match event.key() {
                                Key::ArrowDown => 1,
                                Key::ArrowUp => -1,
                                Key::Enter => {
                                    if let Some(name) = names.get(chosen) {
                                        choose(name.clone());
                                    }
                                    return;
                                }
                                _ => return,
                            };
                            event.prevent_default();
                            if let Some(open) = picker.write().as_mut() {
                                open.chosen = chosen.saturating_add_signed(step).min(count.saturating_sub(1));
                            }
                            let _ = document::eval("setTimeout(() => document.querySelector('.remote-pick .opt.on')?.scrollIntoView({ block: 'nearest' }), 0);");
                        },
                    }
                }
                div { class: "list",
                    if rows.is_empty() {
                        div { class: "opt none", "No branch or tag of origin matches" }
                    }
                    {rows.into_iter()}
                }
                div { class: "foot",
                    span { "↑↓ to choose" }
                    span { "Enter to open" }
                    span { "Esc to close" }
                }
            }
        }
    }
}

#[component]
fn Header() -> Element {
    let state = use_context::<State>();
    let hub = (*state.hub.read()).clone();
    // The product shown names the header, and its title opens its Product page; the counts are its own
    let page = state.page.read().clone();
    let shown = hub.as_ref().and_then(|hub| shown_product(hub, &page));
    let title = shown.and_then(|model| model.product.as_ref()).map_or("uspecsui".to_string(), |product| product.title.clone());
    let product = shown.map(|model| name_of(model)).unwrap_or_default();
    let summary = match shown {
        Some(model) => format!(
            "{} items · {} problems · {} TODO · {} files, {} read in {:.0} ms",
            model.items.len(),
            model.problems.len(),
            model.todo_count(),
            model.stats.files,
            model.stats.parsed,
            model.stats.millis
        ),
        None => "Reading...".to_string(),
    };
    let (todos, problems) = shown.map_or((0, 0), |model| (model.todo_count(), model.problems.len()));
    let mut panel = state.panel;
    let open = *panel.read();
    let todo_class = if open == Some(Tab::Todo) { "sh-btn sm on" } else { "sh-btn sm" };
    let problems_class = if open == Some(Tab::Problems) { "sh-btn sm on" } else { "sh-btn sm" };
    let todo_count = if todos > 0 { "sh-count warning" } else { "sh-count" };
    let problem_count = if problems > 0 { "sh-count danger" } else { "sh-count" };
    rsx! {
        header {
            HistoryButton { direction: Direction::Back }
            HistoryButton { direction: Direction::Forward }
            a { class: "product", title: "The product of the page open", onclick: move |event| state.click(&event, Page::Product(product.clone())), "{title}" }
            button {
                class: "{todo_class}",
                title: "The open questions, the // TODO marks, in the panel at the bottom",
                onclick: move |_| {
                    let current = *panel.peek();
                    panel.set(if current == Some(Tab::Todo) { None } else { Some(Tab::Todo) });
                },
                "Open questions"
                span { class: "{todo_count}", "{todos}" }
            }
            button {
                class: "{problems_class}",
                title: "The problems in the files, in the panel at the bottom",
                onclick: move |_| {
                    let current = *panel.peek();
                    panel.set(if current == Some(Tab::Problems) { None } else { Some(Tab::Problems) });
                },
                "Problems"
                span { class: "{problem_count}", "{problems}" }
            }
            button {
                class: if open == Some(Tab::Output) { "sh-btn sm on" } else { "sh-btn sm" },
                title: "The log of uspecsui, in the panel at the bottom",
                onclick: move |_| {
                    let current = *panel.peek();
                    panel.set(if current == Some(Tab::Output) { None } else { Some(Tab::Output) });
                },
                "Output"
            }
            span { class: "summary", "{summary}" }
        }
    }
}

/// The Activity Bar, as VS Code's: Spec Hub at its top, a click on which hides and shows the side bar, and the gear at its bottom,
/// which opens the Manage menu.
#[component]
fn ActivityBar() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let hidden = state.layout.read().sidebar_hidden;
    let mut layout = state.layout;
    let mut manage = controls.manage;
    let open = *manage.read();
    rsx! {
        nav { class: "sh-activity",
            div {
                class: if hidden { "act" } else { "act on" },
                role: "button",
                title: if hidden { "Spec Hub: show the side bar" } else { "Spec Hub: hide the side bar" },
                onclick: move |_| {
                    let hidden = layout.peek().sidebar_hidden;
                    layout.write().sidebar_hidden = !hidden;
                },
                {large_icon("spec-hub")}
            }
            div { class: "spacer" }
            div {
                class: if open { "act open" } else { "act" },
                role: "button",
                title: "Manage",
                onclick: move |event| {
                    event.stop_propagation();
                    let was = *manage.peek();
                    controls.close_menus();
                    manage.set(!was);
                },
                {large_icon("gear")}
            }
        }
    }
}

/// Sets the settings: on the page at once, and in `settings.json`.
fn change_settings(mut settings: Signal<Settings>, next: Settings) {
    settings.set(next);
    settings::save(next);
    let _ = document::eval(&next.apply_script());
}

/// The Manage menu of the gear, as VS Code's: Themes, whose submenu opens to its right on hover or on a click, with the look, the
/// appearance, and the colours of the folder icons, each saved at once in `settings.json`; then Check for Updates.
#[component]
fn ManageMenu() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    if !*controls.manage.read() {
        return rsx! {};
    }
    let mut themes = controls.themes;
    let themes_open = *themes.read();
    let current = *state.settings.read();
    let settings = state.settings;
    let option = move |label: &'static str, on: bool, next: Settings| {
        rsx! {
            div { class: "mi", role: "menuitemradio", "aria-checked": "{on}", onclick: move |_| change_settings(settings, next),
                span { class: "check", if on { {icon("check")} } }
                "{label}"
            }
        }
    };
    rsx! {
        div { class: "sh-menu sh-manage", role: "menu", onclick: move |event| event.stop_propagation(),
            div {
                class: if themes_open { "mi on" } else { "mi" },
                role: "menuitem",
                "aria-haspopup": "menu",
                onmouseenter: move |_| themes.set(true),
                onclick: move |_| themes.set(true),
                "Themes"
                span { class: "chev", {icon("twisty")} }
            }
            if themes_open {
                div { class: "sh-menu sub", role: "menu",
                    div { class: "grp", "Look" }
                    for look in Look::ALL {
                        {option(look.label(), current.look == look, Settings { look, ..current })}
                    }
                    hr {}
                    div { class: "grp", "Appearance" }
                    for appearance in Appearance::ALL {
                        {option(appearance.label(), current.appearance == appearance, Settings { appearance, ..current })}
                    }
                    hr {}
                    div { class: "grp", "Folder icons" }
                    for folder_icons in FolderIcons::ALL {
                        {option(folder_icons.label(), current.folder_icons == folder_icons, Settings { folder_icons, ..current })}
                    }
                }
            }
            hr {}
            div {
                class: "mi update",
                role: "menuitem",
                onmouseenter: move |_| themes.set(false),
                onclick: move |_| {
                    controls.close_menus();
                    check_for_updates(state);
                },
                "Check for Updates…"
            }
            // The log: the panel on Output, and the folder of its files
            div {
                class: "mi",
                role: "menuitem",
                onmouseenter: move |_| themes.set(false),
                onclick: move |_| {
                    controls.close_menus();
                    let mut panel = state.panel;
                    panel.set(Some(Tab::Output));
                },
                "Output"
            }
            div {
                class: "mi",
                role: "menuitem",
                onmouseenter: move |_| themes.set(false),
                onclick: move |_| {
                    controls.close_menus();
                    open_log_folder();
                },
                "Open Log Folder"
            }
        }
    }
}

/// Opens the folder of the log in the file manager, made first if no line is written yet.
fn open_log_folder() {
    let Some(dir) = crate::log::dir() else { return };
    let _ = std::fs::create_dir_all(&dir);
    // The file manager of the system: Finder on macOS, Explorer on Windows, and what xdg-open names elsewhere
    let manager = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    if let Err(error) = std::process::Command::new(manager).arg(&dir).spawn() {
        tracing::warn!("{} not opened: {error}", dir.display());
    }
}

/// Opens a page of the web in the browser of the system, its `#` kept.
fn open_url(url: &str) {
    tracing::info!("open {url}");
    if let Err(error) = webbrowser::open(url) {
        tracing::warn!("{url} not opened: {error}");
    }
}

/// What the notification at the bottom right says: that it asks npm, that this version is the latest, that a newer one is out, or
/// that npm could not be reached, and why.
#[derive(Clone, Debug, PartialEq)]
enum Notice {
    Checking,
    Latest(String),
    Newer { latest: String, current: String },
    Failed(String),
    /// A product written in a version of the format newer than uspecsui reads: its title, and its version.
    Format { product: String, version: String },
    /// Open on Remote that opened nothing, and why.
    Remote(String),
}

/// The command that updates uspecsui, and the page of its package.
const UPDATE_COMMAND: &str = "npm install -g uspecsui@latest";
const PACKAGE_PAGE: &str = "https://www.npmjs.com/package/uspecsui";

/// Asks npm for the latest uspecsui, as the page can, since the registry lets any page ask, and says what it answers.
fn check_for_updates(state: State) {
    let mut notice = state.notice;
    notice.set(Some(Notice::Checking));
    spawn(async move {
        let answer = document::eval(
            r#"try {
                const response = await fetch('https://registry.npmjs.org/uspecsui/latest', { cache: 'no-store' });
                if (!response.ok) return { error: 'npm answered ' + response.status };
                return { version: (await response.json()).version };
            } catch (error) {
                return { error: String(error && error.message || error) };
            }"#,
        )
        .join::<serde_json::Value>()
        .await;
        let current = env!("CARGO_PKG_VERSION").to_string();
        let said = match answer {
            Ok(value) => match (value.get("version").and_then(|version| version.as_str()), value.get("error").and_then(|error| error.as_str())) {
                (Some(latest), _) if newer(latest, &current) => Notice::Newer { latest: latest.to_string(), current },
                (Some(_), _) => Notice::Latest(current),
                (None, error) => Notice::Failed(error.unwrap_or("no version in its answer").to_string()),
            },
            Err(error) => Notice::Failed(error.to_string()),
        };
        match &said {
            Notice::Newer { latest, current } => tracing::info!("Check for Updates: uspecsui {latest} is out; this is {current}"),
            Notice::Latest(current) => tracing::info!("Check for Updates: uspecsui {current} is the latest"),
            Notice::Failed(why) => tracing::warn!("Check for Updates: npm could not be reached: {why}"),
            _ => {}
        }
        notice.set(Some(said));
    });
}

/// Whether a version is newer than another, by their numbers, major first.
fn newer(version: &str, than: &str) -> bool {
    let numbers = |version: &str| version.split(['.', '-', '+']).take(3).map(|part| part.parse::<u64>().unwrap_or(0)).collect::<Vec<u64>>();
    numbers(version) > numbers(than)
}

/// The notification at the bottom right, as VS Code's: an icon, what it says, its actions, and a close button; it stays until it is
/// closed, or another takes its place.
#[component]
fn Notification() -> Element {
    let state = use_context::<State>();
    let mut copied = use_signal(|| false);
    let mut notice = state.notice;
    let Some(said) = notice.read().clone() else {
        return rsx! {};
    };
    let (tone, shape) = if matches!(said, Notice::Failed(_) | Notice::Format { .. } | Notice::Remote(_)) { ("ic warning", "error") } else { ("ic", "info") };
    rsx! {
        div { class: "sh-notice", role: "status",
            span { class: "{tone}", {icon(shape)} }
            div { class: "msg",
                match said {
                    Notice::Checking => rsx! { div { "Checking for updates…" } },
                    Notice::Latest(current) => rsx! { div { "uspecsui {current} is the latest." } },
                    Notice::Failed(why) => rsx! { div { "npm could not be reached: {why}" } },
                    Notice::Remote(why) => rsx! { div { "Open on Remote: {why}" } },
                    Notice::Format { product, version } => rsx! {
                        div { "{product} is written in specshub {version}; uspecsui reads {SPECSHUB}, and may miss what is new." }
                        div { class: "sub",
                            span { class: "sh-mono", "{UPDATE_COMMAND}" }
                            " updates uspecsui."
                        }
                        div { class: "acts",
                            button {
                                class: "sh-btn sm primary",
                                onclick: move |_| {
                                    copy_text(UPDATE_COMMAND);
                                    copied.set(true);
                                },
                                if *copied.read() { "Copied" } else { "Copy command" }
                            }
                            button {
                                class: "sh-btn sm",
                                onclick: move |_| open_url(PACKAGE_PAGE),
                                "npm page"
                            }
                        }
                    },
                    Notice::Newer { latest, current } => rsx! {
                        div { "uspecsui {latest} is out; this is {current}." }
                        div { class: "sub",
                            span { class: "sh-mono", "{UPDATE_COMMAND}" }
                            " updates it, or "
                            span { class: "sh-mono", "npx uspecsui@latest" }
                            " runs it."
                        }
                        div { class: "acts",
                            button {
                                class: "sh-btn sm primary",
                                onclick: move |_| {
                                    copy_text(UPDATE_COMMAND);
                                    copied.set(true);
                                },
                                if *copied.read() { "Copied" } else { "Copy command" }
                            }
                            button {
                                class: "sh-btn sm",
                                onclick: move |_| open_url(PACKAGE_PAGE),
                                "npm page"
                            }
                        }
                    },
                }
            }
            span {
                class: "sh-iconbtn x",
                role: "button",
                title: "Close",
                onclick: move |_| {
                    copied.set(false);
                    notice.set(None);
                },
                {icon("close")}
            }
        }
    }
}

/// Copies a text to the clipboard, as the page can.
fn copy_text(text: &str) {
    let text = serde_json::to_string(text).unwrap_or_default();
    let _ = document::eval(&format!(
        "const area = document.createElement('textarea'); area.value = {text}; area.style.position = 'fixed'; area.style.opacity = '0'; \
         document.body.appendChild(area); area.select(); document.execCommand('copy'); area.remove();"
    ));
}

// --- the model browser

/// A group of the browser: a folder, a collection or a subfolder; a group of the items of a folder, a header of its README.md, which
/// shows as a folder; a Context; or a Feature, a `.feature` file; with the groups within it and its items.
struct Group {
    /// The path of the folder, e.g. `actors/guests`; of a group, the path of its folder and its own, e.g. `normative/pos`; of a Context,
    /// the path of its collections, e.g. `contexts/payment`; of a Feature, the path of its folder or its group and the name of its file.
    key: String,
    title: String,
    /// The Context whose page the title opens; none for a folder, a group, or a Feature, whose title opens its own page.
    head: Option<usize>,
    /// The Feature, in `Model::features`, whose Scenarios are its rows.
    feature: Option<usize>,
    rows: Vec<usize>,
    children: Vec<Group>,
}

/// The key of a product as a group, which its star stars, before the name of the product; no key of an item or a group begins with
/// `:`. The build of one product kept it with no name.
const PRODUCT_KEY: &str = ":product";

fn product_key(name: &str) -> String {
    format!("{PRODUCT_KEY}:{name}")
}

/// The collections of the Product, in the order of the format, its design last.
const COLLECTIONS: [&str; 12] =
    ["origins", "goals", "actors", "channels", "variations", "model", "normative", "constraints", "journeys", "contexts", "verification", "design"];
/// The collections of a Context, in the order of the format.
const CONTEXT_COLLECTIONS: [&str; 3] = ["model", "uc", "verification"];

/// What the browser shows: the items whose ID or name holds the text, by names, or whose text holds it, by contents; and, with
/// Starred only, those starred, or within a group starred.
struct Filter {
    /// The text searched, in lower case.
    text: String,
    by: SearchBy,
    /// By contents: what matches, by its product, then by the item of the tree that it is in.
    found: Arc<HashMap<String, HashMap<usize, Found>>>,
    /// With Starred only: the items starred, by their keys, and the groups starred, by their keys.
    starred: Option<(BTreeSet<String>, BTreeSet<String>)>,
    /// With a workset shown: its items, by their keys, and its groups, by their keys.
    workset: Option<(BTreeSet<String>, BTreeSet<String>)>,
}

/// Where a group is: within a group starred, with Starred only, and within a group of the workset shown; either shows whole.
#[derive(Clone, Copy, Default)]
struct Within {
    starred: bool,
    workset: bool,
}

impl Filter {
    fn active(&self) -> bool {
        !self.text.is_empty() || self.starred.is_some() || self.workset.is_some()
    }

    /// Where the groups and the items of a group are: within what holds it, or within it, when it is starred, with Starred only, or
    /// in the workset shown.
    fn inner(&self, group: &Group, within: Within) -> Within {
        Within {
            starred: within.starred || self.starred.as_ref().is_some_and(|(_, groups)| groups.contains(&group.key)),
            workset: within.workset || self.workset.as_ref().is_some_and(|(_, groups)| groups.contains(&group.key)),
        }
    }

    /// Whether a group shows whole, with no text: within what Starred only and the workset shown show whole, both, when both are on.
    fn whole(&self, within: Within) -> bool {
        self.text.is_empty() && (self.starred.is_none() || within.starred) && (self.workset.is_none() || within.workset)
    }

    /// Whether an item of a product shows: it holds the text, and, with Starred only, it is starred, and, with a workset shown, it is in
    /// it; or it is `within` a group starred, or in the workset.
    fn matches(&self, model: &Model, product: &str, index: usize, within: Within) -> bool {
        let item = &model.items[index];
        let text = self.text.is_empty()
            || match self.by {
                SearchBy::Names => item.qid.to_lowercase().contains(&self.text) || item.name.as_deref().is_some_and(|name| name.to_lowercase().contains(&self.text)),
                SearchBy::Contents => self.found.get(product).is_some_and(|found| found.contains_key(&index)),
            };
        if !text {
            return false;
        }
        let key = format!("{product}:{}", item.qid);
        let listed = |list: &Option<(BTreeSet<String>, BTreeSet<String>)>, inside: bool| inside || list.as_ref().is_none_or(|(items, _)| items.contains(&key));
        listed(&self.starred, within.starred) && listed(&self.workset, within.workset)
    }

    /// What matches the search by contents in an item of a product, if anything.
    fn found_in(&self, product: &str, index: usize) -> Option<&Found> {
        self.found.get(product).and_then(|found| found.get(&index))
    }
}

/// What matches the search by contents in an item of the tree and its parts: the matches in its ID and its name, which its row
/// highlights, and its other lines that match, as plain text.
#[derive(Clone, Debug, Default, PartialEq)]
struct Found {
    in_row: usize,
    lines: Vec<String>,
}

impl Found {
    fn matches(&self, text: &str) -> usize {
        self.in_row + self.lines.iter().map(|line| occurrences(line, text)).sum::<usize>()
    }
}

/// The items of the tree whose text holds a text, in lower case: their IDs and names, their descriptions, their fields, their open
/// questions, the steps of a Scenario, and the names, the descriptions, and the fields of their parts, such as the paths and the steps
/// of a use case.
fn search_contents(model: &Model, text: &str) -> HashMap<usize, Found> {
    let mut found: HashMap<usize, Found> = HashMap::new();
    for (index, item) in model.items.iter().enumerate() {
        let top = model.top(index);
        let mut lines: Vec<String> = Vec::new();
        let mut in_row = 0;
        if index == top {
            in_row = occurrences(&item.qid, text) + item.name.as_deref().map_or(0, |name| occurrences(name, text));
        } else if let Some(name) = &item.name {
            let name = plain(model, name);
            lines.push(match item.kind {
                Kind::Path => format!("{}. {name}", item.label),
                Kind::ActionStep | Kind::ReferenceStep => format!("step {}: {name}", item.label),
                _ => format!("{}: {name}", item.id),
            });
        }
        lines.extend(item.description.lines().map(|line| plain(model, line.trim())));
        for field in &item.fields {
            lines.push(format!("{}: {}", spell_key(&field.key), plain(model, &field.value)));
            bullet_lines(model, &field.children, &mut lines);
        }
        lines.extend(item.todos.iter().map(|todo| format!("TODO {}", plain(model, todo))));
        lines.extend(item.steps.iter().cloned());
        lines.retain(|line| occurrences(line, text) > 0);
        if in_row > 0 || !lines.is_empty() {
            let entry = found.entry(top).or_default();
            entry.in_row += in_row;
            entry.lines.extend(lines);
        }
    }
    found
}

fn bullet_lines(model: &Model, bullets: &[Bullet], lines: &mut Vec<String>) {
    for bullet in bullets {
        lines.push(plain(model, &bullet.text));
        bullet_lines(model, &bullet.children, lines);
    }
}

/// How many times a text, in lower case, is in another, with no regard to case.
fn occurrences(haystack: &str, text: &str) -> usize {
    if text.is_empty() { 0 } else { haystack.to_lowercase().matches(text).count() }
}

/// The parts of a text, each marked whether it is the text searched, in lower case; the whole text, unmarked, when its lower case is
/// not as long as it is.
fn split_matches(haystack: &str, text: &str) -> Vec<(String, bool)> {
    let lower = haystack.to_lowercase();
    if text.is_empty() || lower.len() != haystack.len() {
        return vec![(haystack.to_string(), false)];
    }
    let mut parts = Vec::new();
    let mut at = 0;
    for (start, _) in lower.match_indices(text) {
        let end = start + text.len();
        if !haystack.is_char_boundary(start) || !haystack.is_char_boundary(end) {
            continue;
        }
        if start > at {
            parts.push((haystack[at..start].to_string(), false));
        }
        parts.push((haystack[start..end].to_string(), true));
        at = end;
    }
    if at < haystack.len() {
        parts.push((haystack[at..].to_string(), false));
    }
    parts
}

/// A text with the text searched marked, wherever it is.
fn highlighted(haystack: &str, text: &str) -> Element {
    rsx! {
        for (position, (part, hit)) in split_matches(haystack, text).into_iter().enumerate() {
            if hit {
                mark { key: "{position}", "{part}" }
            } else {
                span { key: "{position}", "{part}" }
            }
        }
    }
}

/// A line that matches, from a little before its first match, so that a long line still shows where it matches.
fn excerpt(line: &str, text: &str) -> String {
    let lower = line.to_lowercase();
    let Some(at) = lower.find(text).filter(|&at| at > 16 && lower.len() == line.len()) else {
        return line.to_string();
    };
    let mut start = at - 12;
    while !line.is_char_boundary(start) {
        start -= 1;
    }
    format!("…{}", &line[start..])
}

/// Selects the match of a text, in lower case, the how-manyeth one on the page of an item, and scrolls it into view, once the page
/// has been drawn; the first, when the page has fewer.
fn select_on_page(text: &str, nth: usize) {
    let text = serde_json::to_string(text).unwrap_or_default();
    let _ = document::eval(&format!(
        r#"setTimeout(() => {{
            const page = document.querySelector('main.page');
            if (!page) return;
            const text = {text};
            let left = {nth}, first = null, chosen = null;
            const walker = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
            for (let node = walker.nextNode(); node && !chosen; node = walker.nextNode()) {{
                const lower = node.nodeValue.toLowerCase();
                for (let at = lower.indexOf(text); at >= 0 && !chosen; at = lower.indexOf(text, at + 1)) {{
                    first = first || [node, at];
                    if (left === 0) chosen = [node, at]; else left -= 1;
                }}
            }}
            const [node, at] = chosen || first || [];
            if (!node) return;
            const range = document.createRange();
            range.setStart(node, at);
            range.setEnd(node, at + text.length);
            const selection = window.getSelection();
            selection.removeAllRanges();
            selection.addRange(range);
            node.parentElement.scrollIntoView({{ block: 'center' }});
        }}, 300);"#
    ));
}

/// What the views of the browser share, for a product: its model and its name.
struct View<'a> {
    model: &'a Model,
    product: &'a str,
    state: State,
    filter: &'a Filter,
    page: &'a Page,
    expanded: &'a HashSet<String>,
    folded: &'a HashSet<String>,
    badges: &'a Badges,
    stars: &'a BTreeSet<String>,
    star_groups: &'a BTreeSet<String>,
}

/// The counts that a row shows, of the item and of its parts.
struct Badges {
    problems: Vec<usize>,
    todos: Vec<usize>,
}

fn badges(model: &Model) -> Badges {
    let mut problems = vec![0; model.items.len()];
    for owner in model.problem_items.iter().flatten() {
        problems[model.top(*owner)] += 1;
    }
    let mut todos = vec![0; model.items.len()];
    for (index, item) in model.items.iter().enumerate() {
        todos[model.top(index)] += item.todos.len();
    }
    Badges { problems, todos }
}

/// The groups of the browser: the collections of the Product, each with its groups or its subfolders, its Features, then its own items,
/// those in no group, and the Contexts, each with its collections. The parts of an item, such as the steps of a use case and the rules
/// of an element, are on its page, and the Scenarios are the rows of their Features.
fn groups(model: &Model) -> Vec<Group> {
    let mut rows: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, item) in model.items.iter().enumerate() {
        if !item.kind.is_part() && !item.is_element_rule() && !matches!(item.kind, Kind::Context | Kind::Scenario) {
            rows.entry(model.place_of(index)).or_default().push(index);
        }
    }
    COLLECTIONS.iter().filter_map(|name| collection_group(model, name, &rows)).collect()
}

/// A product in the tree, which has no row of its own: its groups, under the heading Products, each by its key, its product before
/// its path, `shop:actors/guests`; its own key, which a star on its Product page stars, shows it whole.
fn product_group(model: &Model) -> Group {
    fn named(mut group: Group, name: &str) -> Group {
        group.key = format!("{name}:{}", group.key);
        group.children = group.children.into_iter().map(|child| named(child, name)).collect();
        group
    }
    let name = name_of(model);
    let children = groups(model).into_iter().map(|group| named(group, &name)).collect();
    Group { key: product_key(&name), title: product_title(model), head: None, feature: None, rows: Vec::new(), children }
}

fn collection_group(model: &Model, path: &str, rows: &HashMap<&str, Vec<usize>>) -> Option<Group> {
    let index = model.index_by_path.get(path).map(|&index| &model.indexes[index]);
    let children: Vec<Group> = if path == "contexts" {
        model
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.kind == Kind::Context)
            .map(|(context, item)| {
                let key = format!("contexts/{}", item.id);
                let children = CONTEXT_COLLECTIONS.iter().filter_map(|name| collection_group(model, &format!("{key}/{name}"), rows)).collect();
                Group { key, title: item.id.clone(), head: Some(context), feature: None, rows: Vec::new(), children }
            })
            .collect()
    } else {
        // The groups of its index, or its subfolders, as a folder has one or the other (Grouped-BR-3); then its Features in no group
        let mut children: Vec<Group> = index.map_or_else(Vec::new, |index| index.groups.iter().map(|group| group_node(model, group, rows)).collect());
        let mut subfolders: Vec<&str> =
            model.indexes.iter().map(|index| index.path.as_str()).filter(|other| other.rsplit_once('/').is_some_and(|(parent, _)| parent == path)).collect();
        // By their names, but the shared design system before the channels, as the format has them
        subfolders.sort_by_key(|subfolder| (*subfolder != "design/ds", natural(subfolder)));
        children.extend(subfolders.into_iter().filter_map(|subfolder| collection_group(model, subfolder, rows)));
        children.extend(feature_nodes(model, path));
        children
    };
    let own = rows.get(path).cloned().unwrap_or_default();
    if own.is_empty() && children.is_empty() && index.is_none() {
        return None;
    }
    let title = index.map_or_else(|| path.rsplit('/').next().unwrap_or(path).to_string(), |index| index.title.clone());
    Some(Group { key: path.to_string(), title, head: None, feature: None, rows: own, children })
}

/// A group of the items of a folder, as the README.md of the folder writes it, which the tree shows as a folder: its name as written, the
/// groups within it, its Features, and its items.
fn group_node(model: &Model, group: &uspecs_model::Group, rows: &HashMap<&str, Vec<usize>>) -> Group {
    let mut children: Vec<Group> = group.groups.iter().map(|inner| group_node(model, inner, rows)).collect();
    children.extend(feature_nodes(model, &group.path));
    let own = rows.get(group.path.as_str()).cloned().unwrap_or_default();
    Group { key: group.path.clone(), title: group.name.clone(), head: None, feature: None, rows: own, children }
}

/// The Features of a folder or of a group, those of the `.feature` files that it holds, each by its name, with its Scenarios as its rows.
fn feature_nodes(model: &Model, place: &str) -> Vec<Group> {
    model
        .features
        .iter()
        .enumerate()
        .filter(|(_, feature)| model.place_of_file(feature.file) == place)
        .map(|(at, feature)| {
            let key = feature_key(model, at);
            let title = if feature.name.is_empty() { key.rsplit('/').next().unwrap_or_default().to_string() } else { feature.name.clone() };
            Group { key, title, head: None, feature: Some(at), rows: feature.scenarios.clone(), children: Vec::new() }
        })
        .collect()
}

fn find_group<'a>(groups: &'a [Group], key: &str) -> Option<&'a Group> {
    groups.iter().find_map(|group| if group.key == key { Some(group) } else { find_group(&group.children, key) })
}

fn total(group: &Group) -> usize {
    group.rows.len() + group.children.iter().map(total).sum::<usize>()
}

/// The items of a group that the filter shows, and whether the group shows: with an item that shows, with its Context matching, or,
/// with no text, whole, as a group starred, with Starred only, or in the workset shown is; `within` such a group, every item matches.
fn visible(view: &View, group: &Group, within: Within) -> (usize, bool) {
    let within = view.filter.inner(group, within);
    let matches = |index: usize| view.filter.matches(view.model, view.product, index, within);
    let mut count = group.rows.iter().filter(|&&index| matches(index)).count();
    let mut shown = count > 0 || group.head.is_some_and(matches) || view.filter.whole(within);
    for child in &group.children {
        let (more, child_shown) = visible(view, child, within);
        count += more;
        shown |= child_shown;
    }
    (count, shown)
}

#[component]
fn Browser() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! { p { class: "status", "Reading..." } };
    };
    let page = state.page.read().clone();
    let Some(model) = shown_product(&hub, &page).cloned() else {
        return rsx! { p { class: "status", "No product in this folder." } };
    };
    let stars = state.stars.read().clone();
    let star_groups = state.star_groups.read().clone();
    let starred_only = *state.starred_only.read();
    let by = *state.search_by.read();
    let mut text = if by == SearchBy::Names { state.filter } else { state.contents };
    let typed = text.read().clone();
    // The workset shown, whose items and groups the tree shows, with Starred only, if on
    let shown_set = state.worksets.read().shown().cloned();
    let filter = tree_filter(state);
    let expanded = state.expanded.read().clone();
    let folded = state.folded.read().clone();
    // The tree: the row that names the hub, then the heading Products, neither a level, which names the product shown in its switch;
    // under it, the collections of that product, which has no row of its own
    let name = name_of(&model);
    let title = product_title(&model);
    let group = product_group(&model);
    let badges = badges(&model);
    let view = View {
        model: &model,
        product: &name,
        state,
        filter: &filter,
        page: &page,
        expanded: &expanded,
        folded: &folded,
        badges: &badges,
        stars: &stars,
        star_groups: &star_groups,
    };
    let filtering = filter.active();
    // The count at the end of the box: the rows that match, by names; the matches and the items, by contents
    let (rows, shown) = visible(&view, &group, Within::default());
    let count = match by {
        SearchBy::Names => format!("{rows}"),
        SearchBy::Contents => {
            let matches: usize = filter.found.get(&name).map_or(0, |found| found.values().map(|found| found.matches(&filter.text)).sum());
            format!("{matches} in {rows} items")
        }
    };
    let heading_count = if filtering { rows } else { total(&group) };
    let within = filter.inner(&group, Within::default());
    let placeholder = if by == SearchBy::Names { "Find items by ID or name" } else { "Search the text of the items" };
    let mut search_by = state.search_by;
    // The levels of the product shown: 1 its collections, closed, and 2 them open, to their groups, subfolders, and items; each sets
    // its level exactly, leaves the groups open in the other products as they are, and every filter
    let level_two: Vec<String> = group.children.iter().map(|child| child.key.clone()).collect();
    let set_level = {
        let name = name.clone();
        move |keys: Vec<String>| {
            let mut open = state.expanded;
            let mut open = open.write();
            open.retain(|key| hub::split(key).0 != name);
            open.extend(keys);
        }
    };
    let level = set_level.clone();
    let mut only = state.starred_only;
    let only_class = if starred_only { "toggle level star-only on" } else { "toggle level star-only" };
    let empty = filtering && !shown;
    let nothing_starred = stars.is_empty() && star_groups.is_empty();
    let empty_set = shown_set.as_ref().filter(|set| set.items.is_empty() && set.groups.is_empty()).map(|set| set.name.clone());
    // A workset may hold items of several products; one with none of the product shown says so
    let of_product = |key: &String| *key == product_key(&name) || hub::split(key).0 == name;
    let elsewhere = shown_set.as_ref().filter(|set| !set.items.iter().chain(&set.groups).any(of_product)).map(|set| set.name.clone());
    // The switch names the product shown; with several, its menu lists every product of the hub
    let several = hub.products.len() > 1;
    let menu_at = *controls.products.read();
    let choices: Vec<Element> = match menu_at {
        Some(_) => hub.products.iter().map(|other| product_choice(state, controls, other, name_of(other) == name)).collect(),
        None => Vec::new(),
    };
    let mut products_menu = controls.products;
    // The folder icons, muted, or coloured by their realm, as an icon theme colours the types of files
    let tree_class = if state.settings.read().folder_icons == FolderIcons::Realm { "sh-tree tint" } else { "sh-tree" };
    rsx! {
        div { class: "tree-bar",
            button { class: "toggle level", title: "The collections of the product shown, closed", onclick: move |_| level(Vec::new()), "L1" }
            button { class: "toggle level", title: "The collections of the product shown, open", onclick: move |_| set_level(level_two.clone()), "L2" }
            button {
                class: "{only_class}",
                title: "Starred only: the items starred, and the groups starred, whole, with the groups that hold them",
                aria_label: "Starred only",
                onclick: move |_| only.set(!starred_only),
                {icon(if starred_only { "star-filled" } else { "star" })}
            }
            WorksetBar {}
        }
        // The search, under the worksets: by names, the filter, or by contents, the text of the items
        div { class: "sh-searchbar",
            div { class: "sh-seg", role: "group", aria_label: "Search by",
                button { class: if by == SearchBy::Names { "on" } else { "" }, onclick: move |_| search_by.set(SearchBy::Names), "Names" }
                button { class: if by == SearchBy::Contents { "on" } else { "" }, onclick: move |_| search_by.set(SearchBy::Contents), "Contents" }
            }
            label { class: if typed.is_empty() { "sh-find" } else { "sh-find has" },
                {icon("filter")}
                input {
                    id: "tree-search",
                    r#type: "text",
                    placeholder: "{placeholder}",
                    value: "{typed}",
                    oninput: move |event| text.set(event.value()),
                    onkeydown: move |event| {
                        if event.key() == Key::Escape {
                            text.set(String::new());
                        }
                    },
                }
                if !typed.is_empty() {
                    span { class: "n", "{count}" }
                    button { class: "sh-iconbtn x", title: "Clear", onclick: move |_| text.set(String::new()), {icon("close")} }
                }
            }
        }
        div { class: "{tree_class}",
            // The hub, named until its config names it; then Products, with the switch of the product shown and its count
            div { class: "sh-row hub", style: "padding-left: 4px",
                span { class: "fi", {icon("spec-hub")} }
                span { class: "nm", "Specification Hub" }
            }
            div { class: "sh-row root", style: "padding-left: 4px",
                span { class: "tw" }
                span { class: "nm pri", "Products" }
                button {
                    class: "sh-switch",
                    disabled: !several,
                    title: if several { "The product shown; a click lists every product of the hub" } else { "The product shown, the one of the hub" },
                    onclick: move |event| {
                        event.stop_propagation();
                        let open = products_menu.peek().is_some();
                        controls.close_menus();
                        if !open {
                            // The menu opens under the switch
                            let (client, inside) = (event.client_coordinates(), event.element_coordinates());
                            products_menu.set(Some((client.x - inside.x, client.y - inside.y + 22.0)));
                        }
                    },
                    span { class: "sh-kind product", "PRD" }
                    span { class: "name", "{title}" }
                    if several { span { class: "chev", {icon("twisty-open")} } }
                }
                span { class: "end", span { class: "sh-count", "{heading_count}" } }
            }
            if let Some((x, y)) = menu_at {
                div { class: "sh-menu sh-products", role: "menu", style: "left: {x}px; top: {y}px", onclick: move |event| event.stop_propagation(),
                    {choices.into_iter()}
                }
            }
            if empty {
                p { class: "sh-empty",
                    if let Some(set) = empty_set {
                        "{set} holds nothing yet: open an item, and right click {set} to add it."
                    } else if let Some(set) = elsewhere {
                        "{set} holds nothing of {title}."
                    } else if starred_only && nothing_starred {
                        "Nothing is starred yet: the star of a row, or of a group, stars it."
                    } else {
                        "No item matches."
                    }
                }
            }
            for child in group.children.iter() {
                {group_view(&view, child, 1, within)}
            }
        }
    }
}

/// The title of a product, as its README gives it, or the name of its folder.
fn product_title(model: &Model) -> String {
    model.product.as_ref().map_or_else(|| name_of(model), |product| product.title.clone())
}

/// A product in the menu of the switch: a check on the one shown, its tile, its title, and its count; a click on another shows it.
fn product_choice(state: State, controls: WorksetControls, model: &Model, on: bool) -> Element {
    let name = name_of(model);
    let title = product_title(model);
    let count = total(&product_group(model));
    rsx! {
        div {
            key: "{name}",
            class: "mi",
            role: "menuitemradio",
            "aria-checked": "{on}",
            onclick: move |_| {
                controls.close_menus();
                if !on {
                    state.switch(&name);
                }
            },
            span { class: "check", if on { {icon("check")} } }
            span { class: "sh-kind product", "PRD" }
            span { "{title}" }
            span { class: "sh-count", "{count}" }
        }
    }
}

/// A group: its head, with its star, an arrow that opens or closes it, and its title, which opens its page; when open, its groups,
/// then its items. `within` a group starred, with Starred only, or in the workset shown, the group keeps its own state, open or closed.
fn group_view(view: &View, group: &Group, depth: usize, within: Within) -> Element {
    let model = view.model;
    let state = view.state;
    let filtering = view.filter.active();
    let (count, shown) = if filtering { visible(view, group, within) } else { (total(group), true) };
    if !shown {
        return rsx! {};
    }
    // With a text, every group with a match opens; with Starred only, or a workset shown, the groups down to what they show, and the
    // group that shows whole itself
    let listing = (view.filter.starred.is_some() && !within.starred) || (view.filter.workset.is_some() && !within.workset);
    let open = if !view.filter.text.is_empty() || listing { true } else { view.expanded.contains(&group.key) };
    let inner = view.filter.inner(group, within);
    let starred = view.star_groups.contains(&group.key);
    let key = group.key.clone();
    let toggle = group.key.clone();
    let title = group.title.clone();
    // A Context opens its page, and a folder, a group, or a Feature its own
    let target = match group.head {
        Some(head) => page_of(model, head),
        None => Page::Collection(group.key.clone()),
    };
    let selected = if *view.page == target { " sel" } else { "" };
    let status = group.head.and_then(|head| model.items[head].status()).unwrap_or_default().to_string();
    let tone = tone(&status);
    let twisty = if open { "twisty-open" } else { "twisty" };
    let indent = 4 + depth * 12;
    let rows: Vec<usize> = group.rows.iter().copied().filter(|&index| view.filter.matches(model, view.product, index, inner)).collect();
    // A Context is marked by its kind tile, a Feature by its own, and a folder or a group by the icon of a folder
    let mark = match (group.head, group.feature) {
        (Some(head), _) => kind_tile(model, head, false),
        (None, Some(_)) => feature_tile(),
        (None, None) => rsx! { span { class: "fi product", {icon(folder_icon(hub::split(&group.key).1))} } },
    };
    let name_class = if group.head.is_some() { "nm pri context" } else { "nm pri" };
    let controls = consume_context::<WorksetControls>();
    let pointed = target.clone();
    rsx! {
        div { key: "{key}", class: "group",
            div {
                class: "sh-row cat{selected}",
                style: "padding-left: {indent}px",
                onclick: move |event| state.click(&event, target.clone()),
                oncontextmenu: move |event| row_context(controls, event, pointed.clone()),
                span {
                    class: "tw",
                    onclick: move |event| {
                        event.stop_propagation();
                        state.toggle(&toggle);
                    },
                    {icon(twisty)}
                }
                {mark}
                span { class: "{name_class}", "{title}" }
                span { class: "end",
                    if !status.is_empty() { span { class: "sh-dot {tone}", title: "{status}" } }
                    span { class: "sh-count", "{count}" }
                    {star_button(state, Star::Group(group.key.clone()), &group.title, starred)}
                }
            }
            if open {
                for child in group.children.iter() {
                    {group_view(view, child, depth + 1, inner)}
                }
                if !rows.is_empty() {
                    ul { class: "rows",
                        for index in rows {
                            {row(view, index, depth + 1)}
                        }
                    }
                }
            }
        }
    }
}

fn row(view: &View, index: usize, depth: usize) -> Element {
    let state = view.state;
    let item = &view.model.items[index];
    // The row shows the qualified ID, but an item of the design its own, as its folder names its channel; its page, its star, and its
    // fold are by its key, its product before it
    let qid = if item.kind.is_design() { item.id.clone() } else { item.qid.clone() };
    let key = key_of(view.model, index);
    let open = Page::Item(key.clone());
    let selected = if *view.page == open { " sel" } else { "" };
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let tone = tone(&status);
    let problems = view.badges.problems[index];
    let todos = view.badges.todos[index];
    let starred = view.stars.contains(&key);
    let indent = 4 + depth * 12;
    // By contents, the lines that match go under the row, and its twisty folds them; the matches in its ID and name are its own
    let text = view.filter.text.clone();
    let found = match view.filter.by {
        SearchBy::Contents if !text.is_empty() => view.filter.found_in(view.product, index).cloned(),
        _ => None,
    };
    let matches = found.as_ref().map_or(0, |found| found.matches(&text));
    let lines = found.map(|found| found.lines).unwrap_or_default();
    let folded = view.folded.contains(&key);
    let twisty = if folded { "twisty" } else { "twisty-open" };
    let fold = key.clone();
    let mut folds = state.folded;
    let in_row = view.filter.found_in(view.product, index).map_or(0, |found| found.in_row);
    let controls = consume_context::<WorksetControls>();
    let pointed = open.clone();
    rsx! {
        li {
            key: "{key}",
            class: "sh-row{selected}",
            style: "padding-left: {indent}px",
            title: "{name}",
            onclick: move |event| state.click(&event, open.clone()),
            oncontextmenu: move |event| row_context(controls, event, pointed.clone()),
            span {
                class: "tw",
                onclick: move |event| {
                    event.stop_propagation();
                    let mut folds = folds.write();
                    if !folds.remove(&fold) {
                        folds.insert(fold.clone());
                    }
                },
                if !lines.is_empty() { {icon(twisty)} }
            }
            {kind_tile(view.model, index, false)}
            span { class: "id", {highlighted(&qid, &text)} }
            span { class: "nm", {highlighted(&name, &text)} }
            span { class: "end",
                if matches > 0 { span { class: "sh-count", title: "matches", "{matches}" } }
                if problems > 0 { span { class: "sh-count danger", title: "problems", "{problems}" } }
                if todos > 0 { span { class: "sh-count warning", title: "open questions, the // TODO marks", "{todos}" } }
                if !status.is_empty() { span { class: "sh-dot {tone}", title: "{status}" } }
                {star_button(state, Star::Item(key.clone()), &qid, starred)}
            }
        }
        if !folded {
            for (n, line) in lines.iter().enumerate() {
                {hit_row(state, &key, line, &text, in_row + lines[..n].iter().map(|line| occurrences(line, &text)).sum::<usize>(), indent + 12)}
            }
        }
    }
}

/// A line of an item that matches the search by contents, under its row: a click opens the item, with the match selected, the
/// how-manyeth on its page.
fn hit_row(state: State, key: &str, line: &str, text: &str, nth: usize, indent: usize) -> Element {
    let open = Page::Item(key.to_string());
    let search = text.to_string();
    let shown = excerpt(line, text);
    rsx! {
        li {
            key: "{key}#{nth}",
            class: "sh-row hit",
            style: "padding-left: {indent}px",
            title: "{line}",
            onclick: move |_| {
                state.open(open.clone());
                select_on_page(&search, nth);
            },
            span { class: "tw" }
            span { class: "ln", {highlighted(&shown, text)} }
        }
    }
}

/// The star of an item or of a group, named in its label: filled in `star` when it is starred, and an outline, shown to star it while
/// the mouse is over a row or the head of a group.
fn star_button(state: State, star: Star, name: &str, starred: bool) -> Element {
    let (class, label) = if starred { ("sh-star on", format!("Unstar {name}")) } else { ("sh-star", format!("Star {name}")) };
    let shape = if starred { "star-filled" } else { "star" };
    rsx! {
        button {
            class: "{class}",
            title: "{label}",
            aria_label: "{label}",
            onclick: move |event| {
                event.stop_propagation();
                state.toggle_star(&star);
            },
            {icon(shape)}
        }
    }
}

/// The colour of a status, in the design system's words: approved and verified a success, proposed an information, rejected a danger,
/// and anything else neutral; a status is always shown with its word, in a badge or the title of a dot.
fn tone(status: &str) -> &'static str {
    match status {
        "approved" | "verified" | "pass" | "success" => "success",
        "proposed" | "in progress" => "info",
        "rejected" | "fail" => "danger",
        "in review" => "warning",
        _ => "",
    }
}

/// The letters of the kind tile of an item, the colour of its realm being the product's: the codes of the design system, e.g. `UC`, `E`,
/// `CTX`, and short ones of their own for the kinds it does not name, e.g. `SH` for a Stakeholder.
fn kind_code(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    let code = match item.kind {
        Kind::Stakeholder => "SH",
        Kind::ExternalSpec => "ES",
        Kind::Origin => "ORG",
        Kind::ProductGoal => "G",
        Kind::ProductNonGoal => "NG",
        Kind::Role => "RL",
        Kind::RoleGroup => "RG",
        Kind::ExternalSystem => "SYS",
        Kind::Actor => "A",
        Kind::Channel => "CH",
        Kind::Variation => "VAR",
        Kind::ModelElement => return element_code(item.element_type()),
        Kind::BusinessRule => "BR",
        Kind::ProductRequirement | Kind::UCRequirement => "R",
        Kind::AccessRule => "AR",
        Kind::Grant => "GR",
        Kind::Knowledge => "KB",
        Kind::ArchitectureConstraint | Kind::UIUXConstraint => "C",
        Kind::UseCase => "UC",
        Kind::Path => "PTH",
        Kind::ActionStep | Kind::ReferenceStep => "STP",
        Kind::Context => "CTX",
        Kind::Review => "RV",
        Kind::Scenario => "SC",
        Kind::Shell => "SHL",
        Kind::InteractionContext => "IC",
        Kind::Component => "CMP",
    };
    code.to_string()
}

/// The letters of a model element by its type: `E` an Entity, `VO` a ValueObject, and the capitals of any other type, e.g. `DE` a
/// DomainEvent, or its first two letters.
fn element_code(element_type: Option<&str>) -> String {
    match element_type {
        Some("Entity") => "E".to_string(),
        Some("ValueObject") => "VO".to_string(),
        Some("Lookup") => "LK".to_string(),
        Some(other) => {
            let capitals: String = other.chars().filter(char::is_ascii_uppercase).collect();
            if capitals.len() >= 2 { capitals } else { other.chars().take(2).collect::<String>().to_uppercase() }
        }
        None => "ME".to_string(),
    }
}

/// The kind tile of an item, before its ID in every row, tab, link, and chip; large in the head of its page.
fn kind_tile(model: &Model, index: usize, large: bool) -> Element {
    let code = kind_code(model, index);
    let title = type_of(model, index);
    let class = if large { "sh-kind product lg" } else { "sh-kind product" };
    rsx! {
        span { class: "{class}", title: "{title}", "{code}" }
    }
}

/// The kind tile of a Feature, a `.feature` file of Scenarios, which is no item.
fn feature_tile() -> Element {
    rsx! {
        span { class: "sh-kind product", title: "Feature", "FT" }
    }
}

/// The type of an item as a row shows it: the type of a ModelElement, e.g. Entity, and the kind of any other item, e.g. Role.
fn type_of(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    match (item.kind, item.element_type()) {
        (Kind::ModelElement, Some(element_type)) => element_type.to_string(),
        (kind, _) => kind.name().to_string(),
    }
}

// --- the worksets of the tree

/// What the worksets of the tree have open: the menu Worksets, the menu of a right click on a workset, and the dialog of `+` and of
/// Rename; and the workset dragged, with where it would go.
#[derive(Clone, Copy)]
struct WorksetControls {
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

/// A menu of a right click: at a point of the window, for a page, on what it was opened on; its submenu to the left when the window has
/// no room to its right.
#[derive(Clone, Debug, PartialEq)]
struct ContextMenu {
    x: f64,
    y: f64,
    page: Page,
    on: MenuOn,
    flip: bool,
}

/// What a menu of a right click was opened on: the page, which has Back and Forward; a row of the tree; or a tab, by its position, which
/// has Close, Close Others, and Close to the Right, as VS Code has them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum MenuOn {
    Page,
    Row,
    Tab(usize),
}

/// The palette of Open on Remote From…, as VS Code's quick pick: what it opens, placed in its repo; the branches and the tags of the
/// remote, and the branch that the checkout tracks; what is typed; and the choice, among those that match.
#[derive(Clone, Debug, PartialEq)]
struct Picker {
    placed: crate::remote::Placed,
    refs: Vec<crate::remote::Ref>,
    tracked: String,
    query: String,
    chosen: usize,
}

/// A workset, by where it is: its place, and its position there.
type At = (Place, usize);

/// The dialog of a workset: a new one, made of the starred items, or one renamed, with its name and its location as typed.
#[derive(Clone, Debug, PartialEq)]
struct Dialog {
    editing: Option<(Place, usize)>,
    name: String,
    place: Place,
}

impl WorksetControls {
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

    fn open_dialog(mut self, dialog: Dialog) {
        self.close_menus();
        self.dialog.set(Some(dialog));
        // The name ready to type, all of it selected
        let _ = document::eval("setTimeout(() => { const name = document.getElementById('workset-name'); name?.focus(); name?.select(); }, 30);");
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

    /// Marks where the workset dragged would go, while one is dragged.
    fn hover(mut self, place: Place, before: Option<usize>) {
        if self.dragged.peek().is_some() && *self.over.peek() != Some((place, before)) {
            self.over.set(Some((place, before)));
        }
    }

    /// Drops the workset dragged before a workset, or at the end of a place; dropped on itself, it stays, and the click shows it.
    fn drop_at(self, state: State, place: Place, before: Option<usize>) {
        if let Some(from) = *self.dragged.peek()
            && Some(from) != before.map(|at| (place, at))
        {
            let mut worksets = state.worksets;
            worksets.write().move_to(from, place, before);
        }
        self.end_drag();
    }
}

/// Shows a workset, its items and groups, or, with none, the whole tree; showing one turns Starred only off, since the stars that made
/// it left Starred.
fn show(state: State, name: Option<String>) {
    if name.is_some() {
        let mut only = state.starred_only;
        only.set(false);
    }
    let mut worksets = state.worksets;
    worksets.write().shown = name;
}

/// What the page open puts into a workset: an item, by its key, or a group of the tree, by its key, which shows whole: a folder, a group
/// of its items, a Feature, or a Context; whether it is a group, its key, and its label, what is its own in its product; none for a
/// Product page.
fn open_entry(hub: &Hub, page: &Page) -> Option<(bool, String, String)> {
    match page {
        Page::Item(key) => match hub.item(key) {
            Some((model, index)) if model.items[index].kind == Kind::Context => {
                Some((true, format!("{}:contexts/{}", name_of(model), model.items[index].id), model.items[index].qid.clone()))
            }
            Some((model, index)) => Some((false, key.clone(), model.items[index].qid.clone())),
            None => None,
        },
        Page::Collection(key) => Some((true, key.clone(), hub::split(key).1.to_string())),
        Page::Product(_) => None,
    }
}

/// The worksets on the bar of the tree, after L1, L2, and Starred only, the one shown marked; then the menu Worksets, with the number
/// of its worksets, and `+`.
#[component]
fn WorksetBar() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let sets = state.worksets.read().clone();
    let shown = sets.shown.clone();
    let over = *controls.over.read();
    let menu_at = *controls.menu.read();
    let is_shown = |set: &state::Workset| shown.as_deref() == Some(set.name.as_str());
    let bar: Vec<Element> = sets.bar.iter().enumerate().map(|(at, set)| workset_button(state, controls, (Place::Bar, at), set, is_shown(set), over)).collect();
    let menu: Vec<Element> = sets.menu.iter().enumerate().map(|(at, set)| workset_button(state, controls, (Place::Menu, at), set, is_shown(set), over)).collect();
    let bar_end = if over == Some((Place::Bar, None)) { "separator drop over" } else { "separator drop" };
    let menu_end = if over == Some((Place::Menu, None)) { "view-item end over" } else { "view-item end" };
    // The workset shown from the menu names the menu's button, so that it is plain which one is shown
    let in_menu = sets.menu.iter().find(|set| is_shown(set)).map(|set| set.name.clone());
    let menu_class = if menu_at.is_some() || over == Some((Place::Menu, None)) || in_menu.is_some() { "toggle level on" } else { "toggle level" };
    let menu_count = sets.menu.len();
    let held = if menu_count == 1 { "1 workset".to_string() } else { format!("{menu_count} worksets") };
    let menu_title = match &in_menu {
        Some(name) => format!("{name} is shown; the menu holds {held}; drop a workset here to move it into the menu"),
        None => "The other worksets; drop a workset here to move it into the menu".to_string(),
    };
    let empty = sets.menu.is_empty();
    let mut menu_signal = controls.menu;
    // The menu opens under its button
    let below = |event: &MouseEvent| {
        let (client, inside) = (event.client_coordinates(), event.element_coordinates());
        (client.x - inside.x, client.y - inside.y + 24.0)
    };
    rsx! {
        if !sets.bar.is_empty() { span { class: "separator", "|" } }
        {bar.into_iter()}
        span {
            class: "{bar_end}",
            title: "Drop a workset here to put it at the end of the bar",
            onmouseenter: move |_| controls.hover(Place::Bar, None),
            onmouseup: move |event| {
                if controls.dragged.peek().is_some() {
                    event.stop_propagation();
                    controls.drop_at(state, Place::Bar, None);
                }
            },
            "|"
        }
        button {
            class: "{menu_class}",
            title: "{menu_title}",
            onclick: move |event| {
                event.stop_propagation();
                let open = menu_signal.peek().is_some();
                controls.close_menus();
                if !open {
                    menu_signal.set(Some(below(&event)));
                }
            },
            // Dragged over, the menu opens, so that the workset can go at its place in it
            onmouseenter: move |event| {
                if controls.dragged.peek().is_some() {
                    controls.hover(Place::Menu, None);
                    if menu_signal.peek().is_none() {
                        menu_signal.set(Some(below(&event)));
                    }
                }
            },
            onmouseup: move |event| {
                if controls.dragged.peek().is_some() {
                    event.stop_propagation();
                    controls.drop_at(state, Place::Menu, None);
                }
            },
            if let Some(name) = in_menu {
                "{name} ▾"
            } else {
                "Worksets "
                span { class: "sh-count", "{menu_count}" }
                " ▾"
            }
        }
        button {
            class: "toggle level",
            title: "A new workset, of the items starred",
            onclick: move |event| {
                event.stop_propagation();
                controls.open_dialog(Dialog { editing: None, name: String::new(), place: Place::Bar });
            },
            "+"
        }
        if let Some((x, y)) = menu_at {
            div {
                class: "views-menu",
                style: "left: {x}px; top: {y}px",
                onclick: move |event| event.stop_propagation(),
                {menu.into_iter()}
                div {
                    class: "{menu_end}",
                    onmouseenter: move |_| controls.hover(Place::Menu, None),
                    onmouseup: move |event| {
                        if controls.dragged.peek().is_some() {
                            event.stop_propagation();
                            controls.drop_at(state, Place::Menu, None);
                        }
                    },
                    if empty { "No worksets here: drag one here, or make one of the items starred with +" }
                }
            }
        }
    }
}

/// A workset on the bar, or in the menu: a click shows it, and a click on the one shown shows the whole tree again; pressing drags
/// it, and a right click opens its menu.
fn workset_button(state: State, controls: WorksetControls, at: (Place, usize), set: &state::Workset, shown: bool, over: Option<(Place, Option<usize>)>) -> Element {
    let name = set.name.clone();
    let chosen = set.name.clone();
    let dragged = *controls.dragged.peek() == Some(at);
    let mut class = String::from(if at.0 == Place::Bar { "toggle level view" } else { "view-item" });
    if shown {
        class.push_str(" on");
    }
    if over == Some((at.0, Some(at.1))) && !dragged {
        class.push_str(" over");
    }
    let title = if shown { "Shown: a click shows the whole tree; drag to move it; right click to add the item open, and more" } else { "A click shows its items; drag to move it; right click to add the item open, and more" };
    rsx! {
        button {
            key: "{name}",
            class: "{class}",
            title: "{title}",
            onmousedown: move |event| {
                if event.trigger_button() == Some(MouseButton::Primary) {
                    // No text is selected as it is dragged
                    event.prevent_default();
                    let mut dragged = controls.dragged;
                    dragged.set(Some(at));
                }
            },
            onmouseenter: move |_| controls.hover(at.0, Some(at.1)),
            onmouseup: move |event| {
                if controls.dragged.peek().is_some() {
                    event.stop_propagation();
                    controls.drop_at(state, at.0, Some(at.1));
                }
            },
            onclick: move |_| {
                show(state, if shown { None } else { Some(chosen.clone()) });
                controls.close_menus();
            },
            oncontextmenu: move |event| {
                event.prevent_default();
                event.stop_propagation();
                let point = event.client_coordinates();
                let mut actions = controls.actions;
                actions.set(Some((at, point.x, point.y)));
            },
            "{name}"
        }
    }
}

/// The menu of a right click on a workset: Add or Remove the item open, then Rename, Move, and Delete; deleting it removes its list,
/// never the items.
#[component]
fn WorksetActions() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let Some((at, x, y)) = *controls.actions.read() else {
        return rsx! {};
    };
    let other = if at.0 == Place::Bar { Place::Menu } else { Place::Bar };
    let move_label = if other == Place::Menu { "Move to the menu" } else { "Move to the bar" };
    let mut worksets = state.worksets;
    // The item open, or its folder, group, Feature, or Context, and whether the workset holds it
    let entry = (*state.hub.read()).clone().and_then(|hub| open_entry(&hub, &state.page.read()));
    let held = entry.as_ref().is_some_and(|(group, key, _)| {
        worksets.read().get(at).is_some_and(|set| if *group { set.groups.contains(key) } else { set.items.contains(key) })
    });
    rsx! {
        div {
            class: "actions",
            style: "left: {x}px; top: {y}px",
            onclick: move |event| event.stop_propagation(),
            if let Some((group, key, label)) = entry {
                button {
                    onclick: move |_| {
                        if let Some(set) = worksets.write().get_mut(at) {
                            let list = if group { &mut set.groups } else { &mut set.items };
                            if held {
                                list.retain(|other| *other != key);
                            } else {
                                list.push(key.clone());
                            }
                        }
                        controls.close_menus();
                    },
                    if held { "Remove {label}" } else { "Add {label}" }
                }
            }
            button {
                onclick: move |_| {
                    let name = worksets.peek().get(at).map(|set| set.name.clone());
                    if let Some(name) = name {
                        controls.open_dialog(Dialog { editing: Some(at), name, place: at.0 });
                    }
                },
                "Rename"
            }
            button {
                onclick: move |_| {
                    worksets.write().move_to(at, other, None);
                    controls.close_menus();
                },
                "{move_label}"
            }
            button {
                class: "delete",
                onclick: move |_| {
                    let mut sets = worksets.write();
                    let shown = sets.get(at).is_some_and(|set| sets.shown.as_deref() == Some(set.name.as_str()));
                    sets.remove(at);
                    if shown {
                        sets.shown = None;
                    }
                    drop(sets);
                    controls.close_menus();
                },
                "Delete"
            }
        }
    }
}

/// The dialog of `+`, and of Rename: the name of the workset and its location; a new one takes the items starred, and says how many;
/// a name that another workset has says so, and replaces it.
#[component]
fn WorksetDialog() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let Some(dialog) = controls.dialog.read().clone() else {
        return rsx! {};
    };
    let name = dialog.name.trim().to_string();
    let taken = state.worksets.read().find(&name).is_some_and(|at| Some(at) != dialog.editing);
    let title = if dialog.editing.is_some() { "Rename workset" } else { "New workset" };
    let save_label = if taken { "Replace" } else { "Save" };
    let place = dialog.place;
    let starred = state.stars.read().len() + state.star_groups.read().len();
    let takes = match starred {
        0 => "Nothing is starred: it starts empty, and the right click on its chip adds the item open".to_string(),
        1 => "It takes the one row starred, which leaves Starred".to_string(),
        count => format!("It takes the {count} rows starred, which leave Starred"),
    };
    let mut typed = controls.dialog;
    rsx! {
        div { class: "overlay",
            div { class: "dialog",
                h3 { "{title}" }
                label { class: "field",
                    span { class: "field-label", "Name" }
                    input {
                        id: "workset-name",
                        r#type: "text",
                        value: "{dialog.name}",
                        oninput: move |event| {
                            if let Some(dialog) = typed.write().as_mut() {
                                dialog.name = event.value();
                            }
                        },
                        onkeydown: move |event| {
                            if event.key() == Key::Enter {
                                save_workset(state, controls);
                            }
                        },
                    }
                }
                div { class: "field",
                    span { class: "field-label", "Location" }
                    label {
                        input {
                            r#type: "radio",
                            name: "workset-place",
                            checked: place == Place::Bar,
                            onchange: move |_| {
                                if let Some(dialog) = typed.write().as_mut() {
                                    dialog.place = Place::Bar;
                                }
                            },
                        }
                        "Bar"
                    }
                    label {
                        input {
                            r#type: "radio",
                            name: "workset-place",
                            checked: place == Place::Menu,
                            onchange: move |_| {
                                if let Some(dialog) = typed.write().as_mut() {
                                    dialog.place = Place::Menu;
                                }
                            },
                        }
                        "Menu Worksets"
                    }
                }
                if dialog.editing.is_none() { p { class: "note", "{takes}" } }
                if taken { p { class: "warning", "A workset named {name} exists" } }
                div { class: "dialog-buttons",
                    button { class: "toggle", onclick: move |_| typed.set(None), "Cancel" }
                    button { class: "toggle on", disabled: name.is_empty(), onclick: move |_| save_workset(state, controls), "{save_label}" }
                }
            }
        }
    }
}

/// Saves the workset of the dialog: a new one, of the items and groups starred, which leave Starred, at the end of its location, and
/// shown; or the one renamed, where it was, shown still if it was.
fn save_workset(state: State, controls: WorksetControls) {
    let mut dialog = controls.dialog;
    let Some(typed) = dialog.peek().clone() else { return };
    let name = typed.name.trim().to_string();
    if name.is_empty() {
        return;
    }
    let mut worksets = state.worksets;
    match typed.editing {
        Some(at) => {
            let mut sets = worksets.write();
            let Some(old) = sets.get(at).cloned() else { return };
            let shown = sets.shown.as_deref() == Some(old.name.as_str());
            sets.store(Some(at), typed.place, state::Workset { name: name.clone(), ..old });
            if shown {
                sets.shown = Some(name);
            }
        }
        None => {
            let (mut stars, mut star_groups) = (state.stars, state.star_groups);
            let set = state::Workset { name: name.clone(), items: stars.peek().iter().cloned().collect(), groups: star_groups.peek().iter().cloned().collect() };
            worksets.write().store(None, typed.place, set);
            stars.set(BTreeSet::new());
            star_groups.set(BTreeSet::new());
            show(state, Some(name));
        }
    }
    dialog.set(None);
}

// --- the tabs of the editor, and the breadcrumbs under them

/// The tabs of the editor, one strip for every product, with the breadcrumbs of the page of the active tab under them.
#[component]
fn EditorTabs() -> Element {
    let state = use_context::<State>();
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! {};
    };
    let tabs = state.tabs.read().clone();
    let active = *state.active.read();
    let closable = tabs.len() > 1;
    let shown: Vec<Element> = tabs.iter().enumerate().map(|(at, tab)| tab_view(&hub, state, at, tab, at == active, closable)).collect();
    let page = state.page.read().clone();
    rsx! {
        div { class: "sh-tabs", role: "tablist", {shown.into_iter()} }
        {crumbs(&hub, state, &page)}
    }
}

/// What a tab names: the mark of its page, its label, and its title, which names its product too.
fn tab_label(hub: &Hub, page: &Page) -> (Element, String, String) {
    let Some(model) = shown_product(hub, page) else {
        return (rsx! {}, String::new(), String::new());
    };
    let product = product_title(model);
    match page {
        Page::Product(_) => (rsx! { span { class: "sh-kind product", title: "Product", "PRD" } }, product.clone(), format!("{product}, its Product page")),
        Page::Item(key) => match hub.item(key) {
            Some((model, index)) => {
                let item = &model.items[index];
                let label = match &item.name {
                    Some(name) if *name != item.qid => format!("{} {name}", item.qid),
                    _ => item.qid.clone(),
                };
                (kind_tile(model, index, false), label.clone(), format!("{label}, of {product}"))
            }
            None => (rsx! {}, hub::split(key).1.to_string(), String::new()),
        },
        Page::Collection(key) => {
            let path = hub::split(key).1;
            let groups = groups(model);
            let group = find_group(&groups, path);
            let title = group.map_or_else(|| path.to_string(), |group| group.title.clone());
            let mark = match group.and_then(|group| group.feature) {
                Some(_) => feature_tile(),
                None => rsx! { span { class: "fi product", {icon(folder_icon(path))} } },
            };
            (mark, title.clone(), format!("{title}, of {product}"))
        }
    }
}

/// A tab: a click shows its page, a double click makes a preview tab a regular tab, and its ×, or a middle click, closes it, but the
/// last tab, which has no ×.
fn tab_view(hub: &Hub, state: State, at: usize, tab: &state::EditorTab, on: bool, closable: bool) -> Element {
    let (mark, label, title) = tab_label(hub, &tab.page);
    let controls = consume_context::<WorksetControls>();
    let pointed = tab.page.clone();
    let pinned = tab.pinned;
    // A tab dragged is dimmed, and the tab it is over shows the edge it would go to: its left, from its right, or its right
    let mut dragging = controls.tab_drag;
    let drag = match *dragging.read() {
        Some((from, _)) if from == at => " dragged",
        Some((from, Some(over))) if over == at && from > at => " drop-before",
        Some((from, Some(over))) if over == at && from < at => " drop-after",
        _ => "",
    };
    let state_class = match (on, tab.preview) {
        (true, true) => "sh-tab on preview",
        (true, false) => "sh-tab on",
        (false, true) => "sh-tab preview",
        (false, false) => "sh-tab",
    };
    let class = format!("{state_class}{}{drag}", if pinned { " pinned" } else { "" });
    let page = tab.page.clone();
    rsx! {
        div {
            key: "{at}",
            class: "{class}",
            role: "tab",
            "aria-selected": "{on}",
            title: "{title}",
            onclick: move |_| state.open_as(page.clone(), 0.0, Opening::Show),
            ondoubleclick: move |_| state.keep(at),
            // A right click opens its menu: Close, Close Others, and Close to the Right
            oncontextmenu: move |event| {
                event.prevent_default();
                event.stop_propagation();
                let point = event.client_coordinates();
                open_context(controls, point.x, point.y, pointed.clone(), MenuOn::Tab(at));
            },
            // A middle click closes it, but a tab pinned, as in VS Code, with no scrolling of the page that a middle button starts; the
            // primary button presses it to drag it
            onmousedown: move |event| match event.trigger_button() {
                Some(MouseButton::Auxiliary) => event.prevent_default(),
                Some(MouseButton::Primary) => dragging.set(Some((at, None))),
                _ => {}
            },
            // A tab pressed and taken over another goes there once it is let go of
            onmouseenter: move |event| {
                let Some((from, _)) = *dragging.peek() else { return };
                if event.held_buttons().contains(MouseButton::Primary) {
                    dragging.set(Some((from, (from != at).then_some(at))));
                } else {
                    dragging.set(None);
                }
            },
            onmouseup: move |event| {
                let dragged = *dragging.peek();
                if let Some((from, Some(over))) = dragged {
                    dragging.set(None);
                    state.move_tab(from, over);
                    return;
                }
                if closable && !pinned && event.trigger_button() == Some(MouseButton::Auxiliary) {
                    event.stop_propagation();
                    state.close_tab(at);
                }
            },
            {mark}
            span { class: "lbl", "{label}" }
            // A tab pinned has its pin where the × is, which unpins it
            if pinned {
                span {
                    class: "x pin",
                    role: "button",
                    title: "Unpin",
                    onclick: move |event| {
                        event.stop_propagation();
                        state.set_pinned(at, false);
                    },
                    {icon("pin")}
                }
            } else if closable {
                span {
                    class: "x",
                    role: "button",
                    title: "Close",
                    onclick: move |event| {
                        event.stop_propagation();
                        state.close_tab(at);
                    },
                    {icon("close")}
                }
            }
        }
    }
}

/// The breadcrumbs of a page: its product, then the folders, the groups, the Context, and the Feature down to it, then its item, the
/// part of an item after the item; each opens its page, as a link does.
fn crumbs(hub: &Hub, state: State, page: &Page) -> Element {
    let Some(model) = shown_product(hub, page) else {
        return rsx! {};
    };
    let name = name_of(model);
    let mut parts: Vec<(String, Page)> = vec![(product_title(model), Page::Product(name.clone()))];
    let (path, items) = match page {
        Page::Product(_) => (String::new(), Vec::new()),
        Page::Item(key) => match hub.item(key) {
            Some((model, index)) => {
                let top = model.top(index);
                let items = if top == index { vec![index] } else { vec![top, index] };
                (tree_place(model, top), items)
            }
            None => (String::new(), Vec::new()),
        },
        Page::Collection(key) => (hub::split(key).1.to_string(), Vec::new()),
    };
    let groups = groups(model);
    let mut prefix = String::new();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(part);
        if let Some(group) = find_group(&groups, &prefix) {
            let target = group.head.map_or_else(|| collection_page_of(model, &prefix), |head| page_of(model, head));
            parts.push((group.title.clone(), target));
        }
    }
    for index in items {
        let item = &model.items[index];
        let label = if item.label.is_empty() || index == model.top(index) { item.qid.clone() } else { item.label.clone() };
        parts.push((label, page_of(model, index)));
    }
    let last = parts.len() - 1;
    rsx! {
        div { class: "sh-crumbs",
            for (at, (label, target)) in parts.into_iter().enumerate() {
                if at > 0 { span { class: "sep", {icon("twisty")} } }
                if at == last {
                    span { class: "cur", "{label}" }
                } else {
                    a { class: "crumb", onclick: move |event| state.click(&event, target.clone()), "{label}" }
                }
            }
        }
    }
}

// --- the pages

#[component]
fn PageView() -> Element {
    let state = use_context::<State>();
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! { p { class: "status", "Reading the specification..." } };
    };
    // A page is drawn from the model of its product; a page whose product is gone shows the first product
    let page = state.page.read().clone();
    let local = match &page {
        Page::Product(_) => "",
        Page::Item(key) | Page::Collection(key) => hub::split(key).1,
    };
    let Some(model) = shown_product(&hub, &page).cloned() else {
        return rsx! { p { class: "status", "No product in this folder." } };
    };
    match &page {
        Page::Product(_) => home(&model, state, None),
        Page::Item(_) => match model.by_qid.get(local) {
            Some(&index) => item_page(&model, state, index),
            // --open takes the path of a folder, a group, or a Feature too, e.g. `shop:actors/guests` or `shop:normative/pos`
            None if find_group(&groups(&model), local).is_some() => collection_page(&model, state, local),
            None => home(&model, state, Some(local)),
        },
        Page::Collection(_) => collection_page(&model, state, local),
    }
}

/// The page of a folder, a collection or a subfolder, or of a group of the items of a folder: its title; the text of the index of the
/// folder before its first `##`, or what the group holds, from its header, and the paragraph before its table; its groups, its
/// subfolders, or the Contexts of `contexts`; then the table of its items and its Features, as `check.py --fix` writes it. A Feature has
/// a page of its own.
fn collection_page(model: &Model, state: State, path: &str) -> Element {
    let groups = groups(model);
    let Some(group) = find_group(&groups, path) else {
        return home(model, state, Some(path));
    };
    if let Some(feature) = group.feature {
        return feature_page(model, state, group, feature);
    }
    let title = group.title.clone();
    // A group says what it holds in its header, and a folder in the text of its index; a group is of the folder whose index holds it
    let of_folder = model.group(path);
    let folder = of_folder.map_or(path, |(index, _)| index.path.as_str());
    let text = match of_folder {
        Some((_, of)) => [vec![of.description.clone(), String::new()], of.text.clone()].concat(),
        None => model.index_by_path.get(path).map_or(Vec::new(), |&index| model.indexes[index].text.clone()),
    };
    let file = match of_folder {
        Some((index, of)) => format!("{}/README.md:{}", index.path, of.line),
        None => path.to_string(),
    };
    let in_context = path.strip_prefix("contexts/").and_then(|rest| rest.split_once('/')).and_then(|(context, _)| model.by_qid.get(context).copied());
    let collection = !path.contains('/') || (in_context.is_some() && path.matches('/').count() == 2);
    let label = match of_folder {
        Some(_) => "Group",
        None if collection => "Collection",
        None => "Subfolder",
    };
    // A group is of its folder, then of its context, if any; a folder of its context
    let joint = if of_folder.is_some() { "·" } else { "of" };
    // Its groups, its subfolders, or its Contexts, each a row; its Features are rows of the table of its items
    let contexts: Vec<&Group> = group.children.iter().filter(|child| child.head.is_some()).collect();
    let (grouped, subfolders): (Vec<&Group>, Vec<&Group>) =
        group.children.iter().filter(|child| child.head.is_none() && child.feature.is_none()).partition(|child| model.group(&child.key).is_some());
    let features: Vec<usize> = group.children.iter().filter_map(|child| child.feature).collect();
    let item_count = group.rows.len() + features.len();
    let star = Star::Group(format!("{}:{path}", name_of(model)));
    let starred = state.is_starred(&star);
    // The navigation map of a channel, which `check.py --fix` writes in the folder of its design, opens in a window of its own
    let map = path.strip_prefix("design/channels/").filter(|rest| !rest.contains('/')).and_then(|channel| map_of(model, channel));
    let root = model.root.to_string_lossy().into_owned();
    rsx! {
        article {
            div { class: "sh-head",
                div { class: "kindline",
                    span { class: "fi product", {icon(folder_icon(path))} }
                    span { "{label}" }
                    if of_folder.is_some() { span { "of" } {folder_chip(model, state, folder)} }
                    if let Some(context) = in_context { span { "{joint}" } {chip(model, state, context)} }
                    span { class: "file", "{file}" }
                }
                h1 {
                    span { "{title}" }
                    span { class: "acts",
                        if let Some((page, title)) = &map { {open_page_button(&root, page, title, "Navigation map")} }
                        {star_button(state, star, &title, starred)}
                    }
                }
            }
            {text_view(model, state, &text)}
            {children_section(model, state, "Contexts", &contexts)}
            {children_section(model, state, "Groups", &grouped)}
            {children_section(model, state, "Subfolders", &subfolders)}
            if item_count > 0 {
                section { class: "sh-sec",
                    h2 { "Items" span { class: "sh-count", "{item_count}" } }
                    {items_table(model, state, folder, &group.rows, &features)}
                }
            }
        }
    }
}

/// A link to the page of a folder: the icon of its folder and its title.
fn folder_chip(model: &Model, state: State, path: &str) -> Element {
    let title = model.index_by_path.get(path).map_or_else(|| path.to_string(), |&index| model.indexes[index].title.clone());
    let target = collection_page_of(model, path);
    rsx! {
        a { class: "chip", title: "{path}", onclick: move |event| state.click(&event, target.clone()),
            span { class: "fi product", {icon(folder_icon(path))} }
            span { "{title}" }
        }
    }
}

/// The groups, the subfolders, or the Contexts of a folder on its page, under their heading, none when it has none.
fn children_section(model: &Model, state: State, heading: &str, children: &[&Group]) -> Element {
    if children.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "sh-sec",
            h2 { "{heading}" span { class: "sh-count", "{children.len()}" } }
            table { class: "sh-links",
                for child in children.iter() {
                    {child_row(model, state, child)}
                }
            }
        }
    }
}

/// A group, a subfolder, a collection of a Context, or a Context on the page that holds it: its title, the first sentence of what it
/// holds, and its number of items.
fn child_row(model: &Model, state: State, group: &Group) -> Element {
    let key = group.key.clone();
    let title = group.title.clone();
    let (target, sentence) = match (group.head, model.group(&group.key)) {
        (Some(head), _) => (page_of(model, head), first_sentence(&model.items[head].description)),
        (None, Some((_, of))) => (collection_page_of(model, &group.key), of.description.clone()),
        (None, None) => {
            let text = model.index_by_path.get(&group.key).map_or(String::new(), |&index| paragraph(&model.indexes[index].text));
            (collection_page_of(model, &group.key), first_sentence(&text))
        }
    };
    let count = total(group);
    // A Context is marked by its kind tile, a group or a subfolder by the icon of a folder
    let mark = match group.head {
        Some(head) => kind_tile(model, head, false),
        None => rsx! { span { class: "fi product", {icon(folder_icon(&group.key))} } },
    };
    rsx! {
        tr { key: "{key}",
            td { a { class: "chip", onclick: move |event| state.click(&event, target.clone()), {mark} span { "{title}" } } }
            td { class: "nm", {rich(model, state, &sentence)} }
            td { span { class: "sh-count", "{count}" } }
        }
    }
}

/// The columns of the table of the items of a folder, as `check.py --fix` writes them in its README.md.
#[derive(Clone, Copy, PartialEq)]
enum Columns {
    /// A folder of one kind: the columns of its kind.
    Kind(Kind),
    /// A folder of several kinds: a column Type, and the status when its kinds have one.
    Kinds { status: bool },
    /// The `verification/` of a context: its Features, by their files and their names.
    Features,
}

/// The kinds whose items say their status in the index of their folder.
fn has_status(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::ProductGoal
            | Kind::ProductNonGoal
            | Kind::BusinessRule
            | Kind::ProductRequirement
            | Kind::UCRequirement
            | Kind::AccessRule
            | Kind::Grant
            | Kind::ArchitectureConstraint
            | Kind::UIUXConstraint
            | Kind::Knowledge
            | Kind::UseCase
    )
}

/// The columns of the table of the items of a folder, by its path, as the loader of `check.py` reads the folder: one kind, several kinds,
/// with the status when any item of the folder has one, or Features.
fn columns(model: &Model, folder: &str) -> Columns {
    let parts: Vec<&str> = folder.split('/').collect();
    match parts.as_slice() {
        ["channels", ..] => Columns::Kind(Kind::Channel),
        ["variations", ..] => Columns::Kind(Kind::Variation),
        ["model", ..] | ["contexts", _, "model", ..] => Columns::Kind(Kind::ModelElement),
        ["journeys", ..] | ["contexts", _, "uc", ..] => Columns::Kind(Kind::UseCase),
        ["contexts", _, "verification", ..] => Columns::Features,
        // `components/` and `ic/` with their subfolders, Grouped as the folders of the specification are
        ["design", ..] if parts.contains(&"components") => Columns::Kind(Kind::Component),
        ["design", "channels", _, "ic", ..] => Columns::Kind(Kind::InteractionContext),
        ["design", "channels", _] => Columns::Kind(Kind::Shell),
        _ => {
            let status = model.items.iter().enumerate().any(|(index, item)| item.parent.is_none() && has_status(item.kind) && model.collection_of(index) == folder);
            Columns::Kinds { status }
        }
    }
}

/// A row of the table of the items of a folder: an item, or a Feature.
#[derive(Clone, Copy)]
enum Line {
    Item(usize),
    Feature(usize),
}

/// The table of the items and the Features of a folder or of a group, sorted by their IDs, with the columns that `check.py --fix` writes
/// in the README.md of the folder: in a folder of one kind, those of its kind; in a folder of several kinds, a column Type, and the status
/// where its kinds have one; a Feature by its file and its name.
fn items_table(model: &Model, state: State, folder: &str, items: &[usize], features: &[usize]) -> Element {
    let columns = columns(model, folder);
    let headers: Vec<&str> = match columns {
        Columns::Kind(Kind::ModelElement) => vec!["ID", "Type", "Definition"],
        Columns::Kind(Kind::Variation) => vec!["ID", "Variants", "Groups"],
        Columns::Kind(kind) => {
            let mut headers = vec!["ID", "Name"];
            headers.extend((kind == Kind::UseCase).then_some("Primary actor"));
            headers.extend((kind == Kind::Component).then_some("Tag"));
            headers.extend((has_status(kind) || kind.is_design()).then_some("Status"));
            headers.extend((kind == Kind::InteractionContext).then_some("Anatomy"));
            headers
        }
        Columns::Kinds { status } => [&["ID", "Type", "Name"][..], if status { &["Status"][..] } else { &[] }].concat(),
        Columns::Features => vec!["ID", "Name"],
    };
    let id = |line: &Line| match *line {
        Line::Item(index) => model.items[index].id.clone(),
        Line::Feature(feature) => model.files[model.features[feature].file].rsplit('/').next().unwrap_or_default().to_string(),
    };
    let mut lines: Vec<Line> = items.iter().map(|&index| Line::Item(index)).chain(features.iter().map(|&feature| Line::Feature(feature))).collect();
    lines.sort_by_cached_key(|line| natural(&id(line)));
    rsx! {
        table { class: "sh-links",
            tr {
                for header in headers {
                    th { key: "{header}", "{header}" }
                }
            }
            for line in lines {
                {table_row(model, state, columns, line)}
            }
        }
    }
}

/// A row of the table of the items of a folder, its cells as the columns of the folder have them.
fn table_row(model: &Model, state: State, columns: Columns, line: Line) -> Element {
    let index = match line {
        Line::Item(index) => index,
        Line::Feature(feature) => {
            let name = model.features[feature].name.clone();
            let key = feature_key(model, feature);
            return rsx! {
                tr { key: "{key}",
                    td { {feature_chip(model, state, feature)} }
                    if matches!(columns, Columns::Kinds { .. }) { td { class: "rel", "Feature" } }
                    td { class: "nm", "{name}" }
                    if columns == (Columns::Kinds { status: true }) { td {} }
                }
            };
        }
    };
    let item = &model.items[index];
    let key = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let tone = tone(&status);
    let field = |key: &str| item.field(key).map(|field| field.value.clone()).unwrap_or_default();
    let cells: Vec<(&str, Element)> = match columns {
        Columns::Kind(Kind::ModelElement) => {
            let element_type = item.element_type().unwrap_or_default().to_string();
            vec![("rel", rsx! { "{element_type}" }), ("nm", rich(model, state, &item.description))]
        }
        Columns::Kind(Kind::Variation) => {
            let (variants, groups) = (variants_of(item).join(", "), variation_groups(item).join(", "));
            vec![("nm", rsx! { "{variants}" }), ("nm", rsx! { "{groups}" })]
        }
        Columns::Kind(kind) => {
            let mut cells = vec![("nm", rsx! { "{name}" })];
            if kind == Kind::UseCase {
                cells.push(("nm", rich(model, state, &field("primary_actor"))));
            }
            if kind == Kind::Component {
                cells.push(("", rich(model, state, &field("tag"))));
            }
            if has_status(kind) || kind.is_design() {
                cells.push(("", rsx! { if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } } }));
            }
            if kind == Kind::InteractionContext {
                let anatomy = anatomy_of(model, index, None).map(|page| (model.root.to_string_lossy().into_owned(), page, format!("{} · anatomy", item.qid)));
                cells.push(("", rsx! { if let Some((root, page, title)) = &anatomy { {open_page_button(root, page, title, "Anatomy")} } }));
            }
            cells
        }
        Columns::Kinds { status: with_status } => {
            let words = kind_words(model, index);
            let mut cells = vec![("rel", rsx! { "{words}" }), ("nm", rsx! { "{name}" })];
            if with_status {
                cells.push(("", rsx! { if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } } }));
            }
            cells
        }
        Columns::Features => vec![("nm", rsx! { "{name}" })],
    };
    rsx! {
        tr { key: "{key}",
            td { {chip(model, state, index)} }
            for (at, (class, cell)) in cells.into_iter().enumerate() {
                td { key: "{at}", class: "{class}", {cell} }
            }
        }
    }
}

/// The variants of a Variation, in the order its `variants` names them, with the regions of each, as `check.py --fix` lists them.
fn variants_of(item: &Item) -> Vec<String> {
    fn walk(bullets: &[Bullet], found: &mut Vec<String>) {
        for bullet in bullets {
            let name = bullet.text.split_once(": ").map_or(bullet.text.as_str(), |(name, _)| name);
            if pascal(name) {
                if !found.iter().any(|known| known == name) {
                    found.push(name.to_string());
                }
                walk(&bullet.children, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(item.field("variants").map_or(&[][..], |field| field.children.as_slice()), &mut found);
    found
}

/// The groups of a Variation, as its `groups` names them, `Name: Variant, Variant`, each by its name.
fn variation_groups(item: &Item) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for bullet in item.field("groups").map_or(&[][..], |field| field.children.as_slice()) {
        let Some((name, variants)) = bullet.text.split_once(": ") else { continue };
        if pascal(name) && variants.split(", ").all(pascal) && !found.iter().any(|known| known == name) {
            found.push(name.to_string());
        }
    }
    found
}

/// Whether a word is in Pascal case, as a variant and a group of a Variation are named, e.g. `Portugal`.
fn pascal(word: &str) -> bool {
    word.starts_with(|char: char| char.is_ascii_uppercase()) && word.chars().all(|char| char.is_ascii_alphanumeric())
}

/// A link to the page of a Feature: its tile and the name of its file, its ID in the index of its folder, with its name as a tooltip.
fn feature_chip(model: &Model, state: State, feature: usize) -> Element {
    let key = feature_key(model, feature);
    let file = key.rsplit('/').next().unwrap_or_default().to_string();
    let name = model.features[feature].name.clone();
    let target = collection_page_of(model, &key);
    rsx! {
        a { class: "chip", title: "{name}", onclick: move |event| state.click(&event, target.clone()),
            {feature_tile()}
            span { class: "sh-ref", "{file}" }
        }
    }
}

/// The page of a Feature, a `.feature` file: its name, its context, if any, its file, and its Scenarios, each with its steps.
fn feature_page(model: &Model, state: State, group: &Group, feature: usize) -> Element {
    let held = &model.features[feature];
    let title = group.title.clone();
    let file = model.files[held.file].clone();
    let in_context = file.strip_prefix("contexts/").and_then(|rest| rest.split_once('/')).and_then(|(context, _)| model.by_qid.get(context).copied());
    let count = held.scenarios.len();
    let star = Star::Group(format!("{}:{}", name_of(model), group.key));
    let starred = state.is_starred(&star);
    rsx! {
        article {
            div { class: "sh-head",
                div { class: "kindline",
                    {feature_tile()}
                    span { "Feature" }
                    if let Some(context) = in_context { span { "of" } {chip(model, state, context)} }
                    span { class: "file", "{file}" }
                }
                h1 {
                    span { "{title}" }
                    span { class: "acts", {star_button(state, star, &title, starred)} }
                }
            }
            if count > 0 {
                section { class: "sh-sec",
                    h2 { "Scenarios" span { class: "sh-count", "{count}" } }
                    for &scenario in held.scenarios.iter() {
                        {scenario_view(model, state, scenario)}
                    }
                }
            }
        }
    }
}

/// A Scenario on the page of its Feature: its ID, its name, its status, whether it is of a non-functional requirement, and its steps.
fn scenario_view(model: &Model, state: State, scenario: usize) -> Element {
    let item = &model.items[scenario];
    let key = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let tone = tone(&status);
    rsx! {
        div { key: "{key}", class: "sh-path",
            h3 {
                {chip(model, state, scenario)}
                if !name.is_empty() { span { class: "condition", "{name}" } }
                if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } }
                if item.nfr { span { class: "sh-badge", title: "a Scenario of a non-functional requirement", "nfr" } }
            }
            {gherkin_steps(&item.steps)}
        }
    }
}

/// The steps of a Scenario as its `.feature` file writes them, each keyword, Given, When, Then, And, or But, in bold; and its examples,
/// as written.
fn gherkin_steps(steps: &[String]) -> Element {
    if steps.is_empty() {
        return rsx! {};
    }
    let lines: Vec<(&str, &str)> = steps
        .iter()
        .map(|step| match step.split_once(' ') {
            Some((word, rest)) if ["Given", "When", "Then", "And", "But", "*"].contains(&word) => (word, rest),
            _ => ("", step.as_str()),
        })
        .collect();
    rsx! {
        ol { class: "sh-steps",
            for (at, (word, rest)) in lines.into_iter().enumerate() {
                li { key: "{at}",
                    span {
                        if !word.is_empty() { strong { "{word} " } }
                        "{rest}"
                    }
                }
            }
        }
    }
}

/// The first paragraph of a text, on one line.
fn paragraph(lines: &[String]) -> String {
    lines.iter().map(|line| line.trim()).take_while(|line| !line.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The first sentence of a paragraph.
fn first_sentence(text: &str) -> String {
    match text.find(". ") {
        Some(end) => text[..=end].to_string(),
        None => text.to_string(),
    }
}

/// The text of an index before its first `##`: its paragraphs, and its bullets, with their links clickable.
fn text_view(model: &Model, state: State, lines: &[String]) -> Element {
    // Each block is a paragraph, false, or a list, true, with its lines, each with its indent
    let mut blocks: Vec<(bool, Vec<(usize, String)>)> = Vec::new();
    for line in lines {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            blocks.push((false, Vec::new()));
        } else if let Some(text) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            let indent = line.len() - trimmed.len();
            match blocks.last_mut() {
                Some((true, entries)) => entries.push((indent, text.to_string())),
                _ => blocks.push((true, vec![(indent, text.to_string())])),
            }
        } else {
            match blocks.last_mut() {
                Some((false, entries)) if !entries.is_empty() => {
                    entries[0].1.push(' ');
                    entries[0].1.push_str(trimmed);
                }
                _ => blocks.push((false, vec![(0, trimmed.to_string())])),
            }
        }
    }
    blocks.retain(|(_, entries)| !entries.is_empty());
    rsx! {
        for (position, (list, entries)) in blocks.into_iter().enumerate() {
            {text_block(model, state, position, list, entries)}
        }
    }
}

fn text_block(model: &Model, state: State, position: usize, list: bool, entries: Vec<(usize, String)>) -> Element {
    if !list {
        let text = entries.into_iter().next().map(|(_, text)| text).unwrap_or_default();
        return rsx! { p { key: "{position}", class: "sh-desc", {rich(model, state, &text)} } };
    }
    rsx! {
        ul { key: "{position}", class: "bullets",
            for (line, (indent, text)) in entries.into_iter().enumerate() {
                li { key: "{line}", style: "margin-left: {indent * 8}px", {rich(model, state, &text)} }
            }
        }
    }
}

/// The page of the product: its fields, its items by kind, its problems, and its open questions.
fn home(model: &Model, state: State, gone: Option<&str>) -> Element {
    let title = model.product.as_ref().map_or(String::new(), |product| product.title.clone());
    let description = model.product.as_ref().map_or(String::new(), |product| product.description.clone());
    let fields = model.product.as_ref().map_or(Vec::new(), |product| product.fields.clone());
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for item in &model.items {
        *kinds.entry(spell(item.kind.name())).or_default() += 1;
    }
    let root = model.root.display().to_string();
    let problem_count = model.problems.len();
    let todos: Vec<(usize, String)> = model.items.iter().enumerate().flat_map(|(index, item)| item.todos.iter().map(move |todo| (index, todo.clone()))).collect();
    let todo_count = todos.len();
    // The star of the product, which has no row of its own in the tree
    let star = Star::Group(product_key(&name_of(model)));
    let starred = state.is_starred(&star);
    // The version of the format it is written in, marked when uspecsui reads an older one
    let specshub = model.product.as_ref().and_then(|product| product.specshub.clone());
    let newer = specshub.as_deref().and_then(version_key) > version_key(SPECSHUB);
    rsx! {
        article {
            if let Some(gone) = gone { p { class: "sh-note notice", "{gone} is no longer in the specification." } }
            div { class: "sh-head",
                div { class: "kindline",
                    span { class: "sh-kind product", title: "Product", "PRD" }
                    span { "Product" }
                    if let Some(version) = specshub {
                        span { "·" }
                        if newer {
                            span { class: "version newer", title: "uspecsui reads specshub {SPECSHUB}, and may miss what is new", "specshub {version}" }
                        } else {
                            span { class: "version", title: "The version of the format it is written in", "specshub {version}" }
                        }
                    }
                    span { class: "file", "{root}" }
                }
                h1 {
                    span { "{title}" }
                    span { class: "acts", {star_button(state, star, &title, starred)} }
                }
            }
            if !description.is_empty() { p { class: "sh-desc", {rich(model, state, &description)} } }
            {fields_view(model, state, &fields)}
            section { class: "sh-sec",
                h2 { "Items" }
                table { class: "sh-links counts",
                    for (kind, count) in kinds {
                        tr { key: "{kind}", td { "{kind}" } td { class: "number", "{count}" } }
                    }
                }
            }
            section { class: "sh-sec",
                h2 { "Problems" span { class: "sh-count", "{problem_count}" } }
                if problem_count == 0 { p { class: "status", "None." } }
                ul { class: "plain",
                    for position in 0..problem_count {
                        {problem_line(model, state, position, true)}
                    }
                }
            }
            section { class: "sh-sec",
                h2 { "Open questions" span { class: "sh-count", "{todo_count}" } }
                if todos.is_empty() { p { class: "status", "None." } }
                ul { class: "plain",
                    for (position, (index, todo)) in todos.iter().enumerate() {
                        li { key: "{position}", {chip(model, state, model.top(*index))} span { {rich(model, state, todo)} } }
                    }
                }
            }
        }
    }
}

fn item_page(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let qid = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let file = format!("{}:{}", model.files[item.file], item.line);
    let description = item.description.clone();
    // The identity and the fields of a model element go in its table of fields, not in the list
    let table = item.kind == Kind::ModelElement && item.field("fields").is_some();
    let fields: Vec<_> = item
        .fields
        .iter()
        .filter(|field| field.key != "status" && field.key != "type" && !(table && (field.key == "identity" || field.key == "fields")))
        .cloned()
        .collect();
    let parts: Vec<usize> = model.parts(index).collect();
    let mut own: Vec<usize> = vec![index];
    own.extend(&parts);
    let requirements: Vec<usize> =
        parts.iter().copied().filter(|&part| matches!(model.items[part].kind, Kind::UCRequirement | Kind::BusinessRule | Kind::Grant)).collect();
    let requirements_title = match item.kind {
        Kind::UseCase => "Requirements",
        Kind::AccessRule => "Grants",
        _ => "Rules",
    };
    // The marks of the item and of its parts, the one last clicked in the panel marked
    let focus = state.todo_focus.read().clone();
    let mut todos: Vec<(usize, String, bool)> = Vec::new();
    for &part in &own {
        for (n, todo) in model.items[part].todos.iter().enumerate() {
            let focused = focus.as_ref().is_some_and(|(key, m)| *key == key_of(model, part) && *m == n);
            todos.push((part, todo.clone(), focused));
        }
    }
    let todo_count = todos.len();
    let problems: Vec<usize> = (0..model.problems.len()).filter(|&position| model.problem_items[position].is_some_and(|owner| own.contains(&owner))).collect();
    let problem_count = problems.len();
    // An item of the tree has a star, and a Context the star of its group, one star; a part, such as a step, has none
    let starrable = !item.kind.is_part() && !item.is_element_rule();
    let star = if item.kind == Kind::Context { Star::Group(format!("{}:contexts/{}", name_of(model), item.id)) } else { Star::Item(key_of(model, index)) };
    let starred = state.is_starred(&star);
    let words = kind_words(model, index);
    let tone = tone(&status);
    let product = model.product.as_ref().map(|product| product.title.clone()).unwrap_or_default();
    // The navigation map of the channel of a shell, which opens in a window of its own
    let map = match (&item.kind, &item.container) {
        (Kind::Shell, Container::Design(channel)) => map_of(model, channel),
        _ => None,
    };
    let root = model.root.to_string_lossy().into_owned();
    // A Scenario is of the Feature of its `.feature` file
    let feature = if item.kind == Kind::Scenario { model.feature_of(index) } else { None };
    rsx! {
        article {
            div { class: "sh-head",
                div { class: "kindline",
                    {kind_tile(model, index, false)}
                    span { "{words}" }
                    if let Some(parent) = item.parent { span { "of" } {chip(model, state, parent)} }
                    if let Some(feature) = feature { span { "of" } {feature_chip(model, state, feature)} }
                    if let Some(context) = item.context { span { "·" } {chip(model, state, context)} }
                    if let Container::Design(design) = &item.container { span { "·" } {design_place(model, state, design)} }
                    if !product.is_empty() { span { "·" } span { "{product}" } }
                    span { class: "file", "{file}" }
                }
                h1 {
                    span { class: "id", "{qid}" }
                    if !name.is_empty() { span { "{name}" } }
                    if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } }
                    if item.nfr { span { class: "sh-badge", title: "a Scenario of a non-functional requirement", "nfr" } }
                    if starrable {
                        span { class: "acts",
                            if let Some((page, title)) = &map { {open_page_button(&root, page, title, "Navigation map")} }
                            {star_button(state, star, &qid, starred)}
                        }
                    }
                }
            }
            if !description.is_empty() { p { class: "sh-desc", {rich(model, state, &description)} } }
            {fields_with(model, state, &fields, channel_design(model, state, index))}
            {fields_table(model, state, index)}
            if matches!(item.kind, Kind::InteractionContext | Kind::Component) { {drawing_view(model, index)} }
            if item.kind == Kind::InteractionContext { {parts_view(model, state, index)} }
            {states_view(model, state, index)}
            if item.kind == Kind::UseCase { {paths_view(model, state, index)} }
            if item.kind == Kind::Path { {path_view(model, state, index)} }
            if item.kind == Kind::Scenario && !item.steps.is_empty() {
                section { class: "sh-sec",
                    h2 { "Steps" }
                    {gherkin_steps(&item.steps)}
                }
            }
            if !requirements.is_empty() {
                section { class: "sh-sec",
                    h2 { "{requirements_title}" }
                    for part in requirements { {statement(model, state, part)} }
                }
            }
            {links_view(model, state, &own)}
            {linked_by_view(model, state, index, &own)}
            if todo_count > 0 {
                section { class: "sh-sec",
                    h2 { "Open questions" span { class: "sh-count", "{todo_count}" } }
                    ul { class: "plain",
                        for (position, (part, todo, focused)) in todos.iter().enumerate() {
                            li { key: "{position}", class: if *focused { "focus" } else { "" }, id: if *focused { "todo-focus" } else { "" },
                                if *part != index { {chip(model, state, *part)} }
                                span { {rich(model, state, todo)} }
                            }
                        }
                    }
                }
            }
            if problem_count > 0 {
                section { class: "sh-sec", id: "problems",
                    h2 { "Problems" span { class: "sh-count", "{problem_count}" } }
                    ul { class: "plain",
                        for position in problems {
                            {problem_line(model, state, position, false)}
                        }
                    }
                }
            }
        }
    }
}

/// Where an item of the design is, in the kind line of its page: its channel, or the design system that the channels share.
fn design_place(model: &Model, state: State, design: &str) -> Element {
    if design == "ds" {
        let open = collection_page_of(model, "design/ds");
        return rsx! {
            a { class: "sh-ref", onclick: move |event| state.click(&event, open.clone()), "Design system" }
        };
    }
    match model.resolve(&format!("`{design}`")) {
        Some(channel) => chip(model, state, channel),
        None => rsx! { span { "{design}" } },
    }
}

/// The design of a Channel of kind `ui`, a row of its fields that opens the folder of its design, with its shell and its interaction
/// contexts; none for another item, or a channel with no design.
fn channel_design(model: &Model, state: State, index: usize) -> Option<Element> {
    let id = model.items[index].id.clone();
    let path = format!("design/channels/{id}");
    if model.items[index].kind != Kind::Channel || !model.index_by_path.contains_key(&path) {
        return None;
    }
    let held: Vec<String> = model
        .items
        .iter()
        .filter(|item| matches!(item.kind, Kind::Shell | Kind::InteractionContext) && item.container == Container::Design(id.clone()))
        .map(|item| item.id.clone())
        .collect();
    let open = collection_page_of(model, &path);
    Some(rsx! {
        dt { "Design" }
        dd {
            a { class: "sh-ref", onclick: move |event| state.click(&event, open.clone()), "{path}" }
            if !held.is_empty() { span { class: "nm", " {held.join(\", \")}" } }
        }
    })
}

/// A drawing that the section Drawing shows: its name in its switch, none for the one drawing of an interaction context with no named ones;
/// its html, a drawing of an interaction context, or the element of a component alone, with its tag and the drawing it is placed in, `host`,
/// whose width and ground it takes from where it is there; the channel that draws it, the files of its design systems, and the themes and
/// the layouts of its shell; what it is drawn from; and the anatomy that opens at it, if any.
#[derive(Clone, Debug, Default, PartialEq)]
struct Drawn {
    name: String,
    html: String,
    host: Option<(String, String)>,
    channel: String,
    head: String,
    themes: Vec<String>,
    layouts: Vec<String>,
    from: String,
    anatomy: Option<String>,
    title: String,
}

/// What draws the drawings of a channel: the styles and the scripts of the shared design system, then those of its own, as the anatomy that
/// `check.py --fix` writes loads them, the themes and the layouts that its shell names, and the folders they are from. Its files are read
/// with each drawing, so that it follows them as they change.
#[derive(Clone)]
struct ChannelLook {
    head: String,
    themes: Vec<String>,
    layouts: Vec<String>,
    from: String,
}

fn look_of(model: &Model, channel: &str) -> ChannelLook {
    let design = model.root.join("design");
    let shared = design.join("ds");
    let own = design.join("channels").join(channel).join("ds");
    let read = |folder: &std::path::Path, name: &str| std::fs::read_to_string(folder.join(name)).unwrap_or_default();
    let mut head = String::new();
    for (folder, name) in [(&shared, "tokens.css"), (&shared, "assets.css"), (&shared, "components.css"), (&own, "assets.css"), (&own, "components.css")] {
        let text = read(folder, name);
        if !text.is_empty() {
            head.push_str(&format!("<style>\n{text}\n</style>\n"));
        }
    }
    for folder in [&shared, &own] {
        let text = read(folder, "components.js");
        if !text.is_empty() {
            head.push_str(&format!("<script>\n{text}\n</script>\n"));
        }
    }
    let mut from: Vec<String> = Vec::new();
    if shared.is_dir() {
        from.push("design/ds".to_string());
    }
    if own.is_dir() {
        from.push(format!("design/channels/{channel}/ds"));
    }
    let shell = model.by_qid.get(&format!("{channel}/Shell")).map(|&shell| &model.items[shell]);
    let names = |key: &str| -> Vec<String> {
        shell
            .and_then(|shell| shell.field(key))
            .map(|field| field.value.split(',').map(|name| name.trim().to_string()).filter(|name| !name.is_empty()).collect())
            .unwrap_or_default()
    };
    ChannelLook { head, themes: names("themes"), layouts: names("layouts"), from: from.join(" and ") }
}

/// The anatomy of an interaction context that `check.py --fix` writes beside its file, if it has, at a named drawing. Whether it is up to
/// date is for `check.py` to say, which compares it with what it writes: a time does not, as `--fix` writes a page only when it changes.
fn anatomy_of(model: &Model, index: usize, drawing: Option<&str>) -> Option<String> {
    let page = model.files[model.items[index].file].strip_suffix(".md").map(|stem| format!("{stem}.html")).filter(|page| model.root.join(page).is_file());
    page.map(|page| drawing.map_or_else(|| page.clone(), |name| format!("{page}#{}", fragment(name))))
}

/// The navigation map of a channel that `check.py --fix` writes in the folder of its design, if it has: its page, and the title of its
/// window.
fn map_of(model: &Model, channel: &str) -> Option<(String, String)> {
    let page = format!("design/channels/{channel}/index.html");
    model.root.join(&page).is_file().then(|| (page.clone(), format!("{channel} · navigation map")))
}

/// The section Drawing of an interaction context or of a component: the drawings of an interaction context, and a component alone in each
/// place that a drawing gives it, or inside the components that use it when none does; with the button of the navigation map of its channel
/// on the page of an interaction context. A shell has none: its frame drawn would be every drawing of its channel again.
fn drawing_view(model: &Model, index: usize) -> Element {
    let item = &model.items[index];
    let Container::Design(channel) = &item.container else {
        return rsx! {};
    };
    let (drawings, map) = match item.kind {
        Kind::InteractionContext => {
            let look = look_of(model, channel);
            let drawings: Vec<Drawn> = item
                .drawings
                .iter()
                .map(|drawing| {
                    let anatomy = anatomy_of(model, index, drawing.name.as_deref());
                    Drawn {
                        name: drawing.name.clone().unwrap_or_default(),
                        html: drawing.html.clone(),
                        host: None,
                        channel: channel.clone(),
                        head: look.head.clone(),
                        themes: look.themes.clone(),
                        layouts: look.layouts.clone(),
                        from: format!("Drawn from {}, profile {channel}", look.from),
                        anatomy,
                        title: format!("{} · anatomy", item.qid),
                    }
                })
                .collect();
            (drawings, map_of(model, channel))
        }
        Kind::Component => (component_drawings(model, index), None),
        _ => (Vec::new(), None),
    };
    if drawings.is_empty() {
        return rsx! {};
    }
    rsx! {
        DrawingView { key: "{item.qid}", id: format!("drawing-{}", item.qid.replace('/', "-")), drawings, root: model.root.to_string_lossy().into_owned(), map }
    }
}

/// The places of a component: each element of its tag in the drawings of the interaction contexts of its channel, or of all channels for a
/// shared one, alone, as the drawing writes it, the first in each drawing and the same element once; or, when no drawing places it, the
/// first that the scripts of a drawing draw inside the components that use it, nearest first, once per interaction context.
fn component_drawings(model: &Model, index: usize) -> Vec<Drawn> {
    let tag_of = |at: usize| model.items[at].field("tag").map(|field| field.value.trim().trim_matches('`').to_string());
    let Some(tag) = tag_of(index) else {
        return Vec::new();
    };
    let mut looks: HashMap<String, ChannelLook> = HashMap::new();
    let mut found: Vec<Drawn> = Vec::new();
    for (at, context, channel, drawing) in drawings_of(model, index) {
        let Some(example) = element_of(&drawing.html, &tag) else { continue };
        if found.iter().any(|drawn| drawn.html == example && drawn.channel == *channel) {
            continue;
        }
        let look = looks.entry(channel.clone()).or_insert_with(|| look_of(model, channel)).clone();
        let whole = example.trim() == drawing.html.trim();
        found.push(place(model, at, context, channel, drawing, &look, example.to_string(), (!whole).then(|| (tag.clone(), drawing.html.clone()))));
    }
    // Drawn only inside others: the components that use it, then those that use them
    let mut seen = vec![index];
    let mut users = vec![index];
    while found.is_empty() && !users.is_empty() {
        let used: Vec<String> = users.iter().map(|&user| format!("`{}`", model.items[user].qid)).collect();
        users = (0..model.items.len())
            .filter(|at| !seen.contains(at) && model.items[*at].kind == Kind::Component)
            .filter(|&at| model.items[at].field("uses").is_some_and(|field| used.iter().any(|qid| field.value.contains(qid.as_str()))))
            .collect();
        seen.extend(&users);
        let tags: Vec<String> = users.iter().filter_map(|&user| tag_of(user)).collect();
        for (at, context, channel, drawing) in drawings_of(model, index) {
            if !tags.iter().any(|tag| element_of(&drawing.html, tag).is_some()) || found.iter().any(|drawn| drawn.title.starts_with(&format!("{} ·", context.qid))) {
                continue;
            }
            let look = looks.entry(channel.clone()).or_insert_with(|| look_of(model, channel)).clone();
            let mut drawn = place(model, at, context, channel, drawing, &look, String::new(), Some((tag.clone(), drawing.html.clone())));
            drawn.from = drawn.from.replacen("Drawn as", "Drawn inside a component that uses it, as", 1);
            found.push(drawn);
        }
    }
    found
}

/// The drawings of the interaction contexts where a component may be: those of its channel, or of all channels for a shared one, each with
/// its interaction context and its channel.
fn drawings_of(model: &Model, index: usize) -> Vec<(usize, &Item, &String, &Drawing)> {
    let Container::Design(own) = &model.items[index].container else {
        return Vec::new();
    };
    model
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.kind == Kind::InteractionContext)
        .filter_map(|(at, item)| match &item.container {
            Container::Design(channel) if own == "ds" || own == channel => Some((at, item, channel)),
            _ => None,
        })
        .flat_map(|(at, item, channel)| item.drawings.iter().map(move |drawing| (at, item, channel, drawing)))
        .collect()
}

/// A place of a component, in a drawing of an interaction context: the element alone as the drawing writes it, `html`, or, empty, the
/// first of its tag that the scripts of the drawing draw; with the drawing it is in, `host`.
#[allow(clippy::too_many_arguments)]
fn place(model: &Model, at: usize, context: &Item, channel: &str, drawing: &Drawing, look: &ChannelLook, html: String, host: Option<(String, String)>) -> Drawn {
    let (place, short) = match &drawing.name {
        Some(name) => (format!("{}, {name}", context.qid), format!("{} · {name}", context.id)),
        None => (context.qid.clone(), context.id.clone()),
    };
    let how = format!("as {place} places it");
    Drawn {
        name: short,
        html,
        host,
        channel: channel.to_string(),
        head: look.head.clone(),
        themes: look.themes.clone(),
        layouts: look.layouts.clone(),
        from: format!("Drawn {how}, from {}, profile {channel}", look.from),
        anatomy: anatomy_of(model, at, drawing.name.as_deref()),
        title: format!("{} · anatomy", context.qid),
    }
}

/// The first element of a tag in a drawing, as written: its start tag, what it holds, with the elements of the same tag inside it, and its
/// end tag.
fn element_of<'a>(html: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let opens = |at: usize| html[at..].starts_with(&open) && html[at + open.len()..].starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/');
    let start = html.match_indices(&open).map(|(at, _)| at).find(|&at| opens(at))?;
    let mut depth = 0;
    let mut at = start;
    while at < html.len() {
        if opens(at) {
            depth += 1;
            at += open.len();
        } else if html[at..].starts_with(&close) {
            depth -= 1;
            at += close.len();
            if depth == 0 {
                return Some(&html[start..at]);
            }
        } else {
            at += html[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    None
}

/// The button that opens a page that `check.py --fix` writes in a window of its own.
fn open_page_button(root: &str, page: &str, title: &str, label: &str) -> Element {
    let (root, page, title) = (std::path::PathBuf::from(root), page.to_string(), title.to_string());
    let file = page.split('#').next().unwrap_or(&page);
    let tip = format!("Opens {file}, which check.py --fix writes, in a window of its own");
    rsx! {
        button { class: "sh-btn ghost sm", title: "{tip}", onclick: move |_| crate::anatomy::open(&root, &page, &title),
            {icon("popout")}
            "{label}"
        }
    }
}

/// The page listens once for the heights that the frames of the drawings tell it.
const DRAWING_HEIGHTS: &str = "if (!window.uspecsuiDrawings) { window.uspecsuiDrawings = true; window.addEventListener('message', (event) => { const data = event.data; if (data && data.uspecsuiDrawing) { const frame = document.getElementById(data.uspecsuiDrawing); if (frame) frame.style.height = data.height + 'px'; } }); }";

/// The script of the frame of a drawing, its id and its zoom put in, `'fit'` or a scale: the drawing is laid out at the size its content
/// needs, wider while a part of it scrolls sideways, or than the frame, such as the screen of a tablet, and taller while a part scrolls
/// down, such as a form layer over its frame, so that nothing of it scrolls; then scaled, at Fit down to the width of the frame only; and
/// the frame tells the page the height of what it draws, and the scale. An element drawn alone takes, from where it is in its drawing, drawn
/// hidden beside it, its width, and the face, the colours, and the ground around it, which it would have there.
const DRAWING_SCRIPT: &str = r#"(function () {
  var id = '__ID__';
  var zoom = __ZOOM__;
  var host = document.querySelector('[data-uspecsui-host]');
  // The element where it is in its drawing, once the scripts of the drawing have drawn it
  function placed() {
    return host && host.querySelector(host.getAttribute('data-uspecsui-host'));
  }
  function around(element) {
    var parent = element.parentElement || element;
    var style = getComputedStyle(parent);
    ['fontFamily', 'fontSize', 'fontWeight', 'lineHeight', 'letterSpacing', 'color'].forEach(function (name) {
      document.body.style[name] = style[name];
    });
    var ground = parent;
    while (ground && /^(transparent|rgba\(0, 0, 0, 0\))$/.test(getComputedStyle(ground).backgroundColor)) ground = ground.parentElement;
    document.body.style.backgroundColor = ground ? getComputedStyle(ground).backgroundColor : '';
  }
  function drawings() {
    return Array.prototype.filter.call(document.body.children, function (drawing) {
      return drawing.tagName !== 'SCRIPT' && !drawing.hasAttribute('data-uspecsui-host');
    });
  }
  function scrolls(value) { return value === 'auto' || value === 'scroll'; }
  function unscroll(drawing) {
    for (var round = 0; round < 6; round++) {
      var wide = Math.max(0, drawing.scrollWidth - drawing.offsetWidth), tall = 0;
      drawing.querySelectorAll('*').forEach(function (element) {
        var style = getComputedStyle(element);
        if (scrolls(style.overflowX)) wide = Math.max(wide, element.scrollWidth - element.clientWidth);
        if (scrolls(style.overflowY)) tall = Math.max(tall, element.scrollHeight - element.clientHeight);
      });
      if (wide <= 1 && tall <= 1) return;
      if (wide > 1) drawing.style.width = (drawing.offsetWidth + wide) + 'px';
      if (tall > 1) drawing.style.height = (drawing.offsetHeight + tall) + 'px';
    }
  }
  function fit() {
    document.documentElement.style.overflowX = zoom === 'fit' ? 'hidden' : 'auto';
    var room = document.documentElement.clientWidth - (host ? 32 : 0);
    var width = 0;
    var where = placed();
    // An element that the scripts of the drawing draw inside another, copied as they drew it
    if (where && !drawings().length) document.body.insertBefore(where.cloneNode(true), document.body.querySelector('script'));
    drawings().forEach(function (drawing) { drawing.style.zoom = ''; drawing.style.width = ''; drawing.style.height = ''; });
    if (where) {
      around(where);
      drawings().forEach(function (drawing) { drawing.style.width = (Math.ceil(where.getBoundingClientRect().width) + 1) + 'px'; });
    }
    drawings().forEach(function (drawing) { unscroll(drawing); width = Math.max(width, drawing.offsetWidth); });
    var scale = zoom === 'fit' ? Math.min(1, room / Math.max(width, 1)) : zoom;
    drawings().forEach(function (drawing) { drawing.style.zoom = String(scale); });
    var sideways = document.documentElement.scrollWidth > document.documentElement.clientWidth ? 18 : 0;
    parent.postMessage({ uspecsuiDrawing: id, height: Math.ceil(document.body.getBoundingClientRect().height) + sideways, scale: scale, fit: zoom === 'fit' }, '*');
  }
  window.addEventListener('load', fit);
  window.addEventListener('resize', fit);
  setTimeout(fit, 250);
  setTimeout(fit, 1000);
  fit();
})();"#;

/// The section Drawing: a sandboxed frame of its own, which nothing of uspecsui reaches, with a switch of its drawings when it has several,
/// the named drawings of an interaction context or the places of a component, and of the theme and of the layout when the shell names
/// several, the first on, and its zoom, Fit first, a choice drawing it again, none kept; the button that opens the anatomy of the drawing
/// shown, at its named drawing, where its parts are named under the mouse; and that of the navigation map of its channel, `map`, if any.
#[component]
fn DrawingView(id: String, drawings: Vec<Drawn>, root: String, map: Option<(String, String)>) -> Element {
    let mut drawing = use_signal(|| None::<String>);
    let mut theme = use_signal(|| None::<String>);
    let mut layout = use_signal(|| None::<String>);
    // The zoom, none at Fit, and the scale that Fit comes to, which the frame tells the page as it draws
    let mut zoom = use_signal(|| None::<f64>);
    let mut fitted = use_signal(|| 1.0_f64);
    use_hook(move || {
        let _ = document::eval(DRAWING_HEIGHTS);
        spawn(async move {
            let mut scales = document::eval(
                "window.addEventListener('message', (event) => { const data = event.data; if (data && data.uspecsuiDrawing && data.fit) dioxus.send(data.scale); }); await new Promise(() => {});",
            );
            while let Ok(scale) = scales.recv::<f64>().await {
                fitted.set(scale);
            }
        });
    });
    let scale = zoom().unwrap_or(fitted());
    let percent = (scale * 100.0).round() as i64;
    // The steps of 25%, down and up from the scale, from 25% to 200%
    let smaller = (((scale * 4.0) - 0.001).ceil() - 1.0).max(1.0) / 4.0;
    let larger = (((scale * 4.0) + 0.001).floor() + 1.0).min(8.0) / 4.0;
    let fit = zoom().is_none();
    let chosen = |choice: Option<String>, names: &[String]| choice.filter(|name| names.contains(name)).or_else(|| names.first().cloned());
    let names: Vec<String> = drawings.iter().map(|drawn| drawn.name.clone()).filter(|name| !name.is_empty()).collect();
    let drawing_on = chosen(drawing(), &names);
    let shown = drawings.iter().find(|drawn| Some(&drawn.name) == drawing_on.as_ref()).or(drawings.first()).cloned().unwrap_or_default();
    let Drawn { html, host, channel, head, themes, layouts, from, anatomy, title, .. } = shown;
    let theme_on = chosen(theme(), &themes);
    let layout_on = chosen(layout(), &layouts);
    let mut root_attributes = format!(r#"data-profile="{channel}""#);
    if let Some(theme) = &theme_on {
        root_attributes.push_str(&format!(r#" data-theme="{theme}""#));
    }
    if let Some(layout) = &layout_on {
        root_attributes.push_str(&format!(r#" data-layout="{layout}""#));
    }
    let script = DRAWING_SCRIPT.replace("__ID__", &id).replace("__ZOOM__", &zoom().map_or_else(|| "'fit'".to_string(), |zoom| zoom.to_string()));
    // An element alone, in the flow of the page, beside its drawing, drawn out of sight, which it takes its width and its ground from
    let body = match &host {
        Some((tag, drawing)) => format!(
            "<body class=\"alone\">\n<div data-uspecsui-host=\"{tag}\" aria-hidden=\"true\" style=\"position:fixed;left:0;top:0;width:100%;visibility:hidden;pointer-events:none\">\n{drawing}\n</div>\n{html}"
        ),
        None => format!("<body>\n{html}"),
    };
    let srcdoc = format!(
        "<!doctype html>\n<html lang=\"en\" {root_attributes}>\n<head>\n<meta charset=\"utf-8\">\n{head}<style>body{{margin:0}} body.alone{{padding:16px}} body.alone>:not(script):not([data-uspecsui-host]){{position:static !important}}</style>\n</head>\n{body}\n<script>\n{script}\n</script>\n</body>\n</html>"
    );
    rsx! {
        section { class: "sh-sec",
            h2 {
                "Drawing"
                // The named drawings right after the heading, which their names complete, with no label of their own
                if names.len() > 1 {
                    span { class: "sh-seg", role: "group", "aria-label": "Drawing",
                        for name in names.iter().cloned() {
                            button {
                                key: "{name}",
                                class: if drawing_on.as_ref() == Some(&name) { "on" } else { "" },
                                onclick: { let name = name.clone(); move |_| drawing.set(Some(name.clone())) },
                                "{name}"
                            }
                        }
                    }
                }
                span { class: "switches",
                    if themes.len() > 1 {
                        span { class: "switch",
                            "Theme"
                            span { class: "sh-seg", role: "group", "aria-label": "Theme",
                                for name in themes.iter().cloned() {
                                    button {
                                        key: "{name}",
                                        class: if theme_on.as_ref() == Some(&name) { "on" } else { "" },
                                        onclick: { let name = name.clone(); move |_| theme.set(Some(name.clone())) },
                                        "{name}"
                                    }
                                }
                            }
                        }
                    }
                    if layouts.len() > 1 {
                        span { class: "switch",
                            "Layout"
                            span { class: "sh-seg", role: "group", "aria-label": "Layout",
                                for name in layouts.iter().cloned() {
                                    button {
                                        key: "{name}",
                                        class: if layout_on.as_ref() == Some(&name) { "on" } else { "" },
                                        onclick: { let name = name.clone(); move |_| layout.set(Some(name.clone())) },
                                        "{name}"
                                    }
                                }
                            }
                        }
                    }
                    span { class: "switch",
                        "Zoom"
                        span { class: "sh-seg", role: "group", "aria-label": "Zoom",
                            button { class: if fit { "on" } else { "" }, title: "Scale the drawing to the width of the page", onclick: move |_| zoom.set(None), "Fit" }
                            button { title: "Smaller", disabled: scale <= 0.25, onclick: move |_| zoom.set(Some(smaller)), "−" }
                            button { class: if fit { "" } else { "on" }, title: "Its real size", onclick: move |_| zoom.set(Some(1.0)), "{percent}%" }
                            button { title: "Larger", disabled: scale >= 2.0, onclick: move |_| zoom.set(Some(larger)), "+" }
                        }
                    }
                    if let Some(page) = &anatomy {
                        {open_page_button(&root, page, &title, "Anatomy")}
                    }
                    if let Some((page, title)) = &map {
                        {open_page_button(&root, page, title, "Navigation map")}
                    }
                }
            }
            div { class: "sh-drawing",
                iframe { id: "{id}", title: "The drawing of {channel}", "sandbox": "allow-scripts", srcdoc: "{srcdoc}" }
            }
            if !from.is_empty() { p { class: "sh-drawing-from", "{from}" } }
        }
    }
}

/// A name in the address of a page, after `#`, its characters but letters, digits, and `-._~` escaped, as the page decodes them.
fn fragment(name: &str) -> String {
    name.bytes().map(|byte| if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) { (byte as char).to_string() } else { format!("%{byte:02X}") }).collect()
}

/// The parts of an interaction context: the components that its drawings use, what each does there, the steps it serves, and the fields
/// it shows.
fn parts_view(model: &Model, state: State, index: usize) -> Element {
    let parts = model.items[index].parts.clone();
    if parts.is_empty() {
        return rsx! {};
    }
    let count = parts.len();
    rsx! {
        section { class: "sh-sec",
            h2 {
                "Parts "
                span { class: "sh-count", "{count}" }
            }
            table { class: "sh-links parts",
                tr { th { "Component" } th { "Does" } th { "Steps" } th { "Shows" } }
                for (at, part) in parts.iter().enumerate() {
                    tr { key: "{at}",
                        td {
                            match model.resolve(&format!("`{}`", part.component)) {
                                Some(component) => rsx! { span { class: "cell", {chip(model, state, component)} } },
                                None => rsx! { span { class: "sh-mono", "{part.component}" } },
                            }
                        }
                        td { class: "nm", "{part.does}" }
                        td { class: "steps", {rich(model, state, &part.steps.iter().map(|step| format!("[{step}]")).collect::<Vec<_>>().join(", "))} }
                        td { {rich(model, state, part.shows.as_deref().unwrap_or_default())} }
                    }
                }
            }
        }
    }
}

/// A problem, where it is, the rule it breaks, and its message; on the page of the product, with the item that holds it.
fn problem_line(model: &Model, state: State, position: usize, with_item: bool) -> Element {
    let problem = &model.problems[position];
    let place = format!("{}:{}", problem.file, problem.line);
    let rule = problem.rule.clone();
    let message = problem.message.clone();
    let owner = model.problem_items[position].filter(|_| with_item).map(|owner| model.top(owner));
    rsx! {
        li { key: "{position}", class: "problem",
            span { class: "err", {icon("error")} }
            if let Some(owner) = owner { {chip(model, state, owner)} }
            span { "{message}" }
            span { class: "file", "{place}" }
            span { class: "rule", "{rule}" }
        }
    }
}

fn fields_view(model: &Model, state: State, fields: &[uspecs_model::Field]) -> Element {
    fields_with(model, state, fields, None)
}

/// The fields, and rows of what the page adds to them, such as the design of a channel.
fn fields_with(model: &Model, state: State, fields: &[uspecs_model::Field], more: Option<Element>) -> Element {
    if fields.is_empty() && more.is_none() {
        return rsx! {};
    }
    rsx! {
        dl { class: "sh-fields",
            for field in fields.iter() {
                {field_row(model, state, field)}
            }
            if let Some(more) = more { {more} }
        }
    }
}

fn field_row(model: &Model, state: State, field: &uspecs_model::Field) -> Element {
    let key = field.key.clone();
    let term = spell_key(&key);
    rsx! {
        dt { key: "{key}-term", "{term}" }
        dd {
            span { {rich(model, state, &field.value)} }
            {bullets_view(model, state, &field.children)}
        }
    }
}

/// The key of a field as a label in sentence case: `success_guarantee` as Success guarantee.
fn spell_key(key: &str) -> String {
    let words = key.replace('_', " ");
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn bullets_view(model: &Model, state: State, bullets: &[Bullet]) -> Element {
    if bullets.is_empty() {
        return rsx! {};
    }
    rsx! {
        ul { class: "bullets",
            for bullet in bullets.iter() {
                {bullet_view(model, state, bullet)}
            }
        }
    }
}

fn bullet_view(model: &Model, state: State, bullet: &Bullet) -> Element {
    let line = bullet.line;
    rsx! {
        li { key: "{line}",
            {rich(model, state, &bullet.text)}
            {bullets_view(model, state, &bullet.children)}
        }
    }
}

/// The states of an Entity, each with the use cases whose steps set it, and those whose precondition needs it.
/// The fields of a model element, `- fields:`, as a table of Field, Type, and Note: the identity of an Entity first, after a key, as
/// the key of the table, `a generated ID; none stated` when its file states none; then each field, how many values it holds after its type, and the inner fields of an inline ValueObject under
/// it, indented. Its count is the fields, the identity not among them.
fn fields_table(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let Some(fields) = item.field("fields").filter(|_| item.kind == Kind::ModelElement) else {
        return rsx! {};
    };
    // An Entity has the row of the key, the identity its file states, or what none means in practice
    let identity = item.field("identity").map(|identity| identity.value.clone());
    let unstated = item.is_entity() && identity.is_none();
    let count = fields.children.len();
    let mut rows: Vec<Element> = Vec::new();
    for (at, bullet) in fields.children.iter().enumerate() {
        rows.push(attribute_row(model, state, &bullet.text, false, format!("{at}")));
        for (inner, child) in bullet.children.iter().enumerate() {
            rows.push(attribute_row(model, state, &child.text, true, format!("{at}.{inner}")));
        }
    }
    rsx! {
        section { class: "sh-sec",
            h2 {
                "Fields "
                span { class: "sh-count", "{count}" }
            }
            table { class: "sh-links fields",
                tr { th { "Field" } th { "Type" } th { "Note" } }
                if let Some(identity) = identity {
                    tr { class: "identity",
                        td {
                            span { class: "key", title: "The key of the table", {icon("key")} }
                            "identity"
                        }
                        td { colspan: "2", {rich(model, state, &identity)} }
                    }
                }
                if unstated {
                    tr { class: "identity none",
                        td {
                            span { class: "key", title: "The key of the table", {icon("key")} }
                            "identity"
                        }
                        td { colspan: "2", title: "The file of the Entity says nothing of how people tell one from another", "a generated ID; none stated" }
                    }
                }
                {rows.into_iter()}
            }
        }
    }
}

/// A row of the table of fields: the name, what it holds with how many, and its note; a text that is no attribute shows whole, as its
/// note.
fn attribute_row(model: &Model, state: State, text: &str, inner: bool, key: String) -> Element {
    let (name, holds, mark, note) = match text::attribute(text) {
        Some(found) => {
            let mark = match found.mark {
                Some('?') => "optional",
                Some('+') => "one or more",
                Some('*') => "any number",
                _ => "",
            };
            (found.name, found.holds, mark, found.note)
        }
        None => (String::new(), String::new(), "", text.to_string()),
    };
    rsx! {
        tr { key: "{key}", class: if inner { "inner" } else { "" },
            td { class: "sh-mono", "{name}" }
            td {
                if !holds.is_empty() { {rich(model, state, &holds)} }
                if !mark.is_empty() { " " span { class: "mark", "{mark}" } }
            }
            td { class: "nm", {rich(model, state, &note)} }
        }
    }
}

fn states_view(model: &Model, state: State, index: usize) -> Element {
    let Some(rows) = model.states.get(&index).filter(|rows| !rows.is_empty()) else {
        return rsx! {};
    };
    rsx! {
        section { class: "sh-sec",
            h2 { "States" }
            table { class: "sh-links",
                tr { th { "State" } th { "Set by" } th { "Needed by" } }
                for row in rows.iter() {
                    {state_row(model, state, row)}
                }
            }
        }
    }
}

fn state_row(model: &Model, state: State, row: &uspecs_model::StateRow) -> Element {
    let name = row.state.clone();
    let declared = row.declared;
    rsx! {
        tr { key: "{name}",
            td {
                code { "{name}" }
                if !declared { span { class: "sh-badge danger", title: "a step sets it, and the Entity does not declare it", "undeclared" } }
            }
            td { for &use_case in row.set_by.iter() { {chip(model, state, use_case)} } }
            td { for &use_case in row.needed_by.iter() { {chip(model, state, use_case)} } }
        }
    }
}

fn paths_view(model: &Model, state: State, use_case: usize) -> Element {
    let paths: Vec<usize> = model.parts(use_case).filter(|&part| model.items[part].kind == Kind::Path).collect();
    if paths.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "sh-sec",
            h2 { "Paths" }
            for path in paths {
                {path_view(model, state, path)}
            }
        }
    }
}

fn path_view(model: &Model, state: State, path: usize) -> Element {
    let item = &model.items[path];
    let key = item.qid.clone();
    let open = key_of(model, path);
    let label = item.label.clone();
    let condition = item.name.clone().unwrap_or_default();
    let upstreams = labels_text(&item.upstreams);
    let steps: Vec<usize> = (0..model.items.len()).filter(|&step| model.items[step].path == Some(path)).collect();
    // How the path ends, as a badge, `success`, `fail`, or `back`; then where it goes back to, and where it applies
    let ending = item.field("ending").map(|field| field.value.clone()).unwrap_or_default();
    let ending_tone = tone(&ending);
    let more: Vec<String> = ["back_to", "applies_in"].iter().filter_map(|key| item.field(key).map(|field| format!("{}: {}", spell_key(&field.key), field.value))).collect();
    rsx! {
        div { key: "{key}", class: "sh-path",
            h3 {
                a { class: "label", onclick: move |event| state.click(&event, Page::Item(open.clone())), "{label}" }
                if !condition.is_empty() { span { class: "condition", {rich(model, state, &condition)} } }
                if !upstreams.is_empty() { span { class: "upstreams", "(" {rich(model, state, &upstreams)} ")" } }
            }
            ol { class: "sh-steps",
                for step in steps { {step_view(model, state, step)} }
            }
            if !ending.is_empty() {
                div { class: "sh-ending", span { class: "sh-badge {ending_tone}", "{ending}" } "ending" }
            }
            for (position, line) in more.iter().enumerate() {
                div { key: "{position}", class: "sh-ending", {rich(model, state, line)} }
            }
        }
    }
}

fn step_view(model: &Model, state: State, step: usize) -> Element {
    let item = &model.items[step];
    let label = item.label.clone();
    let text = match (&item.kind, &item.target) {
        (Kind::ReferenceStep, Some(target)) => format!("[{target}] {}", item.name.clone().unwrap_or_default()),
        _ => item.name.clone().unwrap_or_default(),
    };
    let upstreams = labels_text(&item.upstreams);
    // Each outcome as the step writes it: `new` or `deleted`, the Entity, the fields it writes, and its state
    let outcomes: Vec<String> = item
        .outcomes
        .iter()
        .map(|outcome| {
            let change = outcome.change.as_deref().map(|change| format!("{change} ")).unwrap_or_default();
            let fields = match outcome.fields.as_slice() {
                [] => String::new(),
                [field] => format!(".{field}"),
                fields => format!(".({})", fields.join(", ")),
            };
            let state = outcome.state.as_deref().map(|state| format!(" `{state}`")).unwrap_or_default();
            format!("{change}[{}]{fields}{state}", outcome.entity)
        })
        .collect();
    let outcomes = outcomes.join(", ");
    // The interaction contexts of the design in which the step is done, by their `supports` and their parts
    let mut supported: Vec<usize> =
        model.links_in[step].iter().map(|&link| model.links[link].from).filter(|&from| model.items[from].kind == Kind::InteractionContext).collect();
    supported.sort_unstable();
    supported.dedup();
    rsx! {
        li { key: "{label}",
            span { class: "n", "{label}" }
            span {
                {rich(model, state, &text)}
                if !upstreams.is_empty() { span { class: "upstreams", " (" {rich(model, state, &upstreams)} ")" } }
                if !outcomes.is_empty() { span { class: "out", "outcomes: " {rich(model, state, &outcomes)} } }
                if !supported.is_empty() {
                    span { class: "out supported",
                        "supported by: "
                        for context in supported { {chip(model, state, context)} }
                    }
                }
            }
        }
    }
}

/// A UCRequirement or a rule of an element, as a statement with its status.
fn statement(model: &Model, state: State, part: usize) -> Element {
    let item = &model.items[part];
    let key = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let description = item.description.clone();
    let status = item.status().unwrap_or_default().to_string();
    let tone = tone(&status);
    // A grant of an AccessRule says what it allows in its fields: its actors, its entities, what it leaves out of them, and its
    // operations
    let fields: Vec<_> = if item.kind == Kind::Grant { item.fields.iter().filter(|field| field.key != "status").cloned().collect() } else { Vec::new() };
    rsx! {
        div { key: "{key}", class: "statement",
            {chip(model, state, part)}
            if !name.is_empty() { span { class: "title", "{name}" } }
            if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } }
            if !description.is_empty() { p { {rich(model, state, &description)} } }
            if !fields.is_empty() { {fields_view(model, state, &fields)} }
        }
    }
}

/// The context of an item in the tables of links: a Context is its own, and an item of the product has none.
fn context_of(model: &Model, index: usize) -> Option<usize> {
    if model.items[index].kind == Kind::Context { Some(index) } else { model.items[index].context }
}

/// The order of the tables of links: by context, the items of the product first, the Context itself first in its context, then by ID.
fn link_order(model: &Model, index: usize) -> (String, bool, Vec<(i128, String)>) {
    let context = context_of(model, index).map(|context| model.items[context].id.clone()).unwrap_or_default();
    (context, model.items[index].kind != Kind::Context, natural(&model.items[index].qid))
}

/// What the item and its parts link, one item per row, with whether it is an upstream.
fn links_view(model: &Model, state: State, own: &[usize]) -> Element {
    let mut targets: BTreeMap<usize, bool> = BTreeMap::new();
    for &part in own {
        for &link in &model.links_out[part] {
            let link = &model.links[link];
            if !own.contains(&link.to) {
                *targets.entry(link.to).or_default() |= link.upstream;
            }
        }
    }
    if targets.is_empty() {
        return rsx! {};
    }
    let mut rows: Vec<(usize, bool)> = targets.into_iter().collect();
    rows.sort_by_cached_key(|&(target, _)| link_order(model, target));
    let count = rows.len();
    rsx! {
        section { class: "sh-sec",
            h2 { "Links" span { class: "sh-count", "{count}" } }
            table { class: "sh-links",
                tr { th { "Context" } th { "ID" } th { "Name" } th { "Upstream" } }
                for (target, upstream) in rows {
                    {link_row(model, state, target, Some(upstream), &[])}
                }
            }
        }
    }
}

/// What links the item or its parts, one item per row, with the steps of it that do, e.g. those of a use case.
fn linked_by_view(model: &Model, state: State, index: usize, own: &[usize]) -> Element {
    let mut sources: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &part in own {
        for &link in &model.links_in[part] {
            let from = model.links[link].from;
            let top = model.top(from);
            if top == index {
                continue;
            }
            let via = sources.entry(top).or_default();
            if from != top && !via.contains(&from) {
                via.push(from);
            }
        }
    }
    if sources.is_empty() {
        return rsx! {};
    }
    let mut rows: Vec<(usize, Vec<usize>)> = sources.into_iter().collect();
    rows.sort_by_cached_key(|(top, _)| link_order(model, *top));
    for (_, via) in rows.iter_mut() {
        via.sort_unstable();
    }
    let count = rows.len();
    rsx! {
        section { class: "sh-sec",
            h2 { "Linked by" span { class: "sh-count", "{count}" } }
            table { class: "sh-links",
                tr { th { "Context" } th { "ID" } th { "Name" } th { "Steps" } }
                for (top, via) in rows {
                    {link_row(model, state, top, None, &via)}
                }
            }
        }
    }
}

/// A row of a table of links: the context, the ID, the name, then whether it is an upstream, or the steps that link.
fn link_row(model: &Model, state: State, index: usize, upstream: Option<bool>, steps: &[usize]) -> Element {
    let key = model.items[index].qid.clone();
    let name = model.items[index].name.clone().unwrap_or_default();
    let context = context_of(model, index);
    rsx! {
        tr { key: "{key}",
            td { if let Some(context) = context { {chip(model, state, context)} } }
            td { {chip(model, state, index)} }
            td { class: "nm", "{name}" }
            td {
                match upstream {
                    Some(true) => rsx! { span { class: "upstream-mark", "yes" } },
                    Some(false) => rsx! {},
                    None => rsx! {
                        span { class: "via",
                            for &step in steps {
                                {part_chip(model, state, step)}
                            }
                        }
                    },
                }
            }
        }
    }
}

fn labels_text(labels: &[(String, usize)]) -> String {
    labels.iter().map(|(label, _)| format!("[{label}]")).collect::<Vec<_>>().join(", ")
}

/// A link to an item: its kind tile and its qualified ID, and its name as a tooltip.
fn chip(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let qid = item.qid.clone();
    let open = key_of(model, index);
    let name = item.name.clone().unwrap_or_default();
    rsx! {
        a { class: "chip", title: "{name}", onclick: move |event| state.click(&event, Page::Item(open.clone())),
            {kind_tile(model, index, false)}
            span { class: "sh-ref", "{qid}" }
        }
    }
}

/// The kind of an item in words, as the kind line of its page and the column Type of an index have it: the type of a model element, e.g.
/// Entity; the word of `check.py` for a kind of a folder of several kinds, e.g. Rule or System; or the kind spelled out, e.g. Use case.
fn kind_words(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    match (item.kind, item.element_type()) {
        (Kind::ModelElement, Some(element_type)) => element_type.to_string(),
        (kind, _) => type_word(kind).map_or_else(|| spell(kind.name()), str::to_string),
    }
}

/// What the column Type of the index of a folder of several kinds says of a kind, as `check.py --fix` writes it, e.g. Rule for a
/// BusinessRule, or System for an ExternalSystem; none for a kind of a folder of its own.
fn type_word(kind: Kind) -> Option<&'static str> {
    let word = match kind {
        Kind::ProductGoal => "Goal",
        Kind::ProductNonGoal => "Non-goal",
        Kind::Stakeholder => "Stakeholder",
        Kind::ExternalSpec => "Spec",
        Kind::Role => "Role",
        Kind::RoleGroup => "Role group",
        Kind::ExternalSystem => "System",
        Kind::BusinessRule => "Rule",
        Kind::ProductRequirement => "Requirement",
        Kind::AccessRule => "Access rule",
        Kind::Knowledge => "Knowledge",
        Kind::ArchitectureConstraint => "Architecture",
        Kind::UIUXConstraint => "UI and UX",
        Kind::Review => "Review",
        _ => return None,
    };
    Some(word)
}

/// A name in camel case as words, in sentence case, its acronyms kept: `UseCase` as Use case, `UIUXConstraint` as UIUX constraint.
fn spell(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut words: Vec<String> = Vec::new();
    for (at, &char) in chars.iter().enumerate() {
        let after_lower = at > 0 && chars[at - 1].is_lowercase();
        let acronym_ends = at > 0 && chars[at - 1].is_uppercase() && chars.get(at + 1).is_some_and(|next| next.is_lowercase());
        if words.is_empty() || (char.is_uppercase() && (after_lower || acronym_ends)) {
            words.push(String::new());
        }
        words.last_mut().expect("a word was pushed").push(char);
    }
    words
        .into_iter()
        .enumerate()
        .map(|(at, word)| if at > 0 && !word.chars().all(char::is_uppercase) { word.to_lowercase() } else { word })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A link to a part, by its label within the item that holds it, e.g. `3a1` for a step.
fn part_chip(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let open = key_of(model, index);
    let label = if item.label.is_empty() { item.qid.clone() } else { item.label.clone() };
    let name = item.name.clone().unwrap_or_default();
    rsx! {
        a { key: "{open}", class: "part", title: "{name}", onclick: move |event| state.click(&event, Page::Item(open.clone())), "{label}" }
    }
}

/// A text of the specification, with its links to items clickable, its code in code, and its broken links marked.
fn rich(model: &Model, state: State, text: &str) -> Element {
    let parts = segments(model, text);
    rsx! {
        for (position, segment) in parts.into_iter().enumerate() {
            {segment_view(model, state, position, segment)}
        }
    }
}

fn segment_view(model: &Model, state: State, position: usize, segment: Segment) -> Element {
    match segment {
        Segment::Text(text) => rsx! { span { key: "{position}", "{text}" } },
        Segment::Code(code) => rsx! { code { key: "{position}", "{code}" } },
        Segment::Link { text, target: Some(target), .. } => {
            let open = key_of(model, target);
            let title = model.items[target].name.clone().unwrap_or_default();
            // A term of the product's language is underlined with dots; any other item is named by its ID, a link in mono
            let class = if model.items[target].kind.is_language() { "sh-term" } else { "sh-ref" };
            rsx! {
                a { key: "{position}", class: "{class}", title: "{title}", onclick: move |event| state.click(&event, Page::Item(open.clone())), "{text}" }
            }
        }
        Segment::Link { text, target: None, .. } => rsx! { span { key: "{position}", class: "broken", title: "names no item", "{text}" } },
        Segment::External { text, url } => rsx! { span { key: "{position}", class: "external", title: "{url}", "{text}" } },
    }
}

/// A text of the specification as plain text: its links by their labels, its code without its backticks.
fn plain(model: &Model, text: &str) -> String {
    segments(model, text)
        .into_iter()
        .map(|segment| match segment {
            Segment::Text(text) | Segment::Code(text) => text,
            Segment::Link { text, .. } | Segment::External { text, .. } => text,
        })
        .collect()
}

/// Scrolls the page on the right to an element of it, once the page has been drawn.
fn scroll_to(id: &str) {
    let _ = document::eval(&format!("setTimeout(() => document.getElementById('{id}')?.scrollIntoView({{ block: 'center' }}), 200);"));
}

// --- the panel under the page

/// The panel under the page, the tree keeping the whole height, open on its tab: the open questions, or the problems.
#[component]
fn Panel() -> Element {
    let state = use_context::<State>();
    let Some(tab) = *state.panel.read() else {
        return rsx! {};
    };
    // The log needs no specification
    if tab == Tab::Output {
        return rsx! {
            SashHandle { sash: Sash::Panel }
            div { class: "panel", OutputPanel {} }
        };
    }
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! {};
    };
    let page = state.page.read().clone();
    let Some(model) = shown_product(&hub, &page).cloned() else {
        return rsx! {};
    };
    // Those of the product shown, of the items that the tree shows, as its filter leaves it; of every item, when nothing filters it
    let tree = tree_items(&model, &tree_filter(state));
    let content = match tab {
        Tab::Todo => todo_panel(&model, state, tree.as_ref()),
        Tab::Problems => problems_panel(&model, state, tree.as_ref()),
        Tab::Output => rsx! {},
    };
    rsx! {
        SashHandle { sash: Sash::Panel }
        div { class: "panel", {content} }
    }
}

/// The interval of Output: the lines of this run, of the last hour, of today, or of the 7 days that the log keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Interval {
    ThisRun,
    LastHour,
    Today,
    Week,
}

impl Interval {
    const ALL: [(Interval, &'static str); 4] = [(Interval::ThisRun, "This run"), (Interval::LastHour, "Last hour"), (Interval::Today, "Today"), (Interval::Week, "7 days")];
}

/// The levels that Output shows: all, the warnings and the errors, or the errors.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Levels {
    All,
    Warnings,
    Errors,
}

impl Levels {
    const ALL: [(Levels, &'static str); 3] = [(Levels::All, "All"), (Levels::Warnings, "Warnings"), (Levels::Errors, "Errors")];

    fn shows(self, level: &str) -> bool {
        match self {
            Levels::All => true,
            Levels::Warnings => level == "WARN" || level == "ERROR",
            Levels::Errors => level == "ERROR",
        }
    }
}

/// The most lines that Output shows, the newest.
const OUTPUT_LINES: usize = 2000;

/// The lines of the log in an interval, the oldest first; those of this run are those of this process since it started.
fn read_log(interval: Interval) -> Vec<crate::log::Entry> {
    let since = match interval {
        Interval::ThisRun => crate::log::started().to_string(),
        Interval::LastHour => crate::log::ago(3600),
        Interval::Today => format!("{} 00:00:00.000", crate::log::now().get(..10).unwrap_or_default()),
        Interval::Week => String::new(),
    };
    let mut entries = crate::log::entries(&since);
    if interval == Interval::ThisRun {
        let pid = std::process::id();
        entries.retain(|entry| entry.pid == pid);
    }
    entries
}

/// The tab Output: the log of uspecsui, live, read again every second, over an interval, by its levels, the newest at the end; Copy
/// copies the lines shown, the version and the folder first, for a report.
#[component]
fn OutputPanel() -> Element {
    let mut interval = use_signal(|| Interval::ThisRun);
    let mut levels = use_signal(|| Levels::All);
    let mut entries = use_signal(|| read_log(Interval::ThisRun));
    let mut copied = use_signal(|| false);
    use_future(move || async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let read = read_log(*interval.peek());
            if *entries.peek() != read {
                entries.set(read);
            }
        }
    });
    // The end of the log in view, as it grows
    use_effect(move || {
        let _ = entries.read().len();
        let _ = document::eval("setTimeout(() => { const body = document.getElementById('output-body'); if (body) body.scrollTop = body.scrollHeight; }, 30);");
    });
    let this_run = *interval.read() == Interval::ThisRun;
    let shown_levels = *levels.read();
    let all = entries.read().clone();
    let shown: Vec<crate::log::Entry> = all.into_iter().filter(|entry| shown_levels.shows(&entry.level)).collect();
    let shown: Vec<crate::log::Entry> = shown[shown.len().saturating_sub(OUTPUT_LINES)..].to_vec();
    let count = shown.len();
    let text = {
        let root = crate::ROOT.get().map(|root| root.display().to_string()).unwrap_or_default();
        let lines: Vec<String> = shown.iter().map(crate::log::Entry::line).collect();
        format!("uspecsui {}, {root}\n{}", env!("CARGO_PKG_VERSION"), lines.join("\n"))
    };
    let current = *interval.read();
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Output" }
            span { class: "sh-count", title: "the lines shown", "{count}" }
            for (value, label) in Interval::ALL {
                button {
                    key: "{label}",
                    class: if current == value { "toggle on" } else { "toggle" },
                    onclick: move |_| {
                        interval.set(value);
                        entries.set(read_log(value));
                    },
                    "{label}"
                }
            }
            span { class: "panel-label", "Levels" }
            for (value, label) in Levels::ALL {
                button {
                    key: "{label}",
                    class: if shown_levels == value { "toggle on" } else { "toggle" },
                    onclick: move |_| levels.set(value),
                    "{label}"
                }
            }
            button {
                class: "sh-btn sm",
                title: "Copies the lines shown, the version and the folder first",
                onclick: move |_| {
                    copy_text(&text);
                    copied.set(true);
                },
                if *copied.read() { "Copied" } else { "Copy" }
            }
        }
        div { class: "panel-body output", id: "output-body",
            if shown.is_empty() { p { class: "status", "No line in this interval." } }
            for (at, entry) in shown.into_iter().enumerate() {
                div { key: "{at}", class: "line {entry.level.to_lowercase()}",
                    span { class: "time", "{entry.time}" }
                    if !this_run { span { class: "pid", "pid {entry.pid}" } }
                    span { class: "level", "{entry.level}" }
                    span { class: "msg", "{entry.message}" }
                }
            }
        }
    }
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

/// The filter of the tree, as its search, Starred only, and the workset shown set it; the panel lists what it leaves too.
fn tree_filter(state: State) -> Filter {
    let by = *state.search_by.read();
    let typed = if by == SearchBy::Names { state.filter.read().clone() } else { state.contents.read().clone() };
    let starred = (*state.starred_only.read()).then(|| (state.stars.read().clone(), state.star_groups.read().clone()));
    let workset = state.worksets.read().shown().map(|set| (set.items.iter().cloned().collect(), set.groups.iter().cloned().collect()));
    Filter { text: typed.to_lowercase(), by, found: state.found.read().clone(), starred, workset }
}

/// The items of a product that the tree shows, Contexts too, as its filter leaves it; none when nothing filters it, and it shows all.
fn tree_items(model: &Model, filter: &Filter) -> Option<HashSet<usize>> {
    fn walk(model: &Model, product: &str, filter: &Filter, group: &Group, within: Within, items: &mut HashSet<usize>) {
        let within = filter.inner(group, within);
        for index in group.rows.iter().copied().chain(group.head) {
            if filter.matches(model, product, index, within) {
                items.insert(index);
            }
        }
        for child in &group.children {
            walk(model, product, filter, child, within, items);
        }
    }
    if !filter.active() {
        return None;
    }
    let mut items = HashSet::new();
    walk(model, &name_of(model), filter, &product_group(model), Within::default(), &mut items);
    Some(items)
}

/// An open question: the item that holds its mark, its place among the marks of that item, the item whose page shows it, where that
/// item lives, and the parts of the mark.
struct TodoRow {
    item: usize,
    n: usize,
    top: usize,
    place: (u8, String),
    todo: Todo,
}

/// Where an item lives, in the order in which the overview lists the open questions: the Product, the model of the product, the
/// Journeys, then each context.
fn place_of(model: &Model, top: usize) -> (u8, String) {
    let item = &model.items[top];
    if let Some(context) = context_of(model, top) {
        (3, model.items[context].id.clone())
    } else if item.kind == Kind::UseCase && item.journey {
        (2, "Journeys".to_string())
    } else if item.container == Container::ProductModel {
        (1, "Model".to_string())
    } else {
        (0, "Product".to_string())
    }
}

/// Every `// TODO` mark of a product, sorted as the overview sorts them: by where its item lives, then in the order of the items.
fn todo_rows(model: &Model) -> Vec<TodoRow> {
    let mut rows = Vec::new();
    for (item, held) in model.items.iter().enumerate() {
        for (n, text) in held.todos.iter().enumerate() {
            let top = model.top(item);
            rows.push(TodoRow { item, n, top, place: place_of(model, top), todo: parse_todo(text) });
        }
    }
    rows.sort_by(|a, b| (a.place.0, &a.place.1, a.top, a.item, a.n).cmp(&(b.place.0, &b.place.1, b.top, b.item, b.n)));
    rows
}

/// What the text filter of the open questions looks in: the question, the proposed answer, and the IDs and names of the items.
fn todo_haystack(model: &Model, row: &TodoRow) -> String {
    let mut text = format!("{} {}", row.todo.question, row.todo.proposed.as_deref().unwrap_or_default());
    for index in [row.item, row.top] {
        text.push(' ');
        text.push_str(&model.items[index].qid);
        text.push(' ');
        text.push_str(model.items[index].name.as_deref().unwrap_or_default());
    }
    text.to_lowercase()
}

/// The open questions of the product shown, of the items that the tree shows, filtered by who answers them and by a text; its count
/// says how many of all it shows.
fn todo_panel(model: &Model, state: State, tree: Option<&HashSet<usize>>) -> Element {
    let all = todo_rows(model);
    let total = all.len();
    let rows: Vec<TodoRow> = all.into_iter().filter(|row| tree.is_none_or(|items| items.contains(&row.top))).collect();
    let mut whos: BTreeMap<String, usize> = BTreeMap::new();
    for row in &rows {
        *whos.entry(row.todo.who.clone().unwrap_or_default()).or_default() += 1;
    }
    let whos: Vec<(String, usize)> = whos.into_iter().collect();
    let who = state.todo_who.read().clone();
    let text = state.todo_text.read().clone();
    let needle = text.to_lowercase();
    let shown: Vec<&TodoRow> = rows
        .iter()
        .filter(|row| who.as_deref().is_none_or(|who| row.todo.who.as_deref().unwrap_or_default() == who))
        .filter(|row| needle.is_empty() || todo_haystack(model, row).contains(&needle))
        .collect();
    let shown_count = shown.len();
    let all_class = if who.is_none() { "toggle on" } else { "toggle" };
    let mut who_signal = state.todo_who;
    let mut text_signal = state.todo_text;
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Open questions" }
            span { class: "sh-count", title: "of all, in the items that the tree shows", "{shown_count} of {total}" }
            span { class: "panel-label", "Who" }
            button { class: "{all_class}", onclick: move |_| who_signal.set(None), "All" }
            for (name, count) in whos {
                {who_button(state, name, count, who.as_deref())}
            }
            input {
                class: "filter",
                r#type: "search",
                placeholder: "Filter the questions, the answers, the items",
                value: "{text}",
                oninput: move |event| text_signal.set(event.value()),
            }
        }
        div { class: "panel-body",
            table { class: "links panel-table",
                tr {
                    th { "Where" }
                    th { "Item" }
                    th { "Who" }
                    th { "Question" }
                    th { "Proposed" }
                }
                for row in shown {
                    {todo_row(model, state, row)}
                }
            }
        }
    }
}

/// A button of the filter Who: a Stakeholder, or nobody for the marks that name none, with the number of questions.
fn who_button(state: State, name: String, count: usize, selected: Option<&str>) -> Element {
    let class = if selected == Some(name.as_str()) { "toggle on" } else { "toggle" };
    let label = if name.is_empty() { "nobody".to_string() } else { name.clone() };
    let mut who = state.todo_who;
    rsx! {
        button { key: "{label}", class: "{class}", onclick: move |_| who.set(Some(name.clone())),
            "{label} "
            span { class: "sh-count", "{count}" }
        }
    }
}

/// A row of the open questions; a click opens the page of its item, the tree down to it, and the page at its mark.
fn todo_row(model: &Model, state: State, row: &TodoRow) -> Element {
    let holder = key_of(model, row.item);
    let n = row.n;
    let key = format!("{holder}#{n}");
    let place = row.place.1.clone();
    let top_key = key_of(model, row.top);
    let top = model.items[row.top].qid.clone();
    let part = &model.items[row.item];
    let item = if row.item == row.top {
        top.clone()
    } else if part.label.is_empty() {
        part.qid.clone()
    } else {
        format!("{top} {}", part.label)
    };
    let who = row.todo.who.clone().unwrap_or_default();
    let question = plain(model, &row.todo.question);
    let proposed = row.todo.proposed.as_deref().map(|text| plain(model, text)).unwrap_or_default();
    let focused = state.todo_focus.read().as_ref().is_some_and(|(focus, m)| *focus == holder && *m == n);
    let class = if focused { "selected" } else { "" };
    let mut focus = state.todo_focus;
    rsx! {
        tr {
            key: "{key}",
            class: "{class}",
            onclick: move |_| {
                focus.set(Some((holder.clone(), n)));
                state.open(Page::Item(top_key.clone()));
                scroll_to("todo-focus");
            },
            td { "{place}" }
            td { class: "mono", "{item}" }
            td { "{who}" }
            td { "{question}" }
            td { "{proposed}" }
        }
    }
}

/// The problems of the product shown: of the items that the tree shows, and, when nothing filters the tree, those of no item too;
/// filtered by a text; its count says how many of all it shows.
fn problems_panel(model: &Model, state: State, tree: Option<&HashSet<usize>>) -> Element {
    let text = state.problem_text.read().clone();
    let needle = text.to_lowercase();
    let total = model.problems.len();
    let shown: Vec<usize> = (0..total)
        .filter(|&position| {
            let problem = &model.problems[position];
            let owner = model.problem_items[position].map(|owner| model.top(owner));
            let in_tree = tree.is_none_or(|items| owner.is_some_and(|owner| items.contains(&owner)));
            let qid = owner.map(|owner| model.items[owner].qid.as_str()).unwrap_or_default();
            in_tree && (needle.is_empty() || format!("{}:{} {} {} {qid}", problem.file, problem.line, problem.rule, problem.message).to_lowercase().contains(&needle))
        })
        .collect();
    let shown_count = shown.len();
    let mut text_signal = state.problem_text;
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Problems" }
            span { class: "sh-count", title: "of all, in the items that the tree shows", "{shown_count} of {total}" }
            span { class: "panel-label", "what the parser finds wrong in the files: links, the places of the format, unique IDs" }
            input {
                class: "filter",
                r#type: "search",
                placeholder: "Filter the files, the rules, the messages",
                value: "{text}",
                oninput: move |event| text_signal.set(event.value()),
            }
        }
        div { class: "panel-body",
            if total == 0 { p { class: "status", "None." } }
            table { class: "links panel-table",
                tr {
                    th { "File" }
                    th { "Rule" }
                    th { "Message" }
                    th { "Item" }
                }
                for position in shown {
                    {problem_row(model, state, position)}
                }
            }
        }
    }
}

/// A row of the problems; a click opens the page of the item that holds it, at its problems.
fn problem_row(model: &Model, state: State, position: usize) -> Element {
    let problem = &model.problems[position];
    let place = format!("{}:{}", problem.file, problem.line);
    let rule = problem.rule.clone();
    let message = problem.message.clone();
    let owner = model.problem_items[position].map(|owner| model.top(owner));
    let item = owner.map(|owner| model.items[owner].qid.clone()).unwrap_or_default();
    let open = owner.map(|owner| key_of(model, owner));
    rsx! {
        tr {
            key: "{position}",
            onclick: move |_| {
                if let Some(open) = &open {
                    state.open(Page::Item(open.clone()));
                    scroll_to("problems");
                }
            },
            td { class: "mono", "{place}" }
            td { "{rule}" }
            td { "{message}" }
            td { class: "mono", "{item}" }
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

    #[test]
    fn closed_around() {
        let none = [false; 5];
        // Five tabs, the third active: Close Others from the fifth closes the active one too, and the fifth shows
        assert_eq!(closing(&none, 2, 4, Around::Others), Some((vec![4], None)));
        // From the third itself, it stays active, alone
        assert_eq!(closing(&none, 2, 2, Around::Others), Some((vec![2], Some(0))));
        // Close to the Right from the second: the third, the active one, goes, and the second shows
        assert_eq!(closing(&none, 2, 1, Around::Right), Some((vec![0, 1], None)));
        // From the fourth: the fifth goes, and the third stays active where it was
        assert_eq!(closing(&none, 2, 3, Around::Right), Some((vec![0, 1, 2, 3], Some(2))));
        // Close Others from the first, the fourth active: it moves to the front
        assert_eq!(closing(&none, 3, 0, Around::Others), Some((vec![0], None)));
        // Nothing to close: from the last tab to its right, a tab alone, or no such tab
        assert_eq!(closing(&none, 2, 4, Around::Right), None);
        assert_eq!(closing(&[false], 0, 0, Around::Others), None);
        assert_eq!(closing(&none[..3], 0, 3, Around::Others), None);
        // The tabs pinned stay: Close Others from the fourth keeps the first two, pinned, and the active second with them
        let two = [true, true, false, false, false];
        assert_eq!(closing(&two, 1, 3, Around::Others), Some((vec![0, 1, 3], Some(1))));
        // Nothing but pinned tabs besides it: nothing to close
        assert_eq!(closing(&[true, true, false], 2, 2, Around::Others), None);
    }

    #[test]
    fn pinned_and_moved() {
        let tab = |name: &str| state::EditorTab { page: Page::Item(format!("shop:{name}")), ..Default::default() };
        let order = |tabs: &[state::EditorTab]| tabs.iter().map(|tab| format!("{}{}", hub::split(match &tab.page {
            Page::Item(key) => key,
            _ => "",
        }).1, if tab.pinned { "*" } else { "" })).collect::<Vec<_>>().join(" ");
        let mut tabs: Vec<state::EditorTab> = ["A", "B", "C", "D"].iter().map(|name| tab(name)).collect();
        tabs[2].preview = true;
        // C pinned goes first, and is no preview; then A, after it
        pin_tab(&mut tabs, 2, true);
        assert_eq!(order(&tabs), "C* A B D");
        assert!(!tabs[0].preview);
        pin_tab(&mut tabs, 1, true);
        assert_eq!(order(&tabs), "C* A* B D");
        // C unpinned goes first after the tabs pinned
        pin_tab(&mut tabs, 0, false);
        assert_eq!(order(&tabs), "A* C B D");
        // D dropped on A is pinned, before it; A dropped on B is unpinned, after it
        move_tab(&mut tabs, 3, 0);
        assert_eq!(order(&tabs), "D* A* C B");
        move_tab(&mut tabs, 1, 3);
        assert_eq!(order(&tabs), "D* C B A");
        // Among the others, moved left before the tab dropped on, and right after it
        move_tab(&mut tabs, 3, 1);
        assert_eq!(order(&tabs), "D* A C B");
        move_tab(&mut tabs, 1, 2);
        assert_eq!(order(&tabs), "D* C A B");
    }

    #[test]
    fn spelled() {
        assert_eq!(spell("UseCase"), "Use case");
        assert_eq!(spell("UIUXConstraint"), "UIUX constraint");
        assert_eq!(spell("ProductNonGoal"), "Product non goal");
        assert_eq!(spell_key("success_guarantee"), "Success guarantee");
    }

    #[test]
    fn element_codes() {
        assert_eq!(element_code(Some("Entity")), "E");
        assert_eq!(element_code(Some("ValueObject")), "VO");
        assert_eq!(element_code(Some("DomainEvent")), "DE");
        assert_eq!(element_code(Some("Enum")), "EN");
        assert_eq!(element_code(Some("Lookup")), "LK");
        assert_eq!(element_code(Some("EntityGroup")), "EG");
        assert_eq!(element_code(None), "ME");
    }

    #[test]
    fn elements() {
        let html = "<pos-frame user=\"AN\" active=\"Sales > all\">\n  <pos-lines total=\"€3\"><pos-lines nested></pos-lines></pos-lines>\n  <pos-lines-x></pos-lines-x>\n</pos-frame>";
        assert_eq!(element_of(html, "pos-lines"), Some("<pos-lines total=\"€3\"><pos-lines nested></pos-lines></pos-lines>"));
        assert_eq!(element_of(html, "pos-lines-x"), Some("<pos-lines-x></pos-lines-x>"));
        assert_eq!(element_of(html, "pos-frame"), Some(html));
        assert_eq!(element_of(html, "pos-tip"), None);
    }

    #[test]
    fn fragments() {
        assert_eq!(fragment("At a table"), "At%20a%20table");
        assert_eq!(fragment("Partly paid by another guest"), "Partly%20paid%20by%20another%20guest");
        assert_eq!(fragment("Café, 2"), "Caf%C3%A9%2C%202");
    }

    #[test]
    fn versions() {
        assert!(newer("0.4.0", "0.3.0"));
        assert!(newer("0.10.0", "0.9.3"));
        assert!(newer("1.0.0", "0.99.0"));
        assert!(!newer("0.3.0", "0.3.0"));
        assert!(!newer("0.2.9", "0.3.0"));
        assert!(!newer("0.3.0-beta.1", "0.3.0"));
    }
}
