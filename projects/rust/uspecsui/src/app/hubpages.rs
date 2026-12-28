//! The pages of a specifications hub: the Library, a kind of it, a rule set or a design system, a rule, a component of a design system, a deliverable, a repository, a project, and its scope,
//! its architecture, and its rules, each drawn from the Markdown of its file, its links opening the pages they name.

use super::*;
use ws::{doc_name, Doc, LibraryKind, Project, Rule, RuleSet};

mod markup;
mod owners;
mod projects;
mod repositories;
mod systems;

pub(super) use markup::{hub_plain, hub_text};
use markup::*;
pub(super) use owners::*;
use projects::*;
use repositories::*;
use systems::*;

/// The file of a page of the specifications hub, from its root, and the line it starts at.
pub(super) fn hub_file(workspace: &Workspace, key: &str) -> Option<(String, usize)> {
    Some(match workspace.place(key)? {
        ws::Place::Library(library) => (library.index.as_ref().map_or_else(|| library.folder.clone(), |index| index.path.clone()), 1),
        ws::Place::Kind(kind) => (format!("{}/{}", workspace.library.as_ref()?.folder, kind.folder), 1),
        ws::Place::Set(_, set) => (set.index.as_ref().map_or_else(|| set.folder.clone(), |index| index.path.clone()), 1),
        ws::Place::Rule(_, rule) | ws::Place::ProjectRule(_, rule) => (rule.path.clone(), rule.line),
        ws::Place::DesignComponent(_, component) => (component.doc.path.clone(), 1),
        ws::Place::Deliverable(doc) => (doc.path.clone(), 1),
        // What it says is of the hub, no file of its own
        ws::Place::Repository(_) => return None,
        ws::Place::Project(project) => (project.doc.path.clone(), 1),
        ws::Place::Part(project, part) => {
            let line = match part {
                "scope" => project.doc.section("Scope").map_or(1, |section| section.line),
                "architecture" => project.doc.section("Components").map_or(1, |section| section.line),
                _ => 1,
            };
            (project.doc.path.clone(), line)
        }
        ws::Place::Component(_, component) => (component.path.clone(), component.line),
        ws::Place::Dir(project, path) | ws::Place::File(project, path) => (format!("{}{path}", project.root.trim_start_matches("./")), 1),
    })
}

/// What a tab of a page of the specifications hub names: its mark, its label, and its title.
pub(super) fn hub_label(hub: &Hub, key: &str) -> (Element, String, String) {
    let Some(workspace) = hub.workspace.as_ref() else { return (rsx! {}, key.to_string(), String::new()) };
    match workspace.place(key) {
        Some(ws::Place::Library(_)) => (folder_mark(), "Library".to_string(), "The Library of the hub".to_string()),
        Some(ws::Place::Kind(kind)) => (folder_mark(), kind.title.clone(), format!("{}, of the Library", kind.title)),
        Some(ws::Place::Set(kind, set)) => (set_tile(kind), format!("{}/{}", kind.folder, set.name), format!("{}, of the Library", set.name)),
        Some(ws::Place::Rule(set, rule)) => (rule_tile(rule), format!("{}/{}", set.name, rule.id), format!("{} {}", rule.id, rule.name)),
        Some(ws::Place::DesignComponent(set, component)) => (component_tile(), format!("{}/{}", set.name, component.name), component.title.clone()),
        Some(ws::Place::Deliverable(doc)) => (tile("work", "DLV", "Deliverable"), doc_name(doc).to_string(), doc.description.clone()),
        Some(ws::Place::Repository(repository)) => (repository_mark(), repository.name.clone(), repository.url.clone().unwrap_or_default()),
        Some(ws::Place::Project(project)) => (tile("project", "PRJ", "Project"), project.name.clone(), project.doc.description.clone()),
        Some(ws::Place::Part(project, part)) => (tile("project", "PRJ", "Project"), format!("{}: {}", project.name, part_title(part)), String::new()),
        Some(ws::Place::ProjectRule(project, rule)) => (rule_tile(rule), format!("{}/{}", project.name, rule.id), format!("{} {}", rule.id, rule.name)),
        Some(ws::Place::Component(project, component)) => {
            let (code, words) = if component.subsystem { ("SUB", "Subsystem") } else { ("CMP", "Component") };
            (tile("project", code, words), format!("{}: {}", project.name, component.name), component.what.clone())
        }
        Some(ws::Place::Dir(project, path)) => (folder_mark(), format!("{}: {path}/", project.name), format!("{}{path}/", project.root)),
        Some(ws::Place::File(project, path)) => {
            let name = path.rsplit('/').next().unwrap_or(&path).to_string();
            (rsx! { span { class: "fi", {icon("file")} } }, format!("{}: {name}", project.name), format!("{}{path}", project.root))
        }
        None => (rsx! {}, key.to_string(), String::new()),
    }
}

