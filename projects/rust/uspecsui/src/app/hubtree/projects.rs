//! The sections Deliverables and Projects of the tree of a hub: each project with its scope, its components, its architecture, and
//! its rules, and the folders, the files, and the lines found of its scope.

use super::*;

/// The deliverables: each with its kind and its star, a click opening its page.
pub(in crate::app) fn deliverables_section(view: &HubView) -> Element {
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
pub(in crate::app) fn projects_section(view: &HubView) -> Element {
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
pub(in crate::app) fn entry_row(view: &HubView, project: &Project, path: &str, dir: bool, label: &str, depth: usize, marks: bool) -> Element {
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
pub(in crate::app) fn DirRows(project: String, dir: String, depth: usize, marks: bool) -> Element {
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
