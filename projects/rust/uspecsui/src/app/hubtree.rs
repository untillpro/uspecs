//! The sections of the tree of a hub: Products, a row per product with its collections under it, then, in a workspace, the Library,
//! with its kinds, their rule sets, their topics, and their rules, the deliverables, and the projects, each with its scope, its
//! architecture, and its rules. A section and a kind of the Library are open until closed, by a key of their own in
//! `State::expanded`, `~` before the key of the section; everything else opens by its key there, as a group of a product does.

use super::*;
use ws::{doc_name, LibraryKind, Project, RuleSet, Topic};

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

fn rule_row(view: &HubView, page: String, rule: &ws::Rule, depth: usize) -> Element {
    let code = rule_code(&rule.id);
    let status = rule.status.clone().unwrap_or_default();
    ws_row_full(
        view,
        &page,
        depth,
        None,
        tile("code", &code, rule_words(&code)),
        &rule.id,
        &rule.name,
        None,
        &status,
        Some(Page::Hub(page.clone())),
        "",
        true,
        "",
    )
}

/// A topic, a file of rules, and, open, its rules, each opening the page of the rule, by the key of what holds it; `above`, the keys
/// over it, which Starred only and a workset show whole.
fn topic_view(view: &HubView, holder: &str, above: &[&str], topic: &Topic, depth: usize) -> Element {
    let shown_rule = |rule: &ws::Rule| {
        let key = format!("{holder}#{}", rule.id);
        let mut keys = above.to_vec();
        keys.push(&key);
        view.listed(&keys)
    };
    let rules: Vec<&ws::Rule> =
        topic.rules.iter().filter(|rule| (view.hit(&[&topic.title]) || view.rule_hit(rule)) && shown_rule(rule)).collect();
    if rules.is_empty() && !(view.text.is_empty() && !view.listing() && topic.rules.is_empty()) {
        return rsx! {};
    }
    let key = ws_key(&topic.path);
    let open = view.open(&key);
    let count = if view.text.is_empty() && !view.listing() { topic.rules.len() } else { rules.len() };
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row(view, &format!("{key}-row"), depth, Some((key.clone(), open)), file_icon("file"), "", &topic.title, Some(count), "", None, "cat topic")}
            if open {
                for rule in rules {
                    {rule_row(view, format!("{holder}#{}", rule.id), rule, depth + 1)}
                }
            }
        }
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

/// A rule set, or a design system, of a kind of the Library: an empty default in italics, which holds for all with no rule yet, and
/// no star; a design system, its page; a rule set, its topics.
fn set_view(view: &HubView, kind: &LibraryKind, set: &RuleSet, all: &str) -> Element {
    if view.set_hits(set) == 0 && !(view.text.is_empty()) {
        return rsx! {};
    }
    let page = format!("library/{}/{}", kind.folder, set.name);
    if !view.set_listed(&page, set) {
        return rsx! {};
    }
    if set.empty {
        let words = format!("empty · {all}");
        return ws_row(view, &page, 2, None, tile("code", "RS", "Rule set, empty"), &set.name, &words, None, "", Some(Page::Hub(page.clone())), "empty");
    }
    let status = set.index.as_ref().and_then(|index| index.field("status")).unwrap_or_default().to_string();
    if kind.folder == "design-systems" {
        let what = set.index.as_ref().map(|index| index.description.clone()).unwrap_or_default();
        return ws_row_full(view, &page, 2, None, tile("product", "DS", "Design system"), &set.name, &what, None, &status, Some(Page::Hub(page.clone())), "", true, "");
    }
    let key = ws_key(&page);
    let open = view.open(&key);
    let count = set.rules().count();
    let above = ["library", page.as_str()];
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), 2, Some((key.clone(), open)), tile("code", "RS", "Rule set"), &set.name, "", Some(count), &status, Some(Page::Hub(page.clone())), "", true, "", None, view.fold(open, Some(&key), topic_keys(&set.topics), &set.name))}
            if open {
                for topic in set.topics.iter() {
                    {topic_view(view, &page, &above, topic, 3)}
                }
            }
        }
    }
}