fn folder_mark() -> Element {
    rsx! {
        span { class: "fi product", {icon("folder")} }
    }
}

fn set_tile(kind: &LibraryKind) -> Element {
    if kind.folder == "design-systems" { tile("product", "DS", "Design system") } else { tile("code", "RS", "Rule set") }
}

fn rule_tile(rule: &Rule) -> Element {
    let code = rule_code(&rule.id);
    tile("code", &code, rule_words(&code))
}

fn part_title(part: &str) -> &'static str {
    match part {
        "scope" => "Scope",
        "architecture" => "Architecture",
        _ => "Rules",
    }
}

/// The breadcrumbs of a page of the specifications hub: the hub, its section, and what holds it.
pub(super) fn hub_crumbs(hub: &Hub, state: State, key: &str) -> Element {
    let Some(workspace) = hub.workspace.as_ref() else { return rsx! {} };
    let library = || ("Library".to_string(), Some(Page::Hub("library".to_string())));
    // Projects, then the repository of a project, a link to its page, over all that is in it
    let projects = || ("Projects".to_string(), None);
    let repository_of = |project: &Project| (workspace.repository_name(project), Some(Page::Hub(format!("{}{}", ws::REPOSITORY, project.repository))));
    let mut parts: Vec<(String, Option<Page>)> = vec![(workspace.name.clone(), None)];
    if let Some(id) = key.strip_prefix("library/origins/") {
        parts.extend([library(), ("Origins".to_string(), None), (id.to_string(), None)]);
    }
    match workspace.place(key) {
        Some(ws::Place::Library(_)) => parts.push(library()),
        Some(ws::Place::Kind(kind)) => parts.extend([library(), (kind.title.clone(), None)]),
        Some(ws::Place::Set(kind, set)) => {
            parts.extend([library(), (kind.title.clone(), Some(Page::Hub(format!("library/{}", kind.folder)))), (set.name.clone(), None)]);
        }
        Some(ws::Place::Rule(set, rule)) => {
            let kind = key.split('/').nth(1).unwrap_or_default();
            let title = workspace.kind(kind).map_or_else(String::new, |kind| kind.title.clone());
            let topic = topic_title(set, rule);
            parts.extend([
                library(),
                (title, Some(Page::Hub(format!("library/{kind}")))),
                (set.name.clone(), Some(Page::Hub(format!("library/{kind}/{}", set.name)))),
                (topic, None),
                (rule.id.clone(), None),
            ]);
        }
        Some(ws::Place::DesignComponent(set, component)) => parts.extend([
            library(),
            ("Design systems".to_string(), Some(Page::Hub("library/design-systems".to_string()))),
            (set.name.clone(), Some(Page::Hub(format!("library/design-systems/{}", set.name)))),
            (component.name.clone(), None),
        ]),
        Some(ws::Place::Deliverable(doc)) => parts.extend([("Deliverables".to_string(), None), (doc_name(doc).to_string(), None)]),
        Some(ws::Place::Repository(repository)) => parts.extend([("Projects".to_string(), None), (repository.name.clone(), None)]),
        Some(ws::Place::Project(project)) => parts.extend([projects(), repository_of(project), (project.name.clone(), None)]),
        Some(ws::Place::Part(project, part)) => parts.extend([
            projects(),
            repository_of(project),
            (project.name.clone(), Some(Page::Hub(format!("project/{}", project.name)))),
            (part_title(part).to_string(), None),
        ]),
        Some(ws::Place::ProjectRule(project, rule)) => parts.extend([
            projects(),
            repository_of(project),
            (project.name.clone(), Some(Page::Hub(format!("project/{}", project.name)))),
            ("Rules".to_string(), Some(Page::Hub(format!("project/{}/rules", project.name)))),
            (rule.id.clone(), None),
        ]),
        Some(ws::Place::Component(project, component)) => {
            parts.extend([
                projects(),
                repository_of(project),
                (project.name.clone(), Some(Page::Hub(format!("project/{}", project.name)))),
                ("Architecture".to_string(), Some(Page::Hub(format!("project/{}/architecture", project.name)))),
            ]);
            // Each subsystem over it, a link, then the component
            for over in hubtree::chain(&project.components, &component.name) {
                let page = (over.name != component.name).then(|| Page::Hub(format!("project/{}/architecture/{}", project.name, over.name)));
                parts.push((over.name.clone(), page));
            }
        }
        Some(ws::Place::Dir(project, path)) | Some(ws::Place::File(project, path)) => {
            let dir = matches!(workspace.place(key), Some(ws::Place::Dir(..)));
            parts.extend([projects(), repository_of(project), (project.name.clone(), Some(Page::Hub(format!("project/{}", project.name))))]);
            // Architecture and the components over it, each a link, then its folders, plain text, as a folder has no page; the tree
            // shows it
            parts.extend(hubtree::entry_crumbs(project, &path, dir).into_iter().map(|(label, page)| (label, page.map(Page::Hub))));
        }
        None => {}
    }
    let last = parts.len() - 1;
    rsx! {
        div { class: "sh-crumbs",
            for (at, (label, target)) in parts.into_iter().enumerate() {
                if at > 0 { span { class: "sep", {icon("twisty")} } }
                if at == last || target.is_none() {
                    span { class: if at == last { "cur" } else { "" }, "{label}" }
                } else if let Some(target) = target {
                    a { class: "crumb", onclick: move |event| state.click(&event, target.clone()), "{label}" }
                }
            }
        }
    }
}

