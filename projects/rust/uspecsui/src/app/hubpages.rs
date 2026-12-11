//! The pages of a workspace: the Library, a kind of it, a rule set or a design system, a rule, a deliverable, a project, and its scope,
//! its architecture, and its rules, each drawn from the Markdown of its file, its links opening the pages they name.

use super::*;
use uspecs_model::{blocks, Block, ListItem};
use ws::{doc_name, Doc, LibraryKind, Project, Rule, RuleSet};

/// The file of a page of the workspace, from its root, and the line it starts at.
pub(super) fn hub_file(workspace: &Workspace, key: &str) -> Option<(String, usize)> {
    Some(match workspace.place(key)? {
        ws::Place::Library(library) => (library.index.as_ref().map_or_else(|| library.folder.clone(), |index| index.path.clone()), 1),
        ws::Place::Kind(kind) => (format!("{}/{}", workspace.library.as_ref()?.folder, kind.folder), 1),
        ws::Place::Set(_, set) => (set.index.as_ref().map_or_else(|| set.folder.clone(), |index| index.path.clone()), 1),
        ws::Place::Rule(_, rule) | ws::Place::ProjectRule(_, rule) => (rule.path.clone(), rule.line),
        ws::Place::Deliverable(doc) => (doc.path.clone(), 1),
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

/// What a tab of a page of the workspace names: its mark, its label, and its title.
pub(super) fn hub_label(hub: &Hub, key: &str) -> (Element, String, String) {
    let Some(workspace) = hub.workspace.as_ref() else { return (rsx! {}, key.to_string(), String::new()) };
    match workspace.place(key) {
        Some(ws::Place::Library(_)) => (folder_mark(), "Library".to_string(), "The Library of the hub".to_string()),
        Some(ws::Place::Kind(kind)) => (folder_mark(), kind.title.clone(), format!("{}, of the Library", kind.title)),
        Some(ws::Place::Set(kind, set)) => (set_tile(kind), format!("{}/{}", kind.folder, set.name), format!("{}, of the Library", set.name)),
        Some(ws::Place::Rule(set, rule)) => (rule_tile(rule), format!("{}/{}", set.name, rule.id), format!("{} {}", rule.id, rule.name)),
        Some(ws::Place::Deliverable(doc)) => (tile("work", "DLV", "Deliverable"), doc_name(doc).to_string(), doc.description.clone()),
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

/// The breadcrumbs of a page of the workspace: the hub, its section, and what holds it.
pub(super) fn hub_crumbs(hub: &Hub, state: State, key: &str) -> Element {
    let Some(workspace) = hub.workspace.as_ref() else { return rsx! {} };
    let library = || ("Library".to_string(), Some(Page::Hub("library".to_string())));
    let mut parts: Vec<(String, Option<Page>)> = vec![(workspace.name.clone(), None)];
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
        Some(ws::Place::Deliverable(doc)) => parts.extend([("Deliverables".to_string(), None), (doc_name(doc).to_string(), None)]),
        Some(ws::Place::Project(project)) => parts.extend([("Projects".to_string(), None), (project.name.clone(), None)]),
        Some(ws::Place::Part(project, part)) => parts.extend([
            ("Projects".to_string(), None),
            (project.name.clone(), Some(Page::Hub(format!("project/{}", project.name)))),
            (part_title(part).to_string(), None),
        ]),
        Some(ws::Place::ProjectRule(project, rule)) => parts.extend([
            ("Projects".to_string(), None),
            (project.name.clone(), Some(Page::Hub(format!("project/{}", project.name)))),
            ("Rules".to_string(), Some(Page::Hub(format!("project/{}/rules", project.name)))),
            (rule.id.clone(), None),
        ]),
        Some(ws::Place::Component(project, component)) => parts.extend([
            ("Projects".to_string(), None),
            (project.name.clone(), Some(Page::Hub(format!("project/{}", project.name)))),
            ("Architecture".to_string(), Some(Page::Hub(format!("project/{}/architecture", project.name)))),
            (component.name.clone(), None),
        ]),
        Some(ws::Place::Dir(project, path)) | Some(ws::Place::File(project, path)) => {
            let dir = matches!(workspace.place(key), Some(ws::Place::Dir(..)));
            parts.extend([
                ("Projects".to_string(), None),
                (project.name.clone(), Some(Page::Hub(format!("project/{}", project.name)))),
                ("Scope".to_string(), Some(Page::Hub(format!("project/{}/scope", project.name)))),
            ]);
            // Each folder over it, a crumb of plain text, as a folder has no page; the tree shows it
            let names: Vec<&str> = path.split('/').collect();
            for at in 0..names.len() {
                let last = at + 1 == names.len();
                let label = if !last || dir { format!("{}/", names[at]) } else { names[at].to_string() };
                parts.push((label, None));
            }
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

/// What draws a page of the workspace: the hub, for the links to its products, the workspace, and the state.
struct Draw<'a> {
    hub: &'a Hub,
    workspace: &'a Workspace,
    state: State,
}

/// The page of the workspace that a key names.
pub(super) fn hub_page(hub: &Hub, state: State, key: &str) -> Element {
    let Some(workspace) = hub.workspace.as_ref() else {
        return rsx! { p { class: "status", "This folder is no workspace." } };
    };
    let draw = Draw { hub, workspace, state };
    match workspace.place(key) {
        Some(ws::Place::Library(library)) => library_page(&draw, key, library),
        Some(ws::Place::Kind(kind)) => kind_page(&draw, kind),
        Some(ws::Place::Set(kind, set)) => set_page(&draw, key, kind, set),
        Some(ws::Place::Rule(set, rule)) => rule_page(&draw, key, &format!("{}, {}", set.name, topic_title(set, rule)), rule),
        Some(ws::Place::ProjectRule(project, rule)) => rule_page(&draw, key, &project.name, rule),
        Some(ws::Place::Deliverable(doc)) => doc_page(&draw, key, doc, tile("work", "DLV", "Deliverable"), "Deliverable", provided(&draw, doc_name(doc))),
        Some(ws::Place::Project(project)) => project_page(&draw, key, project),
        Some(ws::Place::Part(project, part)) => part_page(&draw, key, project, part),
        Some(ws::Place::Component(project, component)) => component_page(state, workspace, project, component),
        // A folder has no page; a key of one, of a tab left by an older build or of `--open`, shows the Scope of its project, the
        // folder open in the tree
        Some(ws::Place::Dir(project, _)) => part_page(&draw, &format!("project/{}/scope", project.name), project, "scope"),
        Some(ws::Place::File(project, path)) => rsx! { FilePage { key: "{key}", project: project.name.clone(), path } },
        None => rsx! { p { class: "status", "{key} is not in the workspace." } },
    }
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

/// The star of a page of the workspace, in its head.
fn page_star(draw: &Draw, key: &str) -> Element {
    let starred = draw.state.is_starred(&Star::Hub(key.to_string()));
    let name = key.rsplit(['/', '#']).next().unwrap_or(key);
    star_button(draw.state, Star::Hub(key.to_string()), name, starred)
}

fn fields(draw: &Draw, from: &str, fields: &[(String, String)]) -> Element {
    let shown: Vec<&(String, String)> = fields.iter().filter(|(key, _)| key != "status").collect();
    if shown.is_empty() {
        return rsx! {};
    }
    rsx! {
        dl { class: "sh-fields",
            for (key, value) in shown {
                dt { key: "{key}-term", "{spell_key(key)}" }
                dd { span { {text(draw, from, value)} } }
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

/// Who takes a rule set: the projects that name it, and, for a default, every product or project of its kind.
fn taken_by(draw: &Draw, kind: &LibraryKind, set: &RuleSet) -> Element {
    let state = draw.state;
    let field = match kind.folder.as_str() {
        "code-rules" => "code_rule_sets",
        "project-spec-rules" => "project_spec_rule_sets",
        _ => "",
    };
    let projects: Vec<String> =
        draw.workspace.projects.iter().filter(|project| set.name == "default" || (!field.is_empty() && project.doc.names(field).contains(&set.name))).map(|project| project.name.clone()).collect();
    let products = kind.folder == "product-spec-rules" || kind.folder == "design-systems";
    rsx! {
        ul { class: "plain",
            if products {
                for model in draw.hub.products.iter() {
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
    }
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
            sections.push(Section::plain(format!("sec-{}", md_slug(&section.title)), section.title.clone(), 0, markdown(draw, &file, &section.lines)));
        }
    }
    sections.push(Section::plain("sec-taken-by", "Taken by", 0, taken_by(draw, kind, set)));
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

/// A file of the workspace whole: its head, its description, its fields, and a section per `##`.
/// A channel that a deliverable provides, and its page, if the product has it.
type Provided = (String, Option<Page>);

/// The channels that a deliverable provides, by product, as the `deliverables.md` of each names them, each a link to its page.
fn provided(draw: &Draw, deliverable: &str) -> Option<Element> {
    let state = draw.state;
    let rows: Vec<(String, Vec<Provided>)> = draw
        .hub
        .delivered
        .iter()
        .filter(|one| one.deliverable == deliverable && !one.channels.is_empty())
        .map(|one| {
            let model = draw.hub.product(&one.product);
            let channels = one
                .channels
                .iter()
                .map(|channel| {
                    let page = model.filter(|model| model.by_qid.contains_key(channel)).map(|_| Page::Item(format!("{}:{channel}", one.product)));
                    (channel.clone(), page)
                })
                .collect();
            (one.product.clone(), channels)
        })
        .collect();
    if rows.is_empty() {
        return None;
    }
    Some(rsx! {
        dl { class: "sh-fields",
            dt { "Channels" }
            dd {
                for (at, (product, channels)) in rows.into_iter().enumerate() {
                    if at > 0 { span { "; " } }
                    span { class: "nm", "{product}: " }
                    for (n, (channel, page)) in channels.into_iter().enumerate() {
                        if n > 0 { span { ", " } }
                        if let Some(page) = page {
                            a { class: "sh-ref", onclick: move |event| state.click(&event, page.clone()), "{channel}" }
                        } else {
                            span { "{channel}" }
                        }
                    }
                }
            }
        }
    })
}

fn doc_page(draw: &Draw, key: &str, doc: &Doc, kind: Element, words: &str, more: Option<Element>) -> Element {
    let status = doc.field("status").unwrap_or_default().to_string();
    let sections: Vec<Section> = doc
        .sections
        .iter()
        .map(|section| Section::plain(format!("sec-{}", md_slug(&section.title)), section.title.clone(), count_of(&section.lines), markdown(draw, &doc.path, &section.lines)))
        .collect();
    rsx! {
        article {
            {head(kind, words, "", &doc.path, doc_name(doc), "", &status, page_star(draw, key))}
            if !doc.description.is_empty() { p { class: "sh-desc", {text(draw, &doc.path, &doc.description)} } }
            {fields(draw, &doc.path, &doc.fields)}
            if let Some(more) = more { {more} }
            {markdown(draw, &doc.path, &doc.intro)}
            {sections_view(draw.state, key, sections)}
        }
    }
}

/// The count of a section: its entries, the bullets at its left.
fn count_of(lines: &[String]) -> usize {
    lines.iter().filter(|line| line.starts_with("- ") || line.starts_with("* ")).count()
}

fn project_page(draw: &Draw, key: &str, project: &Project) -> Element {
    let doc = &project.doc;
    let status = doc.field("status").unwrap_or_default().to_string();
    // In the order of the tree: Architecture, its components, subsystems, and flows, first; then Scope; then the rest of the file, as it
    // has them; then Rules; the file itself keeps `## Scope` first
    let rank = |title: &str| match title {
        "Components" | "Subsystems" | "Flows" => 0,
        "Scope" => 1,
        _ => 2,
    };
    let mut ordered: Vec<&ws::Section> = doc.sections.iter().collect();
    ordered.sort_by_key(|section| rank(&section.title));
    let mut sections: Vec<Section> = ordered
        .into_iter()
        .map(|section| Section::plain(format!("sec-{}", md_slug(&section.title)), section.title.clone(), count_of(&section.lines), markdown(draw, &doc.path, &section.lines)))
        .collect();
    sections.push(Section::plain("sec-rules", "Rules", project.rules().count(), project_rules(draw, project)));
    rsx! {
        article {
            {head(tile("project", "PRJ", "Project"), "Project", "", &doc.path, &project.name, "", &status, page_star(draw, key))}
            if !doc.description.is_empty() { p { class: "sh-desc", {text(draw, &doc.path, &doc.description)} } }
            {fields(draw, &doc.path, &[doc.fields.clone(), built_fields(&draw.workspace.deliverables, &doc.path)].concat())}
            {sections_view(draw.state, key, sections)}
        }
    }
}

/// The rules of a project: the rule sets it takes from the Library, each a link to its page, then its own.
fn project_rules(draw: &Draw, project: &Project) -> Element {
    let state = draw.state;
    let mut taken: Vec<(String, usize, bool)> = Vec::new();
    for (kind, field) in [("project-spec-rules", "project_spec_rule_sets"), ("code-rules", "code_rule_sets")] {
        for set in draw.workspace.taken(kind, &project.doc.names(field)) {
            taken.push((format!("{kind}/{}", set.name), set.rules().count(), set.name == "default"));
        }
    }
    let holder = format!("project/{}", project.name);
    let own: Vec<Rule> = project.rules().cloned().collect();
    rsx! {
        p { class: "sh-desc", "From the Library, each opening its rule set there:" }
        ul { class: "plain",
            for (set, rules, default) in taken {
                {
                    let page = Page::Hub(format!("library/{set}"));
                    let what = format!("{rules} rule{}{}", if rules == 1 { "" } else { "s" }, if default { ", holds for every project" } else { ", named by the project" });
                    rsx! {
                        li { key: "{set}",
                            span { class: "fi", {icon("link")} }
                            " "
                            a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{set}" }
                            span { class: "muted", " {what}" }
                        }
                    }
                }
            }
        }
        if own.is_empty() {
            p { class: "sh-desc", "No rules of its own." }
        } else {
            p { class: "sh-desc", "Its own:" }
            {rules_list(draw, &holder, &own)}
        }
    }
}

fn part_page(draw: &Draw, key: &str, project: &Project, part: &str) -> Element {
    let doc = &project.doc;
    let title = part_title(part);
    let titles: &[&str] = match part {
        "scope" => &["Scope"],
        "architecture" => &["Components", "Subsystems", "Flows", "Exposes", "Uses"],
        _ => &[],
    };
    // Components and Subsystems drawn from the model, a line each, the rest of the sections as the file writes them
    let sections: Vec<Section> = titles
        .iter()
        .filter_map(|title| doc.section(title))
        .map(|section| {
            let id = format!("sec-{}", md_slug(&section.title));
            match section.title.as_str() {
                "Components" | "Subsystems" if part == "architecture" => {
                    let subsystems = section.title == "Subsystems";
                    let listed: Vec<&ws::Component> = project.components.iter().filter(|component| component.subsystem == subsystems).collect();
                    Section::plain(id, section.title.clone(), listed.len(), components_list(draw, project, &listed))
                }
                _ => Section::plain(id, section.title.clone(), count_of(&section.lines), markdown(draw, &doc.path, &section.lines)),
            }
        })
        .collect();
    let mut sections = sections;
    if part == "rules" {
        sections.push(Section::plain("sec-rules", "Rules", project.rules().count(), project_rules(draw, project)));
    }
    let file = format!("{}:{}", doc.path, hub_file(draw.workspace, key).map_or(1, |(_, line)| line));
    let root = if project.root.is_empty() { "./".to_string() } else { project.root.clone() };
    rsx! {
        article {
            {head(tile("project", "PRJ", "Project"), "Project", title, &file, &project.name, title, "", rsx! {})}
            // Scope: its root and its patterns, which say what it takes; its folders and files are in the tree
            if part == "scope" {
                p { class: "sh-desc", "Under its root, " code { "{root}" } ", what its patterns take, as a " code { ".gitignore" } " reads them; the tree shows its folders and files." }
            }
            {sections_view(draw.state, key, sections)}
        }
    }
}

/// The components or the subsystems of a project, a line each: its tile, its name, a link to its page, each of its paths a chip, a
/// file opening its page and a folder opening in the tree, then what it does, its code drawn.
fn components_list(draw: &Draw, project: &Project, listed: &[&ws::Component]) -> Element {
    let state = draw.state;
    let workspace = draw.workspace;
    rsx! {
        ul { class: "plain sh-components",
            for component in listed.iter() {
                {
                    let owner = format!("project/{}/architecture/{}", project.name, component.name);
                    let page = Page::Hub(owner.clone());
                    let (code, words) = if component.subsystem { ("SUB", "Subsystem") } else { ("CMP", "Component") };
                    let name = component.name.clone();
                    let paths: Vec<(String, bool)> = component
                        .paths
                        .iter()
                        .map(|path| {
                            let path = path.trim_start_matches("./");
                            let dir = path.ends_with('/') || files::full_path(workspace, project, path).is_dir();
                            (path.trim_end_matches('/').to_string(), dir)
                        })
                        .collect();
                    rsx! {
                        li { key: "{name}",
                            span { class: "sh-kind project", title: "{words}", "{code}" }
                            " "
                            a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{name}" }
                            for (path, dir) in paths.iter() {
                                span { key: "{path}", class: "sh-cpath", " " {files::entry_link(state, &project.name, path, *dir, path, &owner)} }
                            }
                            if !component.what.is_empty() {
                                span { class: "what", ": " {text(draw, &component.path, &component.what)} }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Lines of Markdown, as blocks: paragraphs, lists, tables, code, and quotes, each text with its links.
fn markdown(draw: &Draw, from: &str, lines: &[String]) -> Element {
    if lines.is_empty() {
        return rsx! {};
    }
    let found = blocks(lines);
    rsx! {
        div { class: "sh-body",
            for (position, block) in found.iter().enumerate() {
                {block_of(draw, from, position, block)}
            }
        }
    }
}

fn block_of(draw: &Draw, from: &str, position: usize, block: &Block) -> Element {
    match block {
        Block::Paragraph(line) => rsx! {
            p { key: "{position}", class: "sh-desc", {text(draw, from, line)} }
        },
        Block::List { ordered, items } => {
            let shown: Vec<Element> = items.iter().enumerate().map(|(at, item)| entry_of(draw, from, at, item)).collect();
            if *ordered {
                rsx! { ol { key: "{position}", class: "bullets", {shown.into_iter()} } }
            } else {
                rsx! { ul { key: "{position}", class: "bullets", {shown.into_iter()} } }
            }
        }
        Block::Table { head, rows } => rsx! {
            div { key: "{position}", class: "sh-body-table",
                table { class: "sh-links",
                    if !head.is_empty() {
                        thead {
                            tr {
                                for (at, cell) in head.iter().enumerate() {
                                    th { key: "{at}", {text(draw, from, cell)} }
                                }
                            }
                        }
                    }
                    tbody {
                        for (row_at, row) in rows.iter().enumerate() {
                            tr { key: "{row_at}",
                                for (at, cell) in row.iter().enumerate() {
                                    td { key: "{at}", {text(draw, from, cell)} }
                                }
                            }
                        }
                    }
                }
            }
        },
        Block::Code { info, lines } => {
            let code = lines.join("\n");
            rsx! {
                pre { key: "{position}", class: "sh-code", "data-info": "{info}", code { "{code}" } }
            }
        }
        Block::Quote(inner) => rsx! {
            blockquote { key: "{position}",
                for (at, block) in inner.iter().enumerate() {
                    {block_of(draw, from, at, block)}
                }
            }
        },
    }
}

fn entry_of(draw: &Draw, from: &str, at: usize, item: &ListItem) -> Element {
    rsx! {
        li { key: "{at}",
            {text(draw, from, &item.text)}
            for (position, block) in item.children.iter().enumerate() {
                {block_of(draw, from, position, block)}
            }
        }
    }
}

/// A piece of a text: plain, code, or a link, its label and its target.
#[derive(Debug, PartialEq)]
enum Piece {
    Plain(String),
    Code(String),
    Link(String, String),
}

/// The pieces of a line of Markdown: code in backticks, and links, `[label](target)`.
fn pieces(line: &str) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut plain = String::new();
    let mut rest = line;
    while let Some(char) = rest.chars().next() {
        if char == '`'
            && let Some(end) = rest[1..].find('`')
        {
            if !plain.is_empty() {
                found.push(Piece::Plain(std::mem::take(&mut plain)));
            }
            found.push(Piece::Code(rest[1..1 + end].to_string()));
            rest = &rest[end + 2..];
            continue;
        }
        if char == '['
            && let Some(close) = rest.find("](")
            && let Some(end) = rest[close..].find(')')
        {
            let label = &rest[1..close];
            if !label.contains('[') {
                if !plain.is_empty() {
                    found.push(Piece::Plain(std::mem::take(&mut plain)));
                }
                found.push(Piece::Link(label.to_string(), rest[close + 2..close + end].to_string()));
                rest = &rest[close + end + 1..];
                continue;
            }
        }
        plain.push(char);
        rest = &rest[char.len_utf8()..];
    }
    if !plain.is_empty() {
        found.push(Piece::Plain(plain));
    }
    found
}

/// The fields that the deliverables give the page of a project: those built from it, Deliverables, and those it builds and releases, Builds, by `built_by`, each linked.
fn built_fields(deliverables: &[Doc], path: &str) -> Vec<(String, String)> {
    let names = |field: &str| -> String {
        let links: Vec<String> = deliverables
            .iter()
            .filter(|doc| {
                let value = doc.field(field).unwrap_or_default();
                pieces(value).iter().any(|piece| matches!(piece, Piece::Link(_, target) if resolve(&doc.path, target.split('#').next().unwrap_or_default()) == path))
            })
            .map(|doc| format!("[{}]({})", doc_name(doc), relative(path, &doc.path)))
            .collect();
        links.join(", ")
    };
    [("deliverables", "built_from"), ("builds", "built_by")]
        .into_iter()
        .map(|(key, field)| (key.to_string(), names(field)))
        .filter(|(_, value)| !value.is_empty())
        .collect()
}

/// The link from a file of the workspace to another, both from its root.
fn relative(from: &str, to: &str) -> String {
    let mut from: Vec<&str> = from.split('/').collect();
    from.pop();
    let to: Vec<&str> = to.split('/').collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<&str> = vec![".."; from.len() - common];
    parts.extend(&to[common..]);
    parts.join("/")
}

/// A path from the root of the workspace, with `..` and `.` resolved, for a link of a file.
fn resolve(from: &str, target: &str) -> String {
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// The page that a file of the workspace is, if any: the Library, a rule set by its index or a topic of it, a deliverable, a project,
/// or a product by its index.
fn page_of_file(draw: &Draw, path: &str) -> Option<Page> {
    let workspace = draw.workspace;
    if let Some(library) = &workspace.library
        && let Some(rest) = path.strip_prefix(&format!("{}/", library.folder))
    {
        let parts: Vec<&str> = rest.split('/').collect();
        return match parts.as_slice() {
            ["_index.md"] => Some(Page::Hub("library".to_string())),
            [kind, set, ..] => Some(Page::Hub(format!("library/{kind}/{set}"))),
            [kind] => Some(Page::Hub(format!("library/{kind}"))),
            _ => None,
        };
    }
    if let Some(doc) = workspace.deliverables.iter().find(|doc| doc.path == path) {
        return Some(Page::Hub(format!("deliverable/{}", doc_name(doc))));
    }
    if let Some(project) = workspace.projects.iter().find(|project| project.doc.path == path) {
        return Some(Page::Hub(format!("project/{}", project.name)));
    }
    let full = workspace.root.join(path);
    draw.hub.products.iter().find(|model| full.starts_with(&model.root)).map(|model| Page::Product(name_of(model)))
}

/// A line of text, its code in code, and its links opening the pages they name, a link to the web in the browser of the system.
fn text(draw: &Draw, from: &str, line: &str) -> Element {
    let state = draw.state;
    let shown: Vec<Element> = pieces(line)
        .into_iter()
        .enumerate()
        .map(|(position, piece)| match piece {
            Piece::Plain(plain) => rsx! { span { key: "{position}", "{plain}" } },
            Piece::Code(code) => rsx! { code { key: "{position}", "{code}" } },
            Piece::Link(label, target) if target.starts_with("http://") || target.starts_with("https://") => web_link(position, rsx! { "{label}" }, target),
            Piece::Link(label, target) => {
                let path = resolve(from, target.split('#').next().unwrap_or_default());
                match page_of_file(draw, &path) {
                    Some(page) => rsx! {
                        a { key: "{position}", class: "link", title: "{path}", onclick: move |event| state.click(&event, page.clone()), "{label}" }
                    },
                    None => rsx! { span { key: "{position}", class: "unlinked", title: "{path}", "{label}" } },
                }
            }
        })
        .collect();
    rsx! {
        {shown.into_iter()}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_pieces() {
        assert_eq!(
            pieces("a `b` [c](d.md) e"),
            vec![Piece::Plain("a ".into()), Piece::Code("b".into()), Piece::Plain(" ".into()), Piece::Link("c".into(), "d.md".into()), Piece::Plain(" e".into())]
        );
        assert_eq!(resolve("specs/library/_index.md", "code-rules/default/_index.md"), "specs/library/code-rules/default/_index.md");
        assert_eq!(resolve("specs/deliverables/u.md", "../projects/u/u.md"), "specs/projects/u/u.md");
        assert_eq!(relative("specs/projects/u/u.md", "specs/deliverables/u.md"), "../../deliverables/u.md");
    }
}
