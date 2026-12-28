//! The page of a deliverable, with the channels it provides, and the pages of a project: the project, its rules, and its parts, with
//! its components.

use super::*;

/// A file of the specifications hub whole: its head, its description, its fields, and a section per `##`.
/// A channel that a deliverable provides, and its page, if the product has it.
type Provided = (String, Option<Page>);

/// The channels that a deliverable provides, by product, as the `deliverables.md` of each names them, each a link to its page.
pub(super) fn provided(draw: &Draw, deliverable: &str) -> Option<Element> {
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

pub(super) fn doc_page(draw: &Draw, key: &str, doc: &Doc, kind: Element, words: &str, more: Option<Element>) -> Element {
    let status = doc.field("status").unwrap_or_default().to_string();
    let sections: Vec<Section> = doc
        .sections
        .iter()
        .map(|section| markdown_section(draw, doc, section))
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

/// A section of a Markdown file as it is: its count that of its bullets, none when it lists nothing, as `## Flows`, a diagram, or a
/// paragraph.
fn markdown_section(draw: &Draw, doc: &Doc, section: &ws::Section) -> Section {
    let count = count_of(&section.lines);
    let shown = Section::plain(format!("sec-{}", md_slug(&section.title)), section.title.clone(), count, markdown(draw, &doc.path, &section.lines));
    if count == 0 { shown.uncounted() } else { shown }
}

/// The count of a section: its entries, the bullets at its left.
fn count_of(lines: &[String]) -> usize {
    lines.iter().filter(|line| line.starts_with("- ") || line.starts_with("* ")).count()
}

pub(super) fn project_page(draw: &Draw, key: &str, project: &Project) -> Element {
    let doc = &project.doc;
    let status = doc.field("status").unwrap_or_default().to_string();
    // Its Architecture first, its parts, components and subsystems together, then its flows; then Scope; then the rest of the file, as
    // it has them; then Rules; the file itself keeps `## Scope` first
    let rank = |title: &str| match title {
        "Components" | "Subsystems" | "Flows" => 0,
        "Scope" => 1,
        _ => 2,
    };
    let mut ordered: Vec<&ws::Section> = doc.sections.iter().collect();
    ordered.sort_by_key(|section| rank(&section.title));
    let mut parted = false;
    let mut sections: Vec<Section> = ordered.into_iter().filter_map(|section| with_parts(draw, project, &project.components, doc, section, &mut parted)).collect();
    sections.push(Section::plain("sec-rules", "Rules", project.rules().count(), project_rules(draw, project)));
    rsx! {
        article {
            {head(tile("project", "PRJ", "Project"), "Project", "", &doc.path, &project.name, "", &status, page_star(draw, key))}
            if !doc.description.is_empty() { p { class: "sh-desc", {text(draw, &doc.path, &doc.description)} } }
            {fields_with_own(draw, &doc.path, &[placed_fields(project, draw.workspace.repository_name(project)), built_fields(&draw.workspace.deliverables, &doc.path)].concat(), Some(project))}
            {sections_view(draw.state, key, sections)}
        }
    }
}

/// The rules of a project: the rule sets it takes from the Library, those with rules, each a link to its page, then its own.
fn project_rules(draw: &Draw, project: &Project) -> Element {
    let state = draw.state;
    let mut taken: Vec<(String, usize, bool)> = Vec::new();
    for (kind, field) in [("project-spec-rules", "project_spec_rule_sets"), ("code-rules", "code_rule_sets")] {
        for set in draw.workspace.taken(kind, &project.doc.names(field)).into_iter().filter(|set| set.rules().next().is_some()) {
            taken.push((format!("{kind}/{}", set.name), set.rules().count(), set.name == "default"));
        }
    }
    let holder = format!("project/{}", project.name);
    let own: Vec<Rule> = project.rules().cloned().collect();
    rsx! {
        if !taken.is_empty() {
            dl { class: "sh-fields",
                dt { "Library rule sets" }
                dd {
                    ul { class: "plain",
                        for (set, rules, default) in taken {
                            {
                                let what = format!("{rules} rule{}{}", if rules == 1 { "" } else { "s" }, if default { ", holds for every project" } else { ", named by the project" });
                                rsx! { li { key: "{set}", {library_chip(state, &set, &set, &what)} } }
                            }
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

pub(super) fn part_page(draw: &Draw, key: &str, project: &Project, part: &str) -> Element {
    let doc = &project.doc;
    let title = part_title(part);
    let titles: &[&str] = match part {
        "scope" => &["Scope"],
        "architecture" => &["Components", "Subsystems", "Flows", "Exposes", "Uses"],
        _ => &[],
    };
    // Its parts drawn from the model, a line each, the rest of the sections as the file writes them
    let mut parted = false;
    let sections: Vec<Section> = titles.iter().filter_map(|title| doc.section(title)).filter_map(|section| with_parts(draw, project, &project.components, doc, section, &mut parted)).collect();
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
                p { class: "sh-desc", "Under its root, " code { "{root}" } ", what its patterns take, as a " code { ".gitignore" } " reads them; the tree shows its folders under the components whose paths name them, and the files at its root under the project." }
            }
            {sections_view(draw.state, key, sections)}
        }
    }
}

/// The page of a subsystem with a file of its own: its file as the Architecture of a project, its description, its fields, its parts,
/// a line each, its flows drawn, then the rest of its sections, as the file has them.
pub(super) fn subsystem_page(draw: &Draw, key: &str, project: &Project, component: &ws::Component, doc: &Doc) -> Element {
    let state = draw.state;
    let project_page = Page::Hub(format!("project/{}", project.name));
    let name = project.name.clone();
    let mut parted = false;
    let sections: Vec<Section> = doc.sections.iter().filter_map(|section| with_parts(draw, project, &component.parts, doc, section, &mut parted)).collect();
    // Its one owner, which its file does not say, as that of the project does
    let owner = project.owner_of(component).map(|owner| ("owner".to_string(), owner.to_string()));
    let place = rsx! {
        a { class: "chip", onclick: move |event| state.click(&event, project_page.clone()), "{name}" }
    };
    rsx! {
        article {
            {head(tile("project", "SUB", "Subsystem"), "Subsystem", "", &doc.path, &component.name, "", "", rsx! {})}
            p { class: "sh-desc", "A subsystem of " {place} }
            if !doc.description.is_empty() { p { class: "sh-desc", {text(draw, &doc.path, &doc.description)} } }
            {fields(draw, &doc.path, &doc.fields.iter().cloned().chain(owner).collect::<Vec<_>>())}
            {markdown(draw, &doc.path, &doc.intro)}
            {sections_view(state, key, sections)}
        }
    }
}

/// A section of the file of a project or of a subsystem, as the page shows it: its Components and its Subsystems one section, Parts,
/// where the first of them is, `parted` once it is shown, its parts a line each, by name, case aside, folded until it is opened; any other as the file writes it.
fn with_parts(draw: &Draw, project: &Project, parts: &[ws::Component], doc: &Doc, section: &ws::Section, parted: &mut bool) -> Option<Section> {
    if matches!(section.title.as_str(), "Components" | "Subsystems") {
        if std::mem::replace(parted, true) {
            return None;
        }
        let mut listed: Vec<&ws::Component> = parts.iter().collect();
        listed.sort_by_key(|part| part.name.to_lowercase());
        return Some(Section::plain("sec-parts", "Parts", listed.len(), components_list(draw, project, &listed)).folded_first());
    }
    if section.title == "Flows" {
        let nodes = node_pages(draw, project, doc);
        return Some(markdown_section(&Draw { nodes: Some(&nodes), ..*draw }, doc, section));
    }
    Some(markdown_section(draw, doc, section))
}

/// The pages that the nodes of the flows of a file of a project open, by their names: the parts of the file, and of each subsystem above it
/// up to the project, and the projects of the hub under its Uses. A name is that of the nearest part; a part that another one of its name
/// hides, as the key of a component is its name alone, opens nothing rather than the page of the other.
fn node_pages(draw: &Draw, project: &Project, doc: &Doc) -> NodePages {
    let mut found = NodePages::new();
    for line in project.doc.section("Uses").map_or(&[][..], |uses| &uses.lines) {
        // The link that the entry begins with, as those of its text are no entries
        let entry = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")).map(pieces).unwrap_or_default();
        if let Some(Piece::Link(name, target)) = entry.first()
            && let Some(Page::Hub(key)) = page_of_file(draw, &resolve(&project.doc.path, target.split('#').next().unwrap_or_default()))
        {
            found.insert(name.clone(), key);
        }
    }
    for parts in parts_in_reach(project, doc) {
        for part in parts {
            if project.component(&part.name).is_some_and(|one| std::ptr::eq(one, part)) {
                found.insert(part.name.clone(), format!("project/{}/architecture/{}", project.name, part.name));
            } else {
                found.remove(&part.name);
            }
        }
    }
    found
}

/// The parts of the project, then those of each subsystem down to the one whose file is `doc`.
fn parts_in_reach<'a>(project: &'a Project, doc: &Doc) -> Vec<&'a [ws::Component]> {
    fn down<'a>(parts: &'a [ws::Component], doc: &Doc, reach: &mut Vec<&'a [ws::Component]>) -> bool {
        parts.iter().any(|part| {
            reach.push(&part.parts);
            let here = part.doc.as_ref().is_some_and(|own| own.path == doc.path) || down(&part.parts, doc, reach);
            if !here {
                reach.pop();
            }
            here
        })
    }
    let mut reach = vec![project.components.as_slice()];
    down(&project.components, doc, &mut reach);
    reach
}

/// The parts of a project or of a subsystem, components and subsystems, a line each: its tile, its name, a link to its page, each of its paths a chip, a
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

/// The fields of the file of a project, its repository before its root, and the URL of its root after it, when it is known.
fn placed_fields(project: &Project, repository: String) -> Vec<(String, String)> {
    let mut fields = project.doc.fields.clone();
    let at = fields.iter().position(|(key, _)| key == "root").unwrap_or(0);
    let after = (at + 1).min(fields.len());
    if let Some(url) = &project.url {
        fields.insert(after, ("url".to_string(), url.clone()));
    }
    fields.insert(at, ("repository".to_string(), repository));
    fields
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_repository_and_the_url_of_a_project_are_beside_its_root() {
        let field = |key: &str, value: &str| (key.to_string(), value.to_string());
        let doc = Doc { fields: vec![field("root", "./"), field("stack", "Rust")], ..Doc::default() };
        let mut project = Project { doc, url: Some("https://github.com/acme/kitchen".into()), ..Project::default() };
        let keys = |project: &Project| -> Vec<String> { placed_fields(project, "kitchen".to_string()).into_iter().map(|(key, _)| key).collect() };
        assert_eq!(keys(&project), ["repository", "root", "url", "stack"]);
        project.url = None;
        project.doc.fields.clear();
        assert_eq!(keys(&project), ["repository"]);
    }

    #[test]
    fn parts_that_a_diagram_names() {
        let part = |name: &str, parts: Vec<ws::Component>| ws::Component {
            name: name.to_string(),
            doc: (!parts.is_empty()).then(|| Doc { path: format!("{name}.md"), ..Doc::default() }),
            parts,
            ..ws::Component::default()
        };
        let project = Project {
            components: vec![part("Orders", vec![part("Git", vec![]), part("Bills", vec![part("Tax", vec![])])]), part("Payments", vec![part("Provider", vec![])])],
            ..Project::default()
        };
        let names = |path: &str| -> Vec<String> {
            let doc = Doc { path: path.to_string(), ..Doc::default() };
            parts_in_reach(&project, &doc).into_iter().flatten().map(|part| part.name.clone()).collect()
        };
        // Those of no subsystem under it, as one may have the name of an external system
        assert_eq!(names("project.md"), ["Orders", "Payments"]);
        assert_eq!(names("Bills.md"), ["Orders", "Payments", "Git", "Bills", "Tax"]);
        assert_eq!(names("Payments.md"), ["Orders", "Payments", "Provider"]);
    }
}