fn topic_title(set: &RuleSet, rule: &Rule) -> String {
    set.topics.iter().find(|topic| topic.path == rule.path).map_or_else(String::new, |topic| topic.title.clone())
}

/// What draws a page of the specifications hub: the hub, for the links to its products, the specifications hub, and the state.
#[derive(Clone, Copy)]
struct Draw<'a> {
    hub: &'a Hub,
    workspace: &'a Workspace,
    state: State,
    /// The pages that the nodes of the diagrams open, by their names; none but in the flows of a project or of a subsystem.
    nodes: Option<&'a NodePages>,
}

/// The page of the specifications hub that a key names.
pub(super) fn hub_page(hub: &Hub, state: State, key: &str) -> Element {
    let Some(workspace) = hub.workspace.as_ref().filter(|workspace| workspace.place(key).is_some()) else {
        // A component of a design system of the Library that the hub does not place shows as the item of the product that takes it
        if let Some((model, index)) = taken_component(hub, key) {
            return item_page(model, state, index);
        }
        return match hub.workspace {
            Some(_) => rsx! { p { class: "status", "{key} is not in the specifications hub." } },
            None => rsx! { p { class: "status", "This folder is in no specifications hub." } },
        };
    };
    let draw = Draw { hub, workspace, state, nodes: None };
    match workspace.place(key) {
        Some(ws::Place::Library(library)) => library_page(&draw, key, library),
        Some(ws::Place::Kind(kind)) => kind_page(&draw, kind),
        Some(ws::Place::Set(kind, set)) => set_page(&draw, key, kind, set),
        Some(ws::Place::Rule(set, rule)) => rule_page(&draw, key, &format!("{}, {}", set.name, topic_title(set, rule)), rule),
        Some(ws::Place::ProjectRule(project, rule)) => rule_page(&draw, key, &project.name, rule),
        Some(ws::Place::DesignComponent(set, component)) => design_component_page(&draw, key, set, component),
        Some(ws::Place::Deliverable(doc)) => doc_page(&draw, key, doc, tile("work", "DLV", "Deliverable"), "Deliverable", provided(&draw, doc_name(doc))),
        Some(ws::Place::Repository(repository)) => repository_page(&draw, key, repository),
        Some(ws::Place::Project(project)) => project_page(&draw, key, project),
        Some(ws::Place::Part(project, part)) => part_page(&draw, key, project, part),
        Some(ws::Place::Component(project, component)) => match &component.doc {
            Some(doc) => subsystem_page(&draw, key, project, component, doc),
            None => component_page(state, workspace, project, component),
        },
        // A folder has no page; a key of one, of a tab left by an older build or of `--open`, shows the Scope of its project, the
        // folder open in the tree
        Some(ws::Place::Dir(project, _)) => part_page(&draw, &format!("project/{}/scope", project.name), project, "scope"),
        Some(ws::Place::File(project, path)) => rsx! { FilePage { key: "{key}", project: project.name.clone(), path } },
        None => rsx! { p { class: "status", "{key} is not in the specifications hub." } },
    }
}

