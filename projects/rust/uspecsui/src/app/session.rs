//! The state of the window: the history of its pages, its signals and its controls, its sashes, and how a page opens in its tabs.

use super::*;

/// A page of the history, with the scroll position it was left at.
#[derive(Clone, Debug)]
pub(super) struct Entry {
    pub(super) page: Page,
    pub(super) scroll: f64,
}

/// Which way through the history: to the pages before, or to those after.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Direction {
    Back,
    Forward,
}

/// A move of `steps` through the history, from the stack `from` to `to`: the page shown goes on `to`, then each page passed over, so
/// that a step the other way returns through them in order; the page returned to comes back. None, and nothing moved, when `from` holds
/// fewer pages than the steps, or the steps are none.
pub(super) fn travel(from: &mut Vec<Entry>, to: &mut Vec<Entry>, current: Entry, steps: usize) -> Option<Entry> {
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
pub(super) enum Opening {
    Preview,
    Regular,
    Show,
}

/// The tabs as they are made active, in order: the tab used last has the highest.
pub(super) static USES: AtomicU64 = AtomicU64::new(1);

pub(super) fn next_use() -> u64 {
    USES.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy)]
pub(super) struct State {
    /// The products of the hub, as `watch` read them last.
    pub(super) hub: Signal<Option<Arc<Hub>>>,
    /// The page of the active tab, which the tree, the header, and the panel follow.
    pub(super) page: Signal<Page>,
    /// The tabs of the editor, never none, and the active one.
    pub(super) tabs: Signal<Vec<state::EditorTab>>,
    pub(super) active: Signal<usize>,
    pub(super) back: Signal<Vec<Entry>>,
    pub(super) forward: Signal<Vec<Entry>>,
    /// The page last left in each product, by its name, at its scroll position, which a switch to the product opens.
    pub(super) left: Signal<BTreeMap<String, state::Left>>,
    /// The search of the tree: the text of Names, the filter; what it searches; and the text of Contents; no workset keeps them.
    pub(super) filter: Signal<String>,
    pub(super) search_by: Signal<SearchBy>,
    pub(super) contents: Signal<String>,
    /// What matches the search by contents, by product, then by the item whose page shows it, found off the UI thread after a pause in
    /// the typing; and the text, in lower case, it was found for, which differs from the text typed while a search runs.
    pub(super) found: Signal<Arc<HashMap<String, HashMap<usize, Found>>>>,
    pub(super) found_for: Signal<String>,
    /// The items whose lines that match in Contents are folded, by their qualified IDs.
    pub(super) folded: Signal<HashSet<String>>,
    /// The groups of the browser that are open, by their paths; every group starts closed.
    pub(super) expanded: Signal<HashSet<String>>,
    /// The panel at the bottom, open on a tab, or closed.
    pub(super) panel: Signal<Option<Tab>>,
    /// The filters of the panel: who answers the open questions, an empty name for none, and the texts of its two tabs.
    pub(super) todo_who: Signal<Option<String>>,
    pub(super) todo_text: Signal<String>,
    pub(super) problem_text: Signal<String>,
    /// The `// TODO` mark last clicked in the panel: the qualified ID of the item that holds it, and its place among its marks.
    pub(super) todo_focus: Signal<Option<(String, usize)>>,
    /// The place of the glossary that an inline link opened last: the glossary of its product, then the anchor of a term or of a section,
    /// e.g. `shop:glossary#course`.
    pub(super) glossary_at: Signal<Option<String>>,
    /// The sections folded on the pages of items, and the paths on the pages of use cases, each by the key of its page and its id on the
    /// page, e.g. `shop:Order#sec-fields` or `shop:UC-3#path-2a`, kept while the window is open, so that a page shows again as it was left.
    pub(super) sections: Signal<BTreeSet<String>>,
    /// The text of the filter of the ER diagram on the page of each model, by the key of the page, kept while the window is open.
    pub(super) er_filters: Signal<HashMap<String, String>>,
    /// The worksets, on the bar of the tree and in its menu, with the one shown, whose items and groups the tree shows.
    pub(super) worksets: Signal<state::Worksets>,
    /// Starred, the one set of stars: the items, by their qualified IDs, and the groups, by their paths, which show whole; and
    /// whether the tree shows only what is starred.
    pub(super) stars: Signal<BTreeSet<String>>,
    pub(super) star_groups: Signal<BTreeSet<String>>,
    pub(super) starred_only: Signal<bool>,
    /// The look, the appearance, and the colours of the folder icons.
    pub(super) settings: Signal<Settings>,
    /// The sizes that the sashes set, and the sash being dragged, if any.
    pub(super) layout: Signal<state::Layout>,
    pub(super) sash: Signal<Option<SashDrag>>,
    /// The notification at the bottom right, if any.
    pub(super) notice: Signal<Option<Notice>>,
    /// The folders and the files of projects read so far, by their paths, each read when first shown, off the UI thread, and dropped
    /// when it changes, so that it is read again; and those being read.
    pub(super) files: Signal<HashMap<PathBuf, Loaded>>,
    pub(super) loading: Signal<HashSet<PathBuf>>,
    /// The folders and the files that match the search by names, and the files whose text matches the search by contents, found so far.
    pub(super) by_name: Memo<Arc<search::FileFound>>,
    pub(super) by_text: Signal<Arc<search::FileFound>>,
    /// Whether the files of the projects of a specifications hub are being listed, as after opening, which the search of files waits for.
    pub(super) listing: Memo<bool>,
    /// The line of a file that a line found opens at: the key of the page of the file, the number of the line, and the text searched.
    pub(super) file_line: Signal<Option<(String, usize, String)>>,
}

