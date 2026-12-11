//! The sections of the tree of a hub: Products, a row per product with its collections under it, then, in a workspace, the Library,
//! with its kinds, their rule sets, their topics, and their rules, the deliverables, and the projects, each with its scope, its
//! architecture, and its rules. A section and a kind of the Library are open until closed, by a key of their own in
//! `State::expanded`, `~` before the key of the section; everything else opens by its key there, as a group of a product does.

use super::*;
use ws::{doc_name, LibraryKind, Project, RuleSet, Topic};

mod library;
mod projects;

pub(super) use library::*;
pub(super) use projects::*;

/// What closes a section or a kind of the Library, before its key, in `State::expanded`.
pub(super) const CLOSED: &str = "~";

pub(super) fn section_key(name: &str) -> String {
    format!("@section:{name}")
}

pub(super) fn kind_key(folder: &str) -> String {
    format!("@kind:{folder}")
}

/// The key of a row of the workspace that opens, by the key of its page, or by the path of a topic.
pub(super) fn ws_key(key: &str) -> String {
    format!("@ws:{key}")
}

/// The key of Components or Subsystems, `subsystems`, under the Architecture of a project, or under a subsystem of it, `owner` its page.
pub(super) fn group_key(owner: &str, subsystems: bool) -> String {
    format!("@group:{owner}:{}", if subsystems { "subsystems" } else { "components" })
}

/// Whether a section or a kind of the Library is closed.
pub(super) fn is_shut(expanded: &HashSet<String>, key: &str) -> bool {
    expanded.contains(&format!("{CLOSED}{key}"))
}

