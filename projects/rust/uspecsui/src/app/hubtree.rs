//! The sections of the tree of a hub: Products, a row per product with its collections under it, then, in a specifications hub, the Library,
//! with its kinds, their rule sets, their topics, and their rules, the deliverables, and the projects, under their repositories, each with its architecture, the
//! files at the root of its scope, and its rules. A section and a kind of the Library are open until closed, by a key of their own in
//! `State::expanded`, `~` before the key of the section; everything else opens by its key there, as a group of a product does.

use super::*;
use ws::{doc_name, LibraryKind, Project, RuleSet, Topic};

mod found;
mod library;
mod projects;
mod repositories;

pub(super) use found::search_hub;
use found::doc_lines;

pub(super) use library::*;
pub(super) use projects::*;
pub(super) use repositories::*;

/// What closes a section or a kind of the Library, before its key, in `State::expanded`.
pub(super) const CLOSED: &str = "~";

pub(super) fn section_key(name: &str) -> String {
    format!("@section:{name}")
}

pub(super) fn kind_key(folder: &str) -> String {
    format!("@kind:{folder}")
}

/// The key of a row of the specifications hub that opens, by the key of its page, or by the path of a topic.
pub(super) fn ws_key(key: &str) -> String {
    format!("@ws:{key}")
}

/// Whether a section or a kind of the Library is closed.
pub(super) fn is_shut(expanded: &HashSet<String>, key: &str) -> bool {
    expanded.contains(&format!("{CLOSED}{key}"))
}

