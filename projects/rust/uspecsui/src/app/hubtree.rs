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
        ["project", name, ..] => {
            keys.push(section_key("Projects"));
            keys.push(ws_key(&format!("project/{name}")));
            if key.contains('#') {
                keys.push(ws_key(&format!("project/{name}/rules")));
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

/// What the sections of the workspace share: the workspace, the page open, the rows open, and the text searched, in lower case, the
/// rows of the workspace showing only what holds it, and none with Starred only or a workset shown, as they hold no rule.
pub(super) struct HubView<'a> {
    pub(super) workspace: &'a Workspace,
    pub(super) state: State,
    pub(super) page: &'a Page,
    pub(super) expanded: &'a HashSet<String>,
    pub(super) text: String,
}

impl HubView<'_> {
    fn hit(&self, words: &[&str]) -> bool {
        self.text.is_empty() || words.iter().any(|word| word.to_lowercase().contains(&self.text))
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
        project.components.iter().filter(|(name, what)| self.hit(&[name, what])).count() + project.rules().filter(|rule| self.rule_hit(rule)).count()
    }

    /// Whether a row that opens by its key is open: always while searching.
    fn open(&self, key: &str) -> bool {
        !self.text.is_empty() || self.expanded.contains(key)
    }

    /// Whether a section or a kind of the Library is open: unless closed, and always while searching.
    fn unshut(&self, key: &str) -> bool {
        !self.text.is_empty() || !is_shut(self.expanded, key)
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
/// status; a click opens its page, if it has one, else opens or closes it.
#[allow(clippy::too_many_arguments)]
fn ws_row(view: &HubView, key: &str, depth: usize, toggle: Option<(String, bool)>, mark: Element, id: &str, name: &str, count: Option<usize>, status: &str, target: Option<Page>, class: &str) -> Element {
    let state = view.state;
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
            span { class: "end",
                if let Some(count) = count { span { class: "sh-count", "{count}" } }
                if !status.is_empty() { span { class: "sh-dot {tone}", title: "{status}" } }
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
    ws_row(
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
    )
}

/// A topic, a file of rules, and, open, its rules, each opening the page of the rule, by the key of what holds it.
fn topic_view(view: &HubView, holder: &str, topic: &Topic, depth: usize) -> Element {
    let hits = view.topic_hits(topic);
    if hits == 0 {
        return rsx! {};
    }
    let key = ws_key(&topic.path);
    let open = view.open(&key);
    let rules: Vec<&ws::Rule> = if view.hit(&[&topic.title]) { topic.rules.iter().collect() } else { topic.rules.iter().filter(|rule| view.rule_hit(rule)).collect() };
    let count = if view.text.is_empty() { topic.rules.len() } else { rules.len() };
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

/// A rule set, or a design system, of a kind of the Library: an empty default in italics, which holds for all with no rule yet; a
/// design system, its page; a rule set, its topics.
fn set_view(view: &HubView, kind: &LibraryKind, set: &RuleSet, all: &str) -> Element {
    if view.set_hits(set) == 0 && !(view.text.is_empty()) {
        return rsx! {};
    }
    let page = format!("library/{}/{}", kind.folder, set.name);
    if set.empty {
        let words = format!("empty · {all}");
        return ws_row(view, &page, 2, None, tile("code", "RS", "Rule set, empty"), &set.name, &words, None, "", Some(Page::Hub(page.clone())), "empty");
    }
    let status = set.index.as_ref().and_then(|index| index.field("status")).unwrap_or_default().to_string();
    if kind.folder == "design-systems" {
        let what = set.index.as_ref().map(|index| index.description.clone()).unwrap_or_default();
        return ws_row(view, &page, 2, None, tile("product", "DS", "Design system"), &set.name, &what, None, &status, Some(Page::Hub(page.clone())), "");
    }
    let key = ws_key(&page);
    let open = view.open(&key);
    let count = set.rules().count();
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row(view, &format!("{key}-row"), 2, Some((key.clone(), open)), tile("code", "RS", "Rule set"), &set.name, "", Some(count), &status, Some(Page::Hub(page.clone())), "")}
            if open {
                for topic in set.topics.iter() {
                    {topic_view(view, &page, topic, 3)}
                }
            }
        }
    }
}

/// The Library: a row per kind, open until closed, with its rule sets or its design systems.
pub(super) fn library_section(view: &HubView, library: &ws::Library) -> Element {
    let open = view.unshut(&section_key("Library"));
    let shown: Vec<&LibraryKind> = library.kinds.iter().filter(|kind| view.text.is_empty() || kind.sets.iter().any(|set| view.set_hits(set) > 0)).collect();
    if shown.is_empty() {
        return rsx! {};
    }
    let target = Page::Hub("library".to_string());
    let selected = *view.page == target;
    let count = library.kinds.iter().flat_map(|kind| kind.sets.iter()).filter(|set| !set.empty).count();
    rsx! {
        div { class: "group",
            {section_head(view.state, "Library", count, open, Some(target), selected, rsx! {})}
            if open {
                for kind in shown {
                    {kind_view(view, kind)}
                }
            }
        }
    }
}

fn kind_view(view: &HubView, kind: &LibraryKind) -> Element {
    let key = kind_key(&kind.folder);
    let open = view.unshut(&key);
    let all = ws::LIBRARY_KINDS.iter().find(|(folder, ..)| *folder == kind.folder).map_or("", |(.., all)| *all);
    let count = kind.sets.iter().filter(|set| !set.empty).count();
    let page = format!("library/{}", kind.folder);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row(view, &format!("{key}-row"), 1, Some((format!("{CLOSED}{key}"), open)), file_icon("folder"), "", &kind.title, Some(count), "", Some(Page::Hub(page)), "cat kind")}
            if open {
                for set in kind.sets.iter() {
                    {set_view(view, kind, set, all)}
                }
            }
        }
    }
}