/// The rows of the tree down to a page of the workspace, which open when it opens.
pub(super) fn hub_reveal(hub: &Hub, key: &str) -> Vec<String> {
    let Some(workspace) = hub.workspace.as_ref() else { return Vec::new() };
    let path = key.split('#').next().unwrap_or_default();
    let parts: Vec<&str> = path.split('/').collect();
    let mut keys = Vec::new();
    match parts.as_slice() {
        ["library", rest @ ..] => {
            keys.push(section_key("Library"));
            if let Some(kind) = rest.first() {
                keys.push(kind_key(kind));
            }
            if rest.len() == 2 && key.contains('#') {
                keys.push(ws_key(path));
            }
        }
        ["deliverable", ..] => keys.push(section_key("Deliverables")),
        ["project", name, rest @ ..] => {
            keys.push(section_key("Projects"));
            keys.push(ws_key(&format!("project/{name}")));
            if key.contains('#') {
                keys.push(ws_key(&format!("project/{name}/rules")));
            }
            match rest {
                // A component opens Architecture, and each subsystem over it, with the group of each
                ["architecture", rest @ ..] => {
                    let mut owner = format!("project/{name}/architecture");
                    keys.push(ws_key(&owner));
                    let project = workspace.projects.iter().find(|project| project.name == *name);
                    let top: &[ws::Component] = project.map_or(&[], |project| &project.components);
                    if let Some(last) = rest.first() {
                        for component in chain(top, last) {
                            keys.push(group_key(&owner, component.subsystem));
                            owner = format!("project/{name}/architecture/{}", component.name);
                            if component.name != *last {
                                keys.push(ws_key(&owner));
                            }
                        }
                    }
                }
                // A folder or a file opens Scope and each folder over it
                ["dir" | "file", path @ ..] => {
                    keys.push(ws_key(&format!("project/{name}/scope")));
                    // A folder, which has no page, opens itself too, as `--open` of one asks
                    let upto = if rest[0] == "dir" { path.len() + 1 } else { path.len() };
                    for count in 1..upto {
                        keys.push(ws_key(&format!("project/{name}/dir/{}", path[..count].join("/"))));
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    // A rule opens the topic that holds it
    match workspace.place(key) {
        Some(ws::Place::Rule(_, rule)) | Some(ws::Place::ProjectRule(_, rule)) => keys.push(ws_key(&rule.path)),
        _ => {}
    }
    keys
}

/// The components from the top of an Architecture down to the one named, each subsystem over it first; none when no such one.
fn chain<'a>(level: &'a [ws::Component], name: &str) -> Vec<&'a ws::Component> {
    for component in level {
        if component.name == name {
            return vec![component];
        }
        let below = chain(&component.parts, name);
        if !below.is_empty() {
            return [vec![component], below].concat();
        }
    }
    Vec::new()
}

/// What a star of a page of the workspace is kept as in Starred and in a workset, before the key of its page, so that it names no
/// product and no item of one.
pub(super) const HUB_STAR: &str = "@hub:";

/// The keys of the sections Products, Deliverables, and Projects, which a star stars whole, as no page has them; the Library has its
/// page, `library`.
pub(super) const PRODUCTS: &str = "products";
pub(super) const DELIVERABLES: &str = "deliverables";
pub(super) const PROJECTS: &str = "projects";

/// The star of a section, Products, Deliverables, or Projects, on its head.
pub(super) fn section_star(state: State, name: &str, starred: bool) -> Element {
    star_button(state, Star::Hub(name.to_lowercase()), name, starred)
}

/// What the sections of the workspace share: the workspace, the page open, the rows open, and the text searched, in lower case, the
/// rows of the workspace showing only what holds it; the pages starred, by their keys; and, with Starred only or a workset shown, the
/// keys of each, a row showing when each holds it or what is over it.
pub(super) struct HubView<'a> {
    pub(super) workspace: &'a Workspace,
    pub(super) state: State,
    pub(super) page: &'a Page,
    pub(super) expanded: &'a HashSet<String>,
    pub(super) text: String,
    pub(super) stars: BTreeSet<String>,
    pub(super) listed: Option<Vec<BTreeSet<String>>>,
    /// The folders and the files that match the search, by names or by contents, under the Scope of their projects; and whether it
    /// searches by contents, which matches nothing else of the workspace.
    pub(super) files: Arc<search::FileFound>,
    pub(super) contents: bool,
}

/// The keys of the pages of the workspace among keys of Starred or of a workset.
pub(super) fn hub_stars<'a>(keys: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
    keys.into_iter().filter_map(|key| key.strip_prefix(HUB_STAR)).map(str::to_string).collect()
}

impl HubView<'_> {
    /// Whether a row shows with Starred only or a workset shown: each holds it, or what is over it, `keys` from the top down.
    fn listed(&self, keys: &[&str]) -> bool {
        // A deliverable or a project shows too when its section is starred, or in the workset, whole
        let section = keys.first().and_then(|key| match key.split('/').next() {
            Some("deliverable") => Some(DELIVERABLES),
            Some("project") => Some(PROJECTS),
            _ => None,
        });
        self.listed.as_ref().is_none_or(|sets| sets.iter().all(|set| section.is_some_and(|section| set.contains(section)) || keys.iter().any(|key| set.contains(*key))))
    }

    fn listing(&self) -> bool {
        self.listed.is_some()
    }

    fn set_listed(&self, page: &str, set: &RuleSet) -> bool {
        self.listed(&["library", page]) || set.rules().any(|rule| self.listed(&["library", page, &format!("{page}#{}", rule.id)]))
    }

    fn starred(&self, key: &str) -> bool {
        self.stars.contains(key)
    }

    /// Whether the tree is searched, by names or by contents.
    fn searching(&self) -> bool {
        !self.text.is_empty() || self.contents
    }

    /// Whether words hold the text of Names; by contents, nothing of the workspace but its files matches.
    fn hit(&self, words: &[&str]) -> bool {
        !self.contents && (self.text.is_empty() || words.iter().any(|word| word.to_lowercase().contains(&self.text)))
    }

    fn file_hits(&self, project: &Project) -> &[search::FileHit] {
        self.files.of(&project.name)
    }

    fn rule_hit(&self, rule: &ws::Rule) -> bool {
        self.hit(&[&rule.id, &rule.name])
    }

    fn topic_hits(&self, topic: &Topic) -> usize {
        if self.hit(&[&topic.title]) { topic.rules.len().max(1) } else { topic.rules.iter().filter(|rule| self.rule_hit(rule)).count() }
    }

    fn set_hits(&self, set: &RuleSet) -> usize {
        if self.hit(&[&set.name]) { set.rules().count().max(1) } else { set.topics.iter().map(|topic| self.topic_hits(topic)).sum() }
    }

    fn project_hits(&self, project: &Project) -> usize {
        if self.hit(&[&project.name]) {
            return 1;
        }
        project.all_components().iter().filter(|component| self.hit(&[&component.name, &component.what])).count() + project.rules().filter(|rule| self.rule_hit(rule)).count()
    }

    /// Whether a row that opens by its key is open: always while searching, or while Starred only or a workset narrows the tree.
    fn open(&self, key: &str) -> bool {
        self.searching() || self.listing() || self.expanded.contains(key)
    }

    /// Whether a part of a project, a component, or a folder is open: by its key alone, as opening them all would read every folder.
    fn opened(&self, key: &str) -> bool {
        self.expanded.contains(key)
    }

    /// Whether a section or a kind of the Library is open: unless closed, and always while searching.
    fn unshut(&self, key: &str) -> bool {
        self.searching() || self.listing() || !is_shut(self.expanded, key)
    }

    /// The Collapse of an open row, by its key, `own`, or of a section or a kind, which keep open, with no key: with rows open under it,
    /// by the keys they start with, `under`; none while searching or narrowed, as every row then shows open.
    fn fold(&self, open: bool, own: Option<&str>, under: Vec<String>, name: &str) -> Option<Element> {
        if !open || self.searching() || self.listing() {
            return None;
        }
        fold_button(self.state, self.expanded, own.map(str::to_string), under, name)
    }

    /// The rows that match, of the sections of the workspace.
    pub(super) fn matches(&self) -> usize {
        if self.text.is_empty() {
            return 0;
        }
        let library: usize = self.workspace.library.as_ref().map_or(0, |library| library.kinds.iter().flat_map(|kind| kind.sets.iter()).map(|set| self.set_hits(set)).sum());
        let deliverables = self.workspace.deliverables.iter().filter(|doc| self.hit(&[doc_name(doc), &doc.description])).count();
        let projects: usize = self.workspace.projects.iter().map(|project| self.project_hits(project)).sum();
        library + deliverables + projects
    }
}