/// The rows of the tree down to a page of the specifications hub, which open when it opens.
pub(super) fn hub_reveal(hub: &Hub, key: &str) -> Vec<String> {
    let Some(workspace) = hub.workspace.as_ref() else { return Vec::new() };
    // A repository opens itself, to its projects
    if key.starts_with(ws::REPOSITORY) {
        return vec![section_key("Projects"), ws_key(key)];
    }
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
            // A component of a design system opens its design system, and the groups that hold it
            if let ["design-systems", system, name] = rest {
                let page = format!("library/design-systems/{system}");
                keys.push(ws_key(&page));
                let component = workspace.library.as_ref().and_then(|library| library.kinds.iter().find(|kind| kind.folder == "design-systems")).and_then(|kind| kind.sets.iter().find(|set| set.name == *system)).and_then(|set| set.component(name));
                for depth in 1..=component.map_or(0, |component| component.group.len()) {
                    keys.push(library::component_group_key(&page, &component.map_or(&[][..], |component| &component.group)[..depth]));
                }
            }
        }
        ["deliverable", ..] => keys.push(section_key("Deliverables")),
        ["project", name, rest @ ..] => {
            keys.push(section_key("Projects"));
            keys.extend(workspace.projects.iter().find(|project| project.name == *name).map(|project| ws_key(&format!("{}{}", ws::REPOSITORY, project.repository))));
            keys.push(ws_key(&format!("project/{name}")));
            if key.contains('#') {
                keys.push(ws_key(&format!("project/{name}/rules")));
            }
            match rest {
                // A part opens Architecture and each subsystem over it
                ["architecture", last, ..] => {
                    keys.push(ws_key(&format!("project/{name}/architecture")));
                    let project = workspace.projects.iter().find(|project| project.name == *name);
                    let top: &[ws::Component] = project.map_or(&[], |project| &project.components);
                    for component in chain(top, last).into_iter().filter(|component| component.name != *last) {
                        keys.push(ws_key(&format!("project/{name}/architecture/{}", component.name)));
                    }
                }
                // A folder or a file opens the component whose path holds it and each folder over it; a file at the root, the project
                ["dir" | "file", path @ ..] => {
                    if let Some(project) = workspace.projects.iter().find(|project| project.name == *name) {
                        keys.extend(entry_keys(project, &path.join("/"), rest[0] == "dir"));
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

/// What a star of a page of the specifications hub is kept as in Starred and in a workset, before the key of its page, so that it names no
/// product and no item of one.
pub(super) const HUB_STAR: &str = "@hub:";

/// The keys of the sections Products, Deliverables, and Projects, which a star stars whole, as no page has them; the Library has its
/// page, `library`.
pub(super) const PRODUCTS: &str = "products";
pub(super) const DELIVERABLES: &str = "deliverables";
pub(super) const PROJECTS: &str = "projects";

/// Whether a star is kept on a part of a project, e.g. `@hub:project/shop/architecture/Server`, which has none.
pub(super) fn of_part(key: &str) -> bool {
    let project = key.strip_prefix(HUB_STAR).and_then(|page| page.strip_prefix("project/"));
    project.is_some_and(|rest| rest.split('#').next().unwrap_or_default().contains('/'))
}

/// The star of a section, Products, Deliverables, or Projects, on its head.
pub(super) fn section_star(state: State, name: &str, starred: bool) -> Element {
    star_button(state, Star::Hub(name.to_lowercase()), name, starred)
}

/// What the sections of the specifications hub share: the specifications hub, the page open, the rows open, and the text searched, in lower case, the
/// rows of the specifications hub showing only what holds it; the pages starred, by their keys; and, with Starred only or a workset shown, the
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
    /// searches by contents, which matches nothing else of the specifications hub.
    pub(super) files: Arc<search::FileFound>,
    pub(super) contents: bool,
    /// By contents: what matches in the files of the specifications hub itself, by the keys of their pages, and the text searched.
    pub(super) docs: Arc<HashMap<String, Found>>,
    pub(super) searched: String,
    /// The open questions and the problems of the rule sets and of the projects.
    pub(super) questions: Counts,
    pub(super) problems: Counts,
}

/// The keys of the pages of the specifications hub among keys of Starred or of a workset.
pub(super) fn hub_stars<'a>(keys: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
    keys.into_iter().filter_map(|key| key.strip_prefix(HUB_STAR)).map(str::to_string).collect()
}

impl HubView<'_> {
    /// Whether a row shows with Starred only or a workset shown: each holds it, or what is over it, `keys` from the top down.
    fn listed(&self, keys: &[&str]) -> bool {
        // A deliverable, a repository, or a project shows too when its section is starred, or in the workset, whole
        let section = keys.first().and_then(|key| match key.split('/').next() {
            Some("deliverable") => Some(DELIVERABLES),
            Some("project" | "repository") => Some(PROJECTS),
            _ => None,
        });
        self.listed.as_ref().is_none_or(|sets| sets.iter().all(|set| section.is_some_and(|section| set.contains(section)) || keys.iter().any(|key| set.contains(*key))))
    }

    fn listing(&self) -> bool {
        self.listed.is_some()
    }

    fn set_listed(&self, page: &str, set: &RuleSet) -> bool {
        self.listed(&["library", page])
            || set.rules().any(|rule| self.listed(&["library", page, &format!("{page}#{}", rule.id)]))
            || set.components.iter().any(|component| self.listed(&["library", page, &format!("{page}/{}", component.name)]))
    }

    fn starred(&self, key: &str) -> bool {
        self.stars.contains(key)
    }

    /// Whether the tree is searched, by names or by contents.
    fn searching(&self) -> bool {
        !self.text.is_empty() || self.contents
    }

    /// Whether a page of the specifications hub matches: its words, by names, or its text, by contents.
    fn finds(&self, key: &str, words: &[&str]) -> bool {
        self.hit(words) || self.docs.contains_key(key)
    }

    /// Whether words hold the text of Names; none does by contents, which `finds` tells by the page.
    fn hit(&self, words: &[&str]) -> bool {
        !self.contents && (self.text.is_empty() || words.iter().any(|word| word.to_lowercase().contains(&self.text)))
    }

    fn file_hits(&self, project: &Project) -> &[search::FileHit] {
        self.files.of(&project.name)
    }

    /// A rule, by the key of the page of what holds it, its rule set or its project.
    fn rule_hit(&self, holder: &str, rule: &ws::Rule) -> bool {
        self.finds(&format!("{holder}#{}", rule.id), &[&rule.id, &rule.name])
    }

    /// A component of a design system of the Library, by the key of the page of its design system: its ID or its title, by names, or the
    /// text of its file, by contents.
    fn design_hit(&self, system: &str, component: &ws::DesignComponent) -> bool {
        self.finds(&format!("{system}/{}", component.name), &[&component.name, &component.title])
    }

    fn topic_hits(&self, holder: &str, topic: &Topic) -> usize {
        if self.hit(&[&topic.title]) { topic.rules.len().max(1) } else { topic.rules.iter().filter(|rule| self.rule_hit(holder, rule)).count() }
    }

    fn set_hits(&self, kind: &LibraryKind, set: &RuleSet) -> usize {
        let page = format!("library/{}/{}", kind.folder, set.name);
        let components = set.components.iter().filter(|component| self.design_hit(&page, component)).count();
        if self.hit(&[&set.name]) {
            return set.rules().count().max(1).max(set.components.len());
        }
        usize::from(self.docs.contains_key(&page)) + components + set.topics.iter().map(|topic| self.topic_hits(&page, topic)).sum::<usize>()
    }

    /// A repository by its name, which names match alone, as it has no text.
    fn repository_hit(&self, repository: &ws::Repository) -> bool {
        self.hit(&[&repository.name])
    }

    /// Whether something of a project matches: itself, a part or a rule of it, or a folder or a file.
    fn project_found(&self, project: &Project) -> bool {
        self.project_hits(project) > 0 || !self.file_hits(project).is_empty()
    }

    fn project_hits(&self, project: &Project) -> usize {
        if self.hit(&[&project.name]) {
            return 1;
        }
        let page = format!("project/{}", project.name);
        let components = project.all_components().iter().filter(|component| self.component_hit(project, component)).count();
        usize::from(self.docs.contains_key(&page)) + components + project.rules().filter(|rule| self.rule_hit(&page, rule)).count()
    }

    /// A component or a subsystem by itself: its name or what it does, by names, or the text of its file, by contents, when it has one.
    fn component_hit(&self, project: &Project, component: &ws::Component) -> bool {
        self.finds(&format!("project/{}/architecture/{}", project.name, component.name), &[&component.name, &component.what])
    }

    fn deliverable_hit(&self, doc: &ws::Doc) -> bool {
        self.finds(&format!("deliverable/{}", doc_name(doc)), &[doc_name(doc), &doc.description])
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
        fold_button(self.state, self.expanded, own.map(str::to_string), under, false, name)
    }

    /// The rows that match, of the sections of the specifications hub.
    pub(super) fn matches(&self) -> usize {
        if !self.searching() {
            return 0;
        }
        let library: usize = self.workspace.library.as_ref().map_or(0, |library| library.kinds.iter().flat_map(|kind| kind.sets.iter().map(move |set| self.set_hits(kind, set))).sum());
        let deliverables = self.workspace.deliverables.iter().filter(|doc| self.deliverable_hit(doc)).count();
        let projects: usize = self.workspace.projects.iter().map(|project| self.project_hits(project)).sum();
        let repositories = self.workspace.repositories.iter().filter(|repository| self.repository_hit(repository)).count();
        library + deliverables + repositories + projects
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

/// A row of the specifications hub: its twisty, when it opens, by `toggle`; its mark; its ID or name; what it is, muted; its count and its
/// status; a click opens its page, if it has one, else opens or closes it, and a right click its menu.
#[allow(clippy::too_many_arguments)]
fn ws_row(view: &HubView, key: &str, depth: usize, toggle: Option<(String, bool)>, mark: Element, id: &str, name: &str, count: Option<usize>, status: &str, target: Option<Page>, class: &str) -> Element {
    ws_row_full(view, key, depth, toggle, mark, id, name, count, status, target, class, false, "")
}

/// A row of the specifications hub, as `ws_row` draws it, with its star when `star`, the star of the page it opens, and a note after its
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
    // The row of a rule set or of a project counts the open questions and the problems under it, as that of a product does
    let (questions, problems) = match &target {
        Some(Page::Hub(page)) => (
            view.questions.get(page).map(|(count, spec)| question_count(state, *count, spec)),
            view.problems.get(page).map(|(count, spec)| problem_count(state, *count, spec)),
        ),
        _ => (None, None),
    };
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
                if let Some(questions) = questions { {questions} }
                if let Some(problems) = problems { {problems} }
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