/// The Library: a row per kind, open until closed, with its rule sets or its design systems; with its star on its head.
pub(super) fn library_section(view: &HubView, library: &ws::Library) -> Element {
    if view.contents {
        return rsx! {};
    }
    let open = view.unshut(&section_key("Library"));
    let shown: Vec<&LibraryKind> = library
        .kinds
        .iter()
        .filter(|kind| (view.text.is_empty() || kind.sets.iter().any(|set| view.set_hits(set) > 0)) && kind_listed(view, kind))
        .collect();
    if shown.is_empty() {
        return rsx! {};
    }
    let target = Page::Hub("library".to_string());
    let selected = *view.page == target;
    let count = library.kinds.iter().flat_map(|kind| kind.sets.iter()).filter(|set| !set.empty).count();
    let star = star_button(view.state, Star::Hub("library".to_string()), "Library", view.starred("library"));
    let fold = view.fold(open, None, library.kinds.iter().flat_map(kind_keys).collect(), "Library");
    rsx! {
        div { class: "group",
            {section_head(view.state, "Library", count, open, Some(target), selected, rsx! { if let Some(fold) = fold { {fold} } {star} })}
            if open {
                for kind in shown {
                    {kind_view(view, kind)}
                }
            }
        }
    }
}

/// Whether a kind of the Library shows with Starred only or a workset: one of its rule sets does, but an empty one, which none holds.
fn kind_listed(view: &HubView, kind: &LibraryKind) -> bool {
    !view.listing() || kind.sets.iter().any(|set| !set.empty && view.set_listed(&format!("library/{}/{}", kind.folder, set.name), set))
}

fn kind_view(view: &HubView, kind: &LibraryKind) -> Element {
    let key = kind_key(&kind.folder);
    let open = view.unshut(&key);
    let all = ws::LIBRARY_KINDS.iter().find(|(folder, ..)| *folder == kind.folder).map_or("", |(.., all)| *all);
    let count = kind.sets.iter().filter(|set| !set.empty).count();
    let page = format!("library/{}", kind.folder);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), 1, Some((format!("{CLOSED}{key}"), open)), file_icon("folder"), "", &kind.title, Some(count), "", Some(Page::Hub(page)), "cat kind", false, "", None, view.fold(open, None, kind_keys(kind), &kind.title))}
            if open {
                for set in kind.sets.iter().filter(|set| !(view.listing() && set.empty)) {
                    {set_view(view, kind, set, all)}
                }
            }
        }
    }
}

/// The deliverables: each with its kind and its star, a click opening its page.
pub(super) fn deliverables_section(view: &HubView) -> Element {
    let shown: Vec<&ws::Doc> = view
        .workspace
        .deliverables
        .iter()
        .filter(|doc| view.hit(&[doc_name(doc), &doc.description]) && view.listed(&[&format!("deliverable/{}", doc_name(doc))]))
        .collect();
    if shown.is_empty() {
        return rsx! {};
    }
    let open = view.unshut(&section_key("Deliverables"));
    let count = view.workspace.deliverables.len();
    rsx! {
        div { class: "group",
            {section_head(view.state, "Deliverables", count, open, None, false, section_star(view.state, "Deliverables", view.starred(DELIVERABLES)))}
            if open {
                for doc in shown {
                    {
                        let name = doc_name(doc).to_string();
                        let page = format!("deliverable/{name}");
                        let kind = doc.field("kind").unwrap_or_default().replace('_', " ");
                        let status = doc.field("status").unwrap_or_default().to_string();
                        ws_row_full(view, &page, 1, None, tile("work", "DLV", "Deliverable"), &name, &kind, None, &status, Some(Page::Hub(page.clone())), "", true, "")
                    }
                }
            }
        }
    }
}

/// The projects: each with its scope, its architecture, and its rules, those it takes from the Library as links to them.
pub(super) fn projects_section(view: &HubView) -> Element {
    let shown: Vec<&Project> = view
        .workspace
        .projects
        .iter()
        .filter(|project| {
            (!view.searching() || view.project_hits(project) > 0 || !view.file_hits(project).is_empty()) && view.listed(&[&format!("project/{}", project.name)])
        })
        .collect();
    if shown.is_empty() {
        return rsx! {};
    }
    let open = view.unshut(&section_key("Projects"));
    let count = view.workspace.projects.len();
    let under: Vec<String> = view.workspace.projects.iter().flat_map(|project| std::iter::once(ws_key(&format!("project/{}", project.name))).chain(project_keys(project))).collect();
    let fold = view.fold(open, None, under, "Projects");
    rsx! {
        div { class: "group",
            {section_head(view.state, "Projects", count, open, None, false, rsx! { if let Some(fold) = fold { {fold} } {section_star(view.state, "Projects", view.starred(PROJECTS))} })}
            if open {
                for project in shown {
                    {project_view(view, project)}
                }
            }
        }
    }
}