/// The component that a key of a component of a design system of the Library names, `library/design-systems/<system>/<Name>`, in the
/// first product that takes the design system: the product and the index of the component in it.
pub(super) fn taken_component<'a>(hub: &'a Hub, key: &str) -> Option<(&'a Model, usize)> {
    let (system, name) = key.strip_prefix("library/design-systems/")?.split_once('/')?;
    hub.products.iter().find_map(|model| {
        let at = model.items.iter().position(|item| {
            item.kind == Kind::Component && item.id == name && matches!(&item.container, Container::Design(of) if of == system)
        })?;
        Some((model.as_ref(), at))
    })
}

/// The head of a page: its kind, where it is, and its file; its ID and its name, and its status.
#[allow(clippy::too_many_arguments)]
fn head(kind: Element, words: &str, place: &str, file: &str, id: &str, name: &str, status: &str, star: Element) -> Element {
    let tone = tone(status);
    rsx! {
        div { class: "sh-head",
            div { class: "kindline",
                {kind}
                span { "{words}" }
                if !place.is_empty() { span { "·" } span { "{place}" } }
                span { class: "file", "{file}" }
            }
            h1 {
                if !id.is_empty() { span { class: "id", "{id}" } }
                if !name.is_empty() { span { "{name}" } }
                if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } }
                {star}
            }
        }
    }
}

/// The star of a page of the specifications hub, in its head.
fn page_star(draw: &Draw, key: &str) -> Element {
    let starred = draw.state.is_starred(&Star::Hub(key.to_string()));
    let name = match draw.workspace.place(key) {
        Some(ws::Place::Repository(repository)) => &repository.name,
        _ => key.rsplit(['/', '#']).next().unwrap_or(key),
    };
    star_button(draw.state, Star::Hub(key.to_string()), name, starred)
}

fn fields(draw: &Draw, from: &str, fields: &[(String, String)]) -> Element {
    fields_with_own(draw, from, fields, None)
}

/// The fields of a file, an owner a link to their page, and, of a project, its repository, the URL of its root, and the owners of its parts.
fn fields_with_own(draw: &Draw, from: &str, fields: &[(String, String)], project: Option<&Project>) -> Element {
    let shown: Vec<&(String, String)> = fields.iter().filter(|(key, _)| key != "status").collect();
    if shown.is_empty() {
        return rsx! {};
    }
    rsx! {
        dl { class: "sh-fields",
            for (key, value) in shown {
                dt { key: "{key}-term", if key == "url" { "URL" } else { "{spell_key(key)}" } }
                dd {
                    match (key.as_str(), project) {
                        ("owner", _) => owner_link(draw.state, draw.workspace, value),
                        ("repository", Some(project)) => repository_link(draw.state, project, value),
                        ("url", Some(_)) => url_link(value),
                        ("part_owners", Some(project)) => part_owners_list(draw, project),
                        _ => rsx! { span { {text(draw, from, value)} } },
                    }
                }
            }
        }
    }
}

fn library_page(draw: &Draw, key: &str, library: &ws::Library) -> Element {
    let (file, description, intro) = match &library.index {
        Some(index) => (index.path.clone(), index.description.clone(), index.intro.clone()),
        None => (library.folder.clone(), String::new(), Vec::new()),
    };
    let sections: Vec<Section> = library
        .kinds
        .iter()
        .map(|kind| {
            let shown: Vec<&RuleSet> = kind.sets.iter().collect();
            Section::plain(format!("sec-{}", kind.folder), kind.title.clone(), kind.sets.iter().filter(|set| !set.empty).count(), sets_list(draw, kind, &shown))
        })
        .collect();
    rsx! {
        article {
            {head(folder_mark(), "Library", "", &file, "", "Library", "", page_star(draw, key))}
            if !description.is_empty() { p { class: "sh-desc", {text(draw, &file, &description)} } }
            {markdown(draw, &file, &intro)}
            {sections_view(draw.state, key, sections)}
        }
    }
}