/// The deliverables: each with its kind, a click opening its page.
pub(super) fn deliverables_section(view: &HubView) -> Element {
    let shown: Vec<&ws::Doc> = view.workspace.deliverables.iter().filter(|doc| view.hit(&[doc_name(doc), &doc.description])).collect();
    if shown.is_empty() {
        return rsx! {};
    }
    let open = view.unshut(&section_key("Deliverables"));
    let count = view.workspace.deliverables.len();
    rsx! {
        div { class: "group",
            {section_head(view.state, "Deliverables", count, open, None, false, rsx! {})}
            if open {
                for doc in shown {
                    {
                        let name = doc_name(doc).to_string();
                        let page = format!("deliverable/{name}");
                        let kind = doc.field("kind").unwrap_or_default().replace('_', " ");
                        let status = doc.field("status").unwrap_or_default().to_string();
                        ws_row(view, &page, 1, None, tile("work", "DLV", "Deliverable"), &name, &kind, None, &status, Some(Page::Hub(page.clone())), "")
                    }
                }
            }
        }
    }
}

/// The projects: each with its scope, its architecture, and its rules, those it takes from the Library as links to them.
pub(super) fn projects_section(view: &HubView) -> Element {
    let shown: Vec<&Project> = view.workspace.projects.iter().filter(|project| view.text.is_empty() || view.project_hits(project) > 0).collect();
    if shown.is_empty() {
        return rsx! {};
    }
    let open = view.unshut(&section_key("Projects"));
    let count = view.workspace.projects.len();
    rsx! {
        div { class: "group",
            {section_head(view.state, "Projects", count, open, None, false, rsx! {})}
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
    let searching = !view.text.is_empty();
    let whole = view.hit(&[&project.name]);
    let components: Vec<&(String, String)> = project.components.iter().filter(|(name, what)| whole || view.hit(&[name, what])).collect();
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
            {ws_row(view, &format!("{key}-row"), 1, Some((key.clone(), open)), tile("project", "PRJ", "Project"), &project.name, "", None, &status, Some(Page::Hub(page.clone())), "")}
            if open {
                if !searching || whole {
                    {part_view(view, project, "scope", "Scope", &project.root, project.scope.len(), rsx! {
                        for entry in project.scope.iter() {
                            {ws_row(view, &format!("{page}/scope/{entry}"), 3, None, file_icon(if entry.ends_with('/') { "folder" } else { "file" }), "", entry, None, "", None, "cat dir")}
                        }
                    })}
                }
                if !components.is_empty() || (!searching && !project.components.is_empty()) {
                    {part_view(view, project, "architecture", "Architecture", "", project.components.len(), rsx! {
                        for (name, what) in components {
                            {ws_row(view, &format!("{page}/architecture/{name}"), 3, None, tile("project", "CMP", "Component"), name, what, None, "", Some(Page::Hub(format!("{page}/architecture"))), "")}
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
                                {topic_view(view, &page, topic, 3)}
                            }
                        }
                    })}
                }
            }
        }
    }
}

/// A part of a project, Scope, Architecture, or Rules: its row, which opens its page, and, open, what it holds.
fn part_view(view: &HubView, project: &Project, part: &str, title: &str, what: &str, count: usize, body: Element) -> Element {
    let page = format!("project/{}/{part}", project.name);
    let key = ws_key(&page);
    let open = view.open(&key);
    let label = if what.is_empty() { title.to_string() } else { format!("{title} · {what}") };
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row(view, &format!("{key}-row"), 2, Some((key.clone(), open)), file_icon("folder"), "", &label, Some(count), "", Some(Page::Hub(page.clone())), "cat part")}
            if open { {body} }
        }
    }
}