/// A folder or a file of a project, as it was read: its entries, its text, or why it was not read.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Loaded {
    Dir(Arc<Vec<ws::Entry>>),
    /// Its text, and the lines of it colored by its language, as HTML, when its language is known
    File(Arc<ws::FileText>, Option<Arc<str>>),
    Failed(String),
}

/// What the window has open, beside its State: its menus, the dialog of a workset, the palette of Open on Remote From…, and what a drag
/// moves, a workset or a tab, with where it would go.
#[derive(Clone, Copy)]
pub(super) struct Controls {
    /// The menu Worksets, open at a point of the window.
    pub(super) menu: Signal<Option<(f64, f64)>>,
    /// The menu of a right click: the workset, and the point of the window clicked.
    pub(super) actions: Signal<Option<(At, f64, f64)>>,
    pub(super) dialog: Signal<Option<Dialog>>,
    /// The workset pressed, which a drag moves; it shows as dragged only once over another place.
    pub(super) dragged: Signal<Option<(Place, usize)>>,
    /// Where the workset dragged would go: before a workset, or at the end of a place.
    pub(super) over: Signal<Option<(Place, Option<usize>)>>,
    /// The Manage menu of the gear, open, and its submenu Themes, open.
    pub(super) manage: Signal<bool>,
    pub(super) themes: Signal<bool>,
    /// The menu of the switch of the product shown, open at a point of the window.
    pub(super) products: Signal<Option<(f64, f64)>>,
    /// The list of the history, Back or Forward, open under its button, at the left of the button.
    pub(super) history: Signal<Option<(Direction, f64)>>,
    /// The menu of a right click, on the page or on a row of the tree, and its submenu Open on Remote (Web), open.
    pub(super) context: Signal<Option<ContextMenu>>,
    pub(super) remote: Signal<bool>,
    /// The palette of Open on Remote From…, open.
    pub(super) picker: Signal<Option<Picker>>,
    /// The tab pressed, which a drag moves, and the tab it is over, by their positions.
    pub(super) tab_drag: Signal<Option<(usize, Option<usize>)>>,
}