/// The rule sets or the design systems of a kind, each a link to its page, with what it is and how many rules it has.
fn sets_list(draw: &Draw, kind: &LibraryKind, sets: &[&RuleSet]) -> Element {
    let state = draw.state;
    let all = ws::LIBRARY_KINDS.iter().find(|(folder, ..)| *folder == kind.folder).map_or("", |(.., all)| *all);
    rsx! {
        ul { class: "plain",
            for set in sets.iter() {
                {
                    let page = Page::Hub(format!("library/{}/{}", kind.folder, set.name));
                    let what = if set.empty {
                        format!("empty, holds for {all} once its first rule makes it")
                    } else {
                        let rules = set.rules().count();
                        let description = set.index.as_ref().map(|index| index.description.clone()).unwrap_or_default();
                        if kind.folder == "design-systems" { description } else { format!("{rules} rule{}: {description}", if rules == 1 { "" } else { "s" }) }
                    };
                    let name = set.name.clone();
                    let from = set.index.as_ref().map_or_else(|| set.folder.clone(), |index| index.path.clone());
                    rsx! {
                        li { key: "{name}",
                            {set_tile(kind)}
                            " "
                            a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{name}" }
                            span { class: "muted", " ", {text(draw, &from, &what)} }
                        }
                    }
                }
            }
        }
    }
}

fn kind_page(draw: &Draw, kind: &LibraryKind) -> Element {
    let folder = format!("{}/{}", draw.workspace.library.as_ref().map_or("", |library| library.folder.as_str()), kind.folder);
    let sets: Vec<&RuleSet> = kind.sets.iter().collect();
    rsx! {
        article {
            {head(folder_mark(), "Kind of the Library", "Library", &folder, "", &kind.title, "", rsx! {})}
            {sets_list(draw, kind, &sets)}
        }
    }
}

/// What takes a rule set or a design system of the Library, and how many: the projects that name a rule set, and, for a default, every
/// product or project of its kind; the products whose design lists a design system.
fn taken_by(draw: &Draw, kind: &LibraryKind, set: &RuleSet) -> (usize, Element) {
    let state = draw.state;
    let field = match kind.folder.as_str() {
        "code-rules" => "code_rule_sets",
        "project-spec-rules" => "project_spec_rule_sets",
        _ => "",
    };
    let projects: Vec<String> =
        draw.workspace.projects.iter().filter(|project| set.name == "default" || (!field.is_empty() && project.doc.names(field).contains(&set.name))).map(|project| project.name.clone()).collect();
    let products = kind.folder == "product-spec-rules" || kind.folder == "design-systems";
    // A design system of the Library is taken by the products that list it in `- ds:` of their design
    let models: Vec<&Arc<Model>> =
        draw.hub.products.iter().filter(|model| kind.folder != "design-systems" || model.design_system(&set.name).is_some_and(|system| system.of == DesignOf::System { library: true })).collect();
    let count = if products { models.len() } else { projects.len() };
    let list = rsx! {
        ul { class: "plain",
            if products {
                for model in models {
                    {
                        let name = name_of(model);
                        let title = product_title(model);
                        rsx! {
                            li { key: "{name}",
                                span { class: "sh-kind product", "PRD" }
                                " "
                                a { class: "chip", onclick: move |event| state.click(&event, Page::Product(name.clone())), "{title}" }
                            }
                        }
                    }
                }
            }
            if !products {
                for name in projects {
                    {
                        let page = Page::Hub(format!("project/{name}"));
                        rsx! {
                            li { key: "{name}",
                                span { class: "sh-kind project", "PRJ" }
                                " "
                                a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{name}" }
                            }
                        }
                    }
                }
            }
        }
    };
    (count, list)
}