fn project_view(view: &HubView, project: &Project) -> Element {
    let page = format!("project/{}", project.name);
    let key = ws_key(&page);
    let open = view.open(&key);
    let status = project.doc.field("status").unwrap_or_default().to_string();
    let searching = view.searching();
    let whole = view.hit(&[&project.name]);
    let file_hits = view.file_hits(project);
    let components: Vec<&ws::Component> = project.components.iter().filter(|component| whole || component_hits(view, component)).collect();
    // The rule sets it takes from the Library, the defaults with them, each a link to its page
    let mut taken: Vec<String> = Vec::new();
    for (kind, field) in [("project-spec-rules", "project_spec_rule_sets"), ("code-rules", "code_rule_sets")] {
        for set in view.workspace.taken(kind, &project.doc.names(field)) {
            if !set.empty {
                taken.push(format!("{kind}/{}", set.name));
            }
        }
    }
    let rules_count = taken.len() + project.rules().count();
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), 1, Some((key.clone(), open)), tile("project", "PRJ", "Project"), &project.name, "", None, &status, Some(Page::Hub(page.clone())), "", true, "", None, view.fold(open, Some(&key), project_keys(project), &project.name))}
            if open {
                // What the project is first, then where its files are, then what holds for its code
                if !components.is_empty() || (!searching && !project.components.is_empty()) {
                    {part_view(view, project, "architecture", "Architecture", "", project.components.len(), groups_view(view, project, &format!("{page}/architecture"), &components, 3))}
                }
                // Searched, the folders and the files that match, under the folders over them, rather than what is at its root
                if searching && !file_hits.is_empty() {
                    {part_view(view, project, "scope", "Scope", &project.root, file_hits.len(), found_rows(view, project, file_hits, 3))}
                } else if !searching || whole {
                    {part_view(view, project, "scope", "Scope", &project.root, project.scope.len(), rsx! {
                        for entry in project.scope.iter() {
                            {entry_row(view, project, entry.trim_end_matches('/'), entry.ends_with('/'), entry.trim_end_matches('/'), 3, true)}
                        }
                    })}
                }
                if !searching || whole || project.rules().any(|rule| view.rule_hit(rule)) {
                    {part_view(view, project, "rules", "Rules", "", rules_count, rsx! {
                        if !searching || whole {
                            for set in taken.iter() {
                                {ws_row(view, &format!("{page}/rules/{set}"), 3, None, file_icon("link"), "", set, None, "", Some(Page::Hub(format!("library/{set}"))), "cat link")}
                            }
                        }
                        for own in project.own.iter() {
                            for topic in own.topics.iter() {
                                {topic_view(view, &page, &[page.as_str()], topic, 3)}
                            }
                        }
                    })}
                }
            }
        }
    }
}

/// Whether a component, or one of its parts, holds the text searched.
fn component_hits(view: &HubView, component: &ws::Component) -> bool {
    view.hit(&[&component.name, &component.what]) || component.parts.iter().any(|part| component_hits(view, part))
}