impl Controls {
    pub(super) fn close_menus(mut self) {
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

    pub(super) fn end_drag(mut self) {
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
pub(super) enum Sash {
    Side,
    Panel,
}

/// A sash being dragged: where the pointer started, on the axis of the sash, and, once measured on the page, the size its part started
/// from and the largest it may take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SashDrag {
    pub(super) sash: Sash,
    pub(super) from: f64,
    pub(super) size: Option<(f64, f64)>,
}

/// The least a side bar, a panel, and the editor above a panel may take, and the width of a sash, in pixels of the page.
pub(super) const SIDEBAR_MIN: f64 = 170.0;
pub(super) const PANEL_MIN: f64 = 100.0;
pub(super) const EDITOR_MIN: f64 = 160.0;
pub(super) const SASH: f64 = 6.0;

/// The longest between the two presses of a double click, as Windows has it by default.
pub(super) const DOUBLE_CLICK: Duration = Duration::from_millis(500);

/// The pause in the typing after which a search by contents begins, so that it begins when one stops, not between two keys.
pub(super) const SEARCH_PAUSE: Duration = Duration::from_millis(300);

/// What a star stars: an item, by its qualified ID, or a group of the tree, by its path.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Star {
    Item(String),
    Group(String),
    /// A page of the specifications hub, by its key: the Library, a rule set, a rule, a deliverable, or a project, kept among the items of
    /// Starred, `@hub:` before its key.
    Hub(String),
}

/// Whether a click asks for a regular tab: with Ctrl, or Cmd on macOS, where Ctrl makes it a right click.
pub(super) fn with_ctrl(event: &MouseEvent) -> bool {
    event.modifiers().ctrl() || event.modifiers().meta()
}

impl State {
    /// Opens a page as a click on a row or a link does: in the preview tab, or in the tab that has it.
    pub(super) fn open(self, page: Page) {
        self.open_as(page, 0.0, Opening::Preview);
    }

    /// Opens a page as a click asks: Ctrl+click in a new regular tab, a click in the preview tab; either goes to the tab that has it.
    pub(super) fn click(self, event: &MouseEvent, page: Page) {
        let opening = if with_ctrl(event) { Opening::Regular } else { Opening::Preview };
        self.open_as(page, 0.0, opening);
    }