/// The head of a section: its twisty, its name in capitals, and its count; a click on it opens or closes it, and on its name opens its
/// page, if it has one.
pub(super) fn section_head(state: State, name: &str, count: usize, open: bool, target: Option<Page>, selected: bool, end: Element) -> Element {
    let key = format!("{CLOSED}{}", section_key(name));
    let toggle = key.clone();
    let twisty = if open { "twisty-open" } else { "twisty" };
    let class = if selected { "sh-row root section sel" } else { "sh-row root section" };
    let has_page = target.is_some();
    rsx! {
        div {
            class: "{class}",
            style: "padding-left: 4px",
            onclick: move |event| match target.clone() {
                Some(page) => state.click(&event, page),
                None => state.toggle(&key),
            },
            span {
                class: "tw",
                onclick: move |event| {
                    event.stop_propagation();
                    state.toggle(&toggle);
                },
                {icon(twisty)}
            }
            span { class: if has_page { "nm pri link" } else { "nm pri" }, "{name}" }
            span { class: "end",
                span { class: "sh-count", "{count}" }
                {end}
            }
        }
    }
}

/// A row of the workspace: its twisty, when it opens, by `toggle`; its mark; its ID or name; what it is, muted; its count and its
/// status; a click opens its page, if it has one, else opens or closes it, and a right click its menu.
#[allow(clippy::too_many_arguments)]
fn ws_row(view: &HubView, key: &str, depth: usize, toggle: Option<(String, bool)>, mark: Element, id: &str, name: &str, count: Option<usize>, status: &str, target: Option<Page>, class: &str) -> Element {
    ws_row_full(view, key, depth, toggle, mark, id, name, count, status, target, class, false, "")
}

/// A row of the workspace, as `ws_row` draws it, with its star when `star`, the star of the page it opens, and a note after its
/// name, faint, such as the component that a folder is of.
#[allow(clippy::too_many_arguments)]
fn ws_row_full(
    view: &HubView,
    key: &str,
    depth: usize,
    toggle: Option<(String, bool)>,
    mark: Element,
    id: &str,
    name: &str,
    count: Option<usize>,
    status: &str,
    target: Option<Page>,
    class: &str,
    star: bool,
    note: &str,
) -> Element {
    ws_row_menu(view, key, depth, toggle, mark, id, name, count, status, target, class, star, note, None, None)
}