/// Components, then Subsystems, of the Architecture of a project or of a subsystem, `owner` its page: each a row as a kind of the
/// Library is, open until closed, with its count, opening to its own; an empty one left out.
fn groups_view(view: &HubView, project: &Project, owner: &str, components: &[&ws::Component], depth: usize) -> Element {
    let groups: Vec<(String, &str, Vec<&ws::Component>)> = [(false, "Components"), (true, "Subsystems")]
        .into_iter()
        .map(|(subsystems, title)| (group_key(owner, subsystems), title, components.iter().copied().filter(|component| component.subsystem == subsystems).collect::<Vec<_>>()))
        .filter(|(.., picked)| !picked.is_empty())
        .collect();
    rsx! {
        for (key, title, picked) in groups {
            div { key: "{key}", class: "group",
                {
                    let open = view.unshut(&key);
                    rsx! {
                        {ws_row(view, &format!("{key}-row"), depth, Some((format!("{CLOSED}{key}"), open)), file_icon("folder"), "", title, Some(picked.len()), "", Some(Page::Hub(owner.to_string())), "cat kind")}
                        if open {
                            for component in picked {
                                {component_view(view, project, component, depth + 1)}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A component or a subsystem of a project: its row, which opens its page, and, open, the folders and the files of its paths, then
/// its own components and subsystems, of a subsystem with a file.
fn component_view(view: &HubView, project: &Project, component: &ws::Component, depth: usize) -> Element {
    let page = format!("project/{}/architecture/{}", project.name, component.name);
    let key = ws_key(&page);
    let open = view.opened(&key);
    let (code, words) = if component.subsystem { ("SUB", "Subsystem") } else { ("CMP", "Component") };
    let toggle = (!component.paths.is_empty() || !component.parts.is_empty()).then(|| (key.clone(), open));
    let mut under = Vec::new();
    component_keys(project, component, &mut under);
    let fold = view.fold(open, Some(&key), under, &component.name);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), depth, toggle, tile("project", code, words), &component.name, &component.what, None, "", Some(Page::Hub(page.clone())), "", false, "", None, fold)}
            if open {
                for path in component.paths.iter() {
                    {
                        let path = path.trim_start_matches("./");
                        let dir = path.ends_with('/') || !path.rsplit('/').next().unwrap_or(path).contains('.');
                        entry_row(view, project, path.trim_end_matches('/'), dir, path.trim_end_matches('/'), depth + 1, false)
                    }
                }
                {groups_view(view, project, &page, &component.parts.iter().collect::<Vec<_>>(), depth + 1)}
            }
        }
    }
}

/// A folder or a file of a project, by its path from the root of the project, its label as the tree shows it: a folder opening to
/// what it holds, read when it first opens, by a click, as it has no page of its own, its right-click menu that of the folder; a file
/// opening its page; under Scope, `marks`, each with the component it is of.
pub(super) fn entry_row(view: &HubView, project: &Project, path: &str, dir: bool, label: &str, depth: usize, marks: bool) -> Element {
    let kind = if dir { "dir" } else { "file" };
    let page = format!("project/{}/{kind}/{path}", project.name);
    let mark = if marks { project.component_of(path).map(|component| format!("· {}", component.name)).unwrap_or_default() } else { String::new() };
    let label = if dir { format!("{label}/") } else { label.to_string() };
    if !dir {
        return ws_row_full(view, &page, depth, None, file_icon("file"), "", &label, None, "", Some(Page::Hub(page.clone())), "cat dir file", false, &mark);
    }
    let key = ws_key(&page);
    let open = view.opened(&key);
    let (name, dir_path) = (project.name.clone(), path.to_string());
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), depth, Some((key.clone(), open)), file_icon("folder"), "", &label, None, "", None, "cat dir", false, &mark, Some(Page::Hub(page.clone())), view.fold(open, Some(&key), vec![format!("{key}/")], &label))}
            if open {
                DirRows { project: name, dir: dir_path, depth: depth + 1, marks }
            }
        }
    }
}

/// A part of a project, Scope, Architecture, or Rules: its row, which opens its page, and, open, what it holds.
fn part_view(view: &HubView, project: &Project, part: &str, title: &str, what: &str, count: usize, body: Element) -> Element {
    let page = format!("project/{}/{part}", project.name);
    let key = ws_key(&page);
    let open = view.opened(&key) || (view.searching() && (part != "scope" || !view.file_hits(project).is_empty()));
    let label = if what.is_empty() { title.to_string() } else { format!("{title} · {what}") };
    // What opens under it: the components and their folders, the folders, or its own topics
    let under = match part {
        "architecture" => {
            let mut keys = Vec::new();
            for component in project.components.iter() {
                keys.push(ws_key(&format!("project/{}/architecture/{}", project.name, component.name)));
                component_keys(project, component, &mut keys);
            }
            keys
        }
        "scope" => vec![ws_key(&format!("project/{}/dir/", project.name))],
        _ => topic_keys(project.own.iter().flat_map(|set| set.topics.iter())),
    };
    let fold = view.fold(open, Some(&key), under, title);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), 2, Some((key.clone(), open)), file_icon("folder"), "", &label, Some(count), "", Some(Page::Hub(page.clone())), "cat part", false, "", None, fold)}
            if open { {body} }
        }
    }
}