    /// Opens a page: the page left goes on Back at its scroll position, Forward empties, and the page opened shows in its tab, or in
    /// the tab that `opening` asks for, at `top`; the page open again, by a second click or a double click, makes its preview tab a
    /// regular tab.
    pub(super) fn open_as(self, page: Page, top: f64, opening: Opening) {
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
    pub(super) fn place(mut self, page: Page, top: f64, opening: Opening) {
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
    pub(super) fn leave(mut self, page: &Page, scroll: f64) {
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
    pub(super) fn keep(mut self, at: usize) {
        if let Some(tab) = self.tabs.write().get_mut(at).filter(|tab| tab.preview) {
            tab.preview = false;
        }
    }

    /// Closes a tab, but the last one; closing the active tab is a step of the history, to the tab used before it.
    pub(super) fn close_tab(self, at: usize) {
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
    pub(super) fn set_pinned(self, at: usize, pinned: bool) {
        self.rearrange(|tabs| pin_tab(tabs, at, pinned));
    }

    /// Moves a tab dragged onto another, the active tab staying the one it was.
    pub(super) fn move_tab(self, from: usize, to: usize) {
        self.rearrange(|tabs| move_tab(tabs, from, to));
    }

    /// Changes the order of the tabs, and keeps the active one active, wherever it went: a tab is known by its page (Tab-BR-1).
    pub(super) fn rearrange(mut self, change: impl FnOnce(&mut Vec<state::EditorTab>)) {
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
    pub(super) fn close_around(self, at: usize, around: Around) {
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
    pub(super) fn replace_active(mut self, page: Page) {
        let active = *self.active.peek();
        if let Some(tab) = self.tabs.write().get_mut(active) {
            tab.page = page.clone();
        }
        self.page.set(page);
    }

    pub(super) fn go_back(self) {
        self.go(Direction::Back, 1);
    }

    pub(super) fn go_forward(self) {
        self.go(Direction::Forward, 1);
    }

    /// Back or Forward by a number of steps, one, or more from the list of the history: the page left goes on the other stack at its
    /// scroll position, with the pages passed over, and the page returned to shows in its tab, or in the preview tab, where it was left.
    pub(super) fn go(self, direction: Direction, steps: usize) {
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

    /// Closes a row, `own`, and every row under it, those whose keys begin with one of `under`, and the elements of the models there that
    /// have parts; a section and a kind of the Library, open until closed, stay as they are, as Collapse all leaves them.
    pub(super) fn collapse(self, own: Option<&str>, under: &[String]) {
        self.shut(self.wholes(|place| Some(place) == own || under.iter().any(|start| place.starts_with(start.as_str()))));
        let mut expanded = self.expanded;
        expanded.write().retain(|key| key.starts_with(CLOSED) || (Some(key.as_str()) != own && !under.iter().any(|start| key.starts_with(start.as_str()))));
    }

    /// Closes every row of the tree, but the sections and the kinds of the Library, which keep how they are.
    pub(super) fn collapse_all(self) {
        self.shut(self.wholes(|_| true));
        let mut expanded = self.expanded;
        expanded.write().retain(|key| key.starts_with(CLOSED));
    }

    /// Closes elements of a model that have parts under them, by their keys, which are open until closed.
    pub(super) fn shut(self, elements: Vec<String>) {
        let mut expanded = self.expanded;
        expanded.write().extend(elements.into_iter().map(|key| format!("{CLOSED}{key}")));
    }

    /// The elements of the models that have parts under them, by their keys, in the groups that a check of their keys picks.
    fn wholes(self, picked: impl Fn(&str) -> bool) -> Vec<String> {
        let hub = self.hub.peek();
        let Some(hub) = hub.as_ref() else { return Vec::new() };
        let mut found = Vec::new();
        for model in &hub.products {
            let wholes: HashSet<usize> = model.under.values().copied().collect();
            found.extend(wholes.into_iter().filter(|&whole| picked(&format!("{}:{}", name_of(model), tree_place(model, whole)))).map(|whole| key_of(model, whole)));
        }
        found
    }

    pub(super) fn toggle(mut self, key: &str) {
        let mut expanded = self.expanded.write();
        if !expanded.remove(key) {
            expanded.insert(key.to_string());
        }
    }

    pub(super) fn toggle_star(self, star: &Star) {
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

    pub(super) fn is_starred(&self, star: &Star) -> bool {
        match star {
            Star::Item(qid) => self.stars.read().contains(qid),
            Star::Group(path) => self.star_groups.read().contains(path),
            Star::Hub(page) => self.stars.read().contains(&format!("{HUB_STAR}{page}")),
        }
    }

    /// Starts to drag a sash from where the pointer is, on its axis; the size its part starts from, and the largest it may take, half
    /// the window for the side bar and all of the editor area but its least for the panel, are measured on the page a moment later.
    pub(super) fn start_sash(self, sash: Sash, from: f64) {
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
    pub(super) fn drag_sash(self, x: f64, y: f64) {
        let Some(SashDrag { sash, from, size: Some((size, largest)) }) = *self.sash.peek() else { return };
        let mut layout = self.layout;
        match sash {
            Sash::Side => layout.write().sidebar = (size + x - from).min(largest).max(SIDEBAR_MIN),
            Sash::Panel => layout.write().panel = Some((size - (y - from)).min(largest).max(PANEL_MIN)),
        }
    }

    pub(super) fn end_sash(self) {
        let mut drag = self.sash;
        drag.set(None);
    }

    /// Gives the part of a sash its default size back: the side bar its width, and the panel a third of the editor area; a drag that the
    /// first press of the double click started stops.
    pub(super) fn reset_sash(self, sash: Sash) {
        self.end_sash();
        let mut layout = self.layout;
        match sash {
            Sash::Side => layout.write().sidebar = state::SIDEBAR,
            Sash::Panel => layout.write().panel = None,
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