/// A row as `ws_row_full` draws it, whose right-click menu is that of `menu` when it opens no page, as a folder of a project, which
/// a click opens or closes; with `fold`, its Collapse, before its star.
#[allow(clippy::too_many_arguments)]
fn ws_row_menu(
    view: &HubView,
    key: &str,
    depth: usize,
    toggle: Option<(String, bool)>,
    mark: Element,
    id: &str,
    name: &str,
    count: Option<usize>,
    status: &str,
    target: Option<Page>,
    class: &str,
    star: bool,
    note: &str,
    menu: Option<Page>,
    fold: Option<Element>,
) -> Element {
    let state = view.state;
    let controls = consume_context::<Controls>();
    let pointed = target.clone().or(menu);
    let star = match (&target, star) {
        (Some(Page::Hub(page)), true) => {
            let label = if name.is_empty() || !id.is_empty() { id.to_string() } else { name.to_string() };
            Some(star_button(state, Star::Hub(page.clone()), &label, view.starred(page)))
        }
        _ => None,
    };
    let selected = if target.as_ref() == Some(view.page) { " sel" } else { "" };
    let indent = 4 + depth * 12;
    let tone = tone(status);
    let status = status.to_string();
    let switch = toggle.as_ref().map(|(key, _)| key.clone());
    let twisty = toggle.as_ref().map(|(_, open)| if *open { "twisty-open" } else { "twisty" });
    let on_twisty = switch.clone();
    let title = if name.is_empty() { id.to_string() } else { format!("{id}: {name}") };
    rsx! {
        div {
            key: "{key}",
            class: "sh-row {class}{selected}",
            style: "padding-left: {indent}px",
            title: "{title}",
            onclick: move |event| match (target.clone(), switch.clone()) {
                (Some(page), _) => state.click(&event, page),
                (None, Some(key)) => state.toggle(&key),
                (None, None) => {}
            },
            oncontextmenu: move |event| {
                if let Some(page) = pointed.clone() {
                    row_context(controls, event, page);
                }
            },
            span {
                class: "tw",
                onclick: move |event| {
                    if let Some(key) = &on_twisty {
                        event.stop_propagation();
                        state.toggle(key);
                    }
                },
                if let Some(twisty) = twisty { {icon(twisty)} }
            }
            {mark}
            if !id.is_empty() { span { class: "id", "{id}" } }
            span { class: "nm", "{name}" }
            if !note.is_empty() { span { class: "cmp", "{note}" } }
            span { class: "end",
                if let Some(count) = count { span { class: "sh-count", "{count}" } }
                if !status.is_empty() { span { class: "sh-dot {tone}", title: "{status}" } }
                if let Some(fold) = fold { {fold} }
                if let Some(star) = star { {star} }
            }
        }
    }
}

pub(super) fn tile(realm: &str, code: &str, title: &str) -> Element {
    rsx! {
        span { class: "sh-kind {realm}", title: "{title}", "{code}" }
    }
}

fn file_icon(name: &str) -> Element {
    rsx! {
        span { class: "fi", {icon(name)} }
    }
}

/// The code of the tile of a rule, its kind before its number, e.g. `CR` of `CR-2`.
pub(super) fn rule_code(id: &str) -> String {
    id.rsplit_once('-').map_or(id, |(code, _)| code).rsplit('/').next().unwrap_or(id).to_string()
}

/// The words of the kind of a rule, by its code.
pub(super) fn rule_words(code: &str) -> &'static str {
    match code {
        "CR" => "Code rule",
        "PSR" => "Product specification rule",
        "PJSR" => "Project specification rule",
        _ => "Rule",
    }
}

/// The keys of topics, which open their rules.
fn topic_keys<'a>(topics: impl IntoIterator<Item = &'a Topic>) -> Vec<String> {
    topics.into_iter().map(|topic| ws_key(&topic.path)).collect()
}

/// The keys of the rows of a project under a component: the folders of its paths and of those of its parts, and its parts.
fn component_keys(project: &Project, component: &ws::Component, keys: &mut Vec<String>) {
    for path in component.paths.iter() {
        keys.push(ws_key(&format!("project/{}/dir/{}", project.name, path.trim_start_matches("./").trim_end_matches('/'))));
    }
    for part in component.parts.iter() {
        keys.push(ws_key(&format!("project/{}/architecture/{}", project.name, part.name)));
        component_keys(project, part, keys);
    }
}

/// The keys of the rows of a project under it: its parts, components, and folders, and its own topics.
fn project_keys(project: &Project) -> Vec<String> {
    let mut keys = vec![ws_key(&format!("project/{}/", project.name))];
    keys.extend(topic_keys(project.own.iter().flat_map(|set| set.topics.iter())));
    keys
}

/// The keys of the rows under a kind of the Library: its rule sets and their topics.
fn kind_keys(kind: &LibraryKind) -> Vec<String> {
    let mut keys = vec![ws_key(&format!("library/{}/", kind.folder))];
    keys.extend(topic_keys(kind.sets.iter().flat_map(|set| set.topics.iter())));
    keys
}