fn set_page(draw: &Draw, key: &str, kind: &LibraryKind, set: &RuleSet) -> Element {
    let words = if kind.folder == "design-systems" { "Design system".to_string() } else { kind.title.trim_end_matches('s').to_string() };
    if set.empty {
        let all = ws::LIBRARY_KINDS.iter().find(|(folder, ..)| *folder == kind.folder).map_or("", |(.., all)| *all);
        let code = match kind.folder.as_str() {
            "product-spec-rules" => "PSR",
            "project-spec-rules" => "PJSR",
            _ => "CR",
        };
        let folder = set.folder.clone();
        return rsx! {
            article {
                {head(set_tile(kind), &words, "Library", &format!("{folder}/, not yet"), &set.name, "empty", "", rsx! {})}
                p { class: "sh-desc", "The rule set default of its kind, which holds for {all} with nothing named; it has no rule yet." }
                p { class: "sh-desc", "Its first rule makes it: a file of a topic, " code { "{folder}/<topic>.md" } ", titled " code { "# <topic>" } ", then " code { "## Rules" } " and " code { "### {code}-1: <name>" } "." }
            }
        };
    }
    let (file, description, index_fields, index_sections) = match &set.index {
        Some(index) => (index.path.clone(), index.description.clone(), index.fields.clone(), index.sections.clone()),
        None => (set.folder.clone(), String::new(), Vec::new(), Vec::new()),
    };
    let status = index_fields.iter().find(|(name, _)| name == "status").map(|(_, value)| value.clone()).unwrap_or_default();
    let mut sections: Vec<Section> = Vec::new();
    for topic in &set.topics {
        sections.push(Section::plain(format!("sec-{}", doc_slug(&topic.path)), topic.title.clone(), topic.rules.len(), rules_list(draw, key, &topic.rules)));
    }
    // A design system shows its index, its sections but its table of rules
    if set.topics.is_empty() {
        for section in index_sections.iter().filter(|section| section.title != "Rules") {
            sections.push(Section::plain(format!("sec-{}", md_slug(&section.title)), section.title.clone(), 0, markdown(draw, &file, &section.lines)).uncounted());
        }
    }
    let (taken, takers) = taken_by(draw, kind, set);
    sections.push(Section::plain("sec-taken-by", "Taken by", taken, takers));
    // A design system shows its components, drawn as the products that take it draw them
    if kind.folder == "design-systems" {
        sections.push(components_section(key, draw.hub, CardsOf::Library { set: set.name.clone() }));
    }
    rsx! {
        article {
            {head(set_tile(kind), &words, "Library", &file, &set.name, "", &status, page_star(draw, key))}
            if !description.is_empty() { p { class: "sh-desc", {text(draw, &file, &description)} } }
            {fields(draw, &file, &index_fields)}
            {sections_view(draw.state, key, sections)}
        }
    }
}

fn doc_slug(path: &str) -> String {
    md_slug(path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md"))
}

fn md_slug(text: &str) -> String {
    text.to_lowercase().chars().map(|char| if char.is_alphanumeric() { char } else { '-' }).collect()
}

/// Rules, each a row: its tile, its ID, its name, and its status, a click opening its page, by the key of what holds it.
fn rules_list(draw: &Draw, holder: &str, rules: &[Rule]) -> Element {
    let state = draw.state;
    rsx! {
        ul { class: "plain",
            for rule in rules.iter() {
                {
                    let page = Page::Hub(format!("{}#{}", holder.split('#').next().unwrap_or(holder), rule.id));
                    let status = rule.status.clone().unwrap_or_default();
                    let tone = tone(&status);
                    let (id, name) = (rule.id.clone(), rule.name.clone());
                    rsx! {
                        li { key: "{id}",
                            {rule_tile(rule)}
                            " "
                            a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{id}" }
                            " {name} "
                            if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } }
                        }
                    }
                }
            }
        }
    }
}

fn rule_page(draw: &Draw, key: &str, place: &str, rule: &Rule) -> Element {
    let code = rule_code(&rule.id);
    let file = format!("{}:{}", rule.path, rule.line);
    let status = rule.status.clone().unwrap_or_default();
    rsx! {
        article {
            {head(rule_tile(rule), rule_words(&code), place, &file, &rule.id, &rule.name, &status, page_star(draw, key))}
            {markdown(draw, &rule.path, &rule.lines)}
            {fields(draw, &rule.path, &rule.fields)}
        }
    }
}