/// The folders and the files of a project that match the search, as a tree of their paths: each under the folders over it, which show
/// open, folders first, then files, by their names; a folder that matches opening to what it holds, a file opening its page, and,
/// by contents, its lines that match under it.
fn found_rows(view: &HubView, project: &Project, hits: &[search::FileHit], depth: usize) -> Element {
    #[derive(Default)]
    struct Node<'a> {
        children: BTreeMap<String, Node<'a>>,
        hit: Option<&'a search::FileHit>,
    }
    let mut top = Node::default();
    for hit in hits {
        let mut node = &mut top;
        for part in hit.path.split('/') {
            node = node.children.entry(part.to_string()).or_default();
        }
        node.hit = Some(hit);
    }
    fn rows(view: &HubView, project: &Project, node: &Node, above: &str, depth: usize, found: &mut Vec<Element>) {
        let mut children: Vec<(&String, &Node)> = node.children.iter().collect();
        let is_dir = |node: &Node| !node.children.is_empty() || node.hit.is_some_and(|hit| hit.dir);
        children.sort_by(|a, b| is_dir(b.1).cmp(&is_dir(a.1)).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
        for (name, child) in children {
            let path = if above.is_empty() { name.clone() } else { format!("{above}/{name}") };
            if child.children.is_empty() {
                let Some(hit) = child.hit else { continue };
                found.push(entry_row(view, project, &path, hit.dir, name, depth, false));
                for line in &hit.lines {
                    if super::tree::take_line() {
                        found.push(line_row(view, project, &path, line, depth + 1));
                    }
                }
                continue;
            }
            // A folder over what matches, open while searching, its menu that of the folder
            let page = format!("project/{}/dir/{path}", project.name);
            let class = if child.hit.is_some() { "cat dir found" } else { "cat dir" };
            found.push(ws_row_menu(view, &format!("{}-found", ws_key(&page)), depth, None, file_icon("folder"), "", &format!("{name}/"), None, "", None, class, false, "", Some(Page::Hub(page)), None));
            rows(view, project, child, &path, depth + 1, found);
        }
    }
    let mut found = Vec::new();
    rows(view, project, &top, "", depth, &mut found);
    rsx! {
        {found.into_iter()}
    }
}

/// A line of a file that matches the search by contents, under the row of its file: its number and its text, the match marked; a
/// click opens the file at the line, the match selected.
fn line_row(view: &HubView, project: &Project, path: &str, line: &search::LineHit, depth: usize) -> Element {
    let state = view.state;
    let page = format!("project/{}/file/{path}", project.name);
    let text = view.files.text.clone();
    let number = line.number;
    let indent = 4 + depth * 12;
    let shown = line.text.clone();
    let key = format!("{page}:{number}");
    rsx! {
        div {
            key: "{key}",
            class: "sh-row hit",
            style: "padding-left: {indent}px",
            title: "{shown}",
            onclick: move |event| {
                let mut at = state.file_line;
                at.set(Some((page.clone(), number, text.clone())));
                state.click(&event, Page::Hub(page.clone()));
            },
            span { class: "tw" }
            span { class: "lno", "{number}" }
            span { class: "ln", {highlighted(&shown, &view.files.text)} }
        }
    }
}

/// The folders and the files of a folder of a project, under its row: read off the UI thread when the folder first opens, and kept
/// until it changes; each a row of its own.
#[component]
pub(super) fn DirRows(project: String, dir: String, depth: usize, marks: bool) -> Element {
    let state = use_context::<State>();
    let loaded = use_listing(state, &project, &dir);
    let hub = (*state.hub.read()).clone();
    let Some(workspace) = hub.as_ref().and_then(|hub| hub.workspace.clone()) else { return rsx! {} };
    let Some(found) = workspace.projects.iter().find(|one| one.name == project) else { return rsx! {} };
    let page = state.page.read().clone();
    let expanded = state.expanded.read().clone();
    let view = HubView {
        workspace: &workspace,
        state,
        page: &page,
        expanded: &expanded,
        text: String::new(),
        stars: BTreeSet::new(),
        listed: None,
        files: Arc::default(),
        contents: false,
    };
    let indent = 4 + depth * 12;
    match loaded {
        None => rsx! { div { class: "sh-row cat muted", style: "padding-left: {indent}px", "Reading..." } },
        Some(Loaded::Dir(entries)) if entries.is_empty() => rsx! { div { class: "sh-row cat muted", style: "padding-left: {indent}px", "Empty" } },
        Some(Loaded::Dir(entries)) => rsx! {
            for entry in entries.iter() {
                {
                    let path = if dir.is_empty() { entry.name.clone() } else { format!("{dir}/{}", entry.name) };
                    entry_row(&view, found, &path, entry.dir, &entry.name, depth, marks)
                }
            }
        },
        Some(Loaded::Failed(why)) => rsx! { div { class: "sh-row cat muted", style: "padding-left: {indent}px", title: "{why}", "Not read" } },
        Some(Loaded::File(..)) => rsx! {},
    }
}
