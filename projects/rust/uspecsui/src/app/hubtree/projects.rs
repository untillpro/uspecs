//! The sections Deliverables and Projects of the tree of a hub: each project with its Architecture, as its root subsystem, the files
//! at the root of its scope, then its parts, components and subsystems by name, with their folders and files, then its rules, and the folders, the files, and the lines found of its scope.

use super::*;

/// The deliverables: each with its kind and its star, a click opening its page.
pub(in crate::app) fn deliverables_section(view: &HubView) -> Element {
    let shown: Vec<&ws::Doc> = view
        .workspace
        .deliverables
        .iter()
        .filter(|doc| view.deliverable_hit(doc) && view.listed(&[&format!("deliverable/{}", doc_name(doc))]))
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
                        let lines = doc_lines(view, &page, 2);
                        rsx! {
                            div { key: "{page}", class: "group",
                                {ws_row_full(view, &page, 1, None, tile("work", "DLV", "Deliverable"), &name, &kind, None, &status, Some(Page::Hub(page.clone())), "", true, "")}
                                {lines.into_iter()}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The projects: each with its Architecture, the files at the root of its scope and its parts, and its own rules; those it takes from the Library are links on its page.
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
    // Each folder or file found once: under the part that holds it, inside its path; under Architecture what no part holds
    let mut loose: Vec<search::FileHit> = Vec::new();
    let mut held: Vec<Held> = Vec::new();
    for hit in view.file_hits(project) {
        match holder(project, &hit.path) {
            Some((over, own)) => held.push(Held { hit, over, own }),
            None => loose.push(hit.clone()),
        }
    }
    let file_hits = view.file_hits(project);
    let components: Vec<&ws::Component> = by_name(project.components.iter().filter(|component| whole || component_hits(view, project, component) || holds(&held, component)));
    let rules_count = project.rules().count();
    // Searched, Architecture opens by itself when a part or a file under it matches, as a subsystem does
    let found = searching && (!file_hits.is_empty() || project.components.iter().any(|component| component_hits(view, project, component)));
    let architecture = format!("{page}/architecture");
    let under = vec![ws_key(&format!("{architecture}/")), ws_key(&format!("{page}/dir/"))];
    let lines = doc_lines(view, &page, 2);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), 1, Some((key.clone(), open)), tile("project", "PRJ", "Project"), &project.name, "", None, &status, Some(Page::Hub(page.clone())), "", true, "", None, view.fold(open, Some(&key), project_keys(project), &project.name))}
            {lines.into_iter()}
            if open {
                // Architecture, the project as its root subsystem: the files at the root of its scope, then its parts, its folders under
                // them; searched, the folders and the files that match, under the folders over them, rather than the files at its root
                if !searching || whole || found {
                    {part_view(view, project, "architecture", "Architecture", project.components.len(), found, under, rsx! {
                        if searching && !loose.is_empty() {
                            {found_rows(view, project, &loose, "", 3)}
                        } else if !searching || whole {
                            for entry in project.scope.iter().filter(|entry| !entry.ends_with('/')) {
                                {entry_row(view, project, entry, false, entry, 3, true)}
                            }
                            // The folders that no component holds, such as one just added
                            for path in project.loose.iter() {
                                {entry_row(view, project, path, true, path, 3, false)}
                            }
                        }
                        for component in components.iter() {
                            {component_view(view, project, component, 3, &held)}
                        }
                    })}
                }
                // Then what holds for its code
                if !searching || whole || project.rules().any(|rule| view.rule_hit(&page, rule)) {
                    // Its own rules alone: those it takes from the Library are links on its page, not rows here
                    {part_view(view, project, "rules", "Rules", rules_count, searching, topic_keys(project.own.iter().flat_map(|set| set.topics.iter())), rsx! {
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

/// Components and subsystems together, by name, case aside, as a subsystem lists its parts.
fn by_name<'a>(parts: impl Iterator<Item = &'a ws::Component>) -> Vec<&'a ws::Component> {
    let mut parts: Vec<&ws::Component> = parts.collect();
    parts.sort_by_key(|part| part.name.to_lowercase());
    parts
}

/// A folder or a file found by a search that a part of a project holds: the subsystems over that part and the part, and its path that
/// holds it.
struct Held<'a> {
    hit: &'a search::FileHit,
    over: Vec<&'a ws::Component>,
    own: &'a str,
}

/// Whether a component, or a part of it at any depth, holds a folder or a file found.
fn holds(held: &[Held], component: &ws::Component) -> bool {
    held.iter().any(|one| one.over.iter().any(|over| over.name == component.name))
}

/// Whether a component, or one of its parts, holds the text searched.
fn component_hits(view: &HubView, project: &Project, component: &ws::Component) -> bool {
    let hit = |one: &ws::Component| view.component_hit(project, one);
    hit(component) || part_hits(component, &hit)
}

/// Whether a part of a subsystem, at any depth, is what `hit` finds, so that, searched, the subsystem opens by itself to show it.
fn part_hits(component: &ws::Component, hit: &dyn Fn(&ws::Component) -> bool) -> bool {
    component.parts.iter().any(|part| hit(part) || part_hits(part, hit))
}

/// A component or a subsystem of a project: its row, which opens its page, and, open, the folders and the files of its paths, then
/// its parts, components and subsystems together, by name, of a subsystem with a file.
/// Searched, it opens by itself to a part that matches or to a folder or a file found that it holds, at any depth, and shows, instead
/// of its paths, what it holds itself of what is found, under the path that holds it, so that each is found once.
fn component_view(view: &HubView, project: &Project, component: &ws::Component, depth: usize, held: &[Held]) -> Element {
    let page = format!("project/{}/architecture/{}", project.name, component.name);
    let key = ws_key(&page);
    // Searched, a subsystem opens by itself when a part of it matches, to that part alone, unless it matches itself; its own open
    // state again once the search is cleared
    let searched = view.searching() && (part_hits(component, &|one: &ws::Component| view.component_hit(project, one)) || holds(held, component));
    let whole = !view.searching() || view.hit(&[&component.name, &component.what]);
    // What it holds itself of what is found, by its path that holds it, the paths in its order; shown instead of its paths
    let mine: Vec<(&str, Vec<search::FileHit>)> = component
        .paths
        .iter()
        .map(|own| own.trim_start_matches("./").trim_end_matches('/'))
        .map(|own| {
            let hits = held.iter().filter(|one| one.own == own && one.over.last().is_some_and(|last| last.name == component.name)).map(|one| one.hit.clone()).collect();
            (own, hits)
        })
        .filter(|(_, hits): &(&str, Vec<search::FileHit>)| !hits.is_empty())
        .collect();
    let open = view.opened(&key) || searched;
    let (code, words) = if component.subsystem { ("SUB", "Subsystem") } else { ("CMP", "Component") };
    let toggle = (!component.paths.is_empty() || !component.parts.is_empty()).then(|| (key.clone(), open));
    let mut under = Vec::new();
    component_keys(project, component, &mut under);
    let fold = view.fold(open, Some(&key), under, &component.name);
    let lines = doc_lines(view, &page, depth + 1);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), depth, toggle, tile("project", code, words), &component.name, &component.what, None, "", Some(Page::Hub(page.clone())), "", false, "", None, fold)}
            {lines.into_iter()}
            if open {
                for (own, hits) in mine.iter() {
                    {found_rows(view, project, hits, own, depth + 1)}
                }
                for path in component.paths.iter().filter(|_| mine.is_empty() && (whole || !searched)) {
                    {
                        let path = path.trim_start_matches("./");
                        let dir = path.ends_with('/') || !path.rsplit('/').next().unwrap_or(path).contains('.');
                        entry_row(view, project, path.trim_end_matches('/'), dir, path.trim_end_matches('/'), depth + 1, false)
                    }
                }
                for part in by_name(component.parts.iter().filter(|part| whole || component_hits(view, project, part) || holds(held, part))) {
                    {component_view(view, project, part, depth + 1, held)}
                }
            }
        }
    }
}

/// A folder or a file of a project, by its path from the root of the project, its label as the tree shows it: a folder opening to
/// what it holds, read when it first opens, by a click, as it has no page of its own, its right-click menu that of the folder; a file
/// opening its page; at the root of the project, `marks`, each with the component it is of.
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

/// A part of a project, Architecture or Rules: its row, which opens its page, open by its own state or, searched, by `found`, and, open,
/// what it holds, `under` the keys of its rows. Its Scope has a page, from its project page, but no row: its files at its root are
/// under Architecture, and its folders under the parts whose paths name them.
#[allow(clippy::too_many_arguments)]
fn part_view(view: &HubView, project: &Project, part: &str, title: &str, count: usize, found: bool, under: Vec<String>, body: Element) -> Element {
    let page = format!("project/{}/{part}", project.name);
    let key = ws_key(&page);
    let open = view.opened(&key) || found;
    let fold = view.fold(open, Some(&key), under, title);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), 2, Some((key.clone(), open)), file_icon("folder"), "", title, Some(count), "", Some(Page::Hub(page.clone())), "cat part", false, "", None, fold)}
            if open { {body} }
        }
    }
}

/// The folders and the files of a project that match the search, as a tree of their paths: each under the folders over it, which show
/// open, folders first, then files, by their names; a folder that matches opening to what it holds, a file opening its page, and,
/// by contents, its lines that match under it. Under a part, `base` is its path that holds them, the top row, whole, as the part shows
/// its paths; empty, from the root of the project.
fn found_rows(view: &HubView, project: &Project, hits: &[search::FileHit], base: &str, depth: usize) -> Element {
    #[derive(Default)]
    struct Node<'a> {
        children: BTreeMap<String, Node<'a>>,
        hit: Option<&'a search::FileHit>,
    }
    let mut top = Node::default();
    for hit in hits {
        let mut node = &mut top;
        let rest = if base.is_empty() { Some(hit.path.as_str()) } else { hit.path.strip_prefix(base).and_then(|rest| rest.strip_prefix('/')) };
        let names: Vec<&str> = if base.is_empty() { Vec::new() } else { vec![base] };
        for part in names.into_iter().chain(rest.into_iter().flat_map(|rest| rest.split('/'))) {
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
        docs: Arc::default(),
        searched: String::new(),
        questions: Counts::new(),
        problems: Counts::new(),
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

/// The rows under a project down to a folder or a file of it, by its path from its root: Architecture, each subsystem over the
/// component whose path holds it most closely, the component, then the folder of that path and each folder below it down to the folder
/// or the file, a folder opening itself too, as `--open` of one asks; Architecture alone when no component holds it, as a file at the
/// root, a row under Architecture, and then each folder from the topmost that no component holds, a row there too.
pub(in crate::app) fn entry_keys(project: &Project, path: &str, dir: bool) -> Vec<String> {
    let path = path.trim_end_matches('/');
    let architecture = format!("project/{}/architecture", project.name);
    let mut keys = vec![ws_key(&architecture)];
    let loose = || project.loose.iter().map(String::as_str).find(|own| path == *own || path.starts_with(&format!("{own}/")));
    let Some((over, own)) = holder(project, path).or_else(|| loose().map(|own| (Vec::new(), own))) else { return keys };
    keys.extend(over.iter().map(|one| ws_key(&format!("{architecture}/{}", one.name))));
    let names: Vec<&str> = path.split('/').collect();
    let upto = if dir { names.len() } else { names.len() - 1 };
    for count in own.split('/').count()..=upto {
        keys.push(ws_key(&format!("project/{}/dir/{}", project.name, names[..count].join("/"))));
    }
    keys
}

/// What holds a path of a project, from its root, with no `/` at its end: the component whose path holds it most closely, with each
/// subsystem over it first, and that path of it; none when no component holds it.
fn holder<'a>(project: &'a Project, path: &str) -> Option<(Vec<&'a ws::Component>, &'a str)> {
    let component = project.component_of(path)?;
    let own = component
        .paths
        .iter()
        .map(|own| own.trim_start_matches("./").trim_end_matches('/'))
        .filter(|own| path == *own || path.starts_with(&format!("{own}/")))
        .max_by_key(|own| own.len())?;
    Some((chain(&project.components, &component.name), own))
}

/// The breadcrumbs of a folder or a file of a project after the project, each its label and the page it links, a folder none, as it
/// has no page: Architecture, each subsystem over the component that holds it, and the component, then the path of the component,
/// whole, and each folder below it down to it; a path that no component holds, as a file at the root, Architecture, then its folders
/// and itself.
pub(in crate::app) fn entry_crumbs(project: &Project, path: &str, dir: bool) -> Vec<(String, Option<String>)> {
    let path = path.trim_end_matches('/');
    let names: Vec<&str> = path.split('/').collect();
    let label = |at: usize, name: &str| if at + 1 < names.len() || dir { format!("{name}/") } else { name.to_string() };
    let mut crumbs = vec![("Architecture".to_string(), Some(format!("project/{}/architecture", project.name)))];
    let mut from = 0;
    if let Some((over, own)) = holder(project, path) {
        for one in over {
            crumbs.push((one.name.clone(), Some(format!("project/{}/architecture/{}", project.name, one.name))));
        }
        // A file that is a path of the component by its name alone, as the component says where it is
        let count = own.split('/').count();
        if count < names.len() || dir {
            crumbs.push((format!("{own}/"), None));
        }
        from = if count < names.len() || dir { count } else { names.len() - 1 };
    }
    for (at, name) in names.iter().enumerate().skip(from) {
        crumbs.push((label(at, name), None));
    }
    crumbs
}

/// The components from the top of an Architecture down to the one named, each subsystem over it first; none when no such one.
pub(in crate::app) fn chain<'a>(level: &'a [ws::Component], name: &str) -> Vec<&'a ws::Component> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str, parts: Vec<ws::Component>) -> ws::Component {
        ws::Component { name: name.into(), subsystem: !parts.is_empty(), parts, ..Default::default() }
    }

    #[test]
    fn a_subsystem_opens_to_a_part_found_at_any_depth() {
        let app = named("App", vec![named("Window", vec![named("Tabs", Vec::new())]), named("Find", Vec::new())]);
        let finds = |text: &'static str| move |one: &ws::Component| one.name.to_lowercase().contains(text);
        assert!(part_hits(&app, &finds("tabs")));
        assert!(part_hits(&app, &finds("find")));
        // Not by its own name, nor by a part of another
        assert!(!part_hits(&app, &finds("app")));
        assert!(!part_hits(&named("Hub", Vec::new()), &finds("tabs")));
    }

    fn component(name: &str, paths: &[&str], subsystem: bool, parts: Vec<ws::Component>) -> ws::Component {
        ws::Component { name: name.into(), paths: paths.iter().map(|path| path.to_string()).collect(), subsystem, parts, ..Default::default() }
    }

    #[test]
    fn a_path_opens_the_component_that_holds_it() {
        let project = Project {
            name: "p".into(),
            components: vec![
                component("Tree", &["./src/app/"], false, Vec::new()),
                component("Model", &["crates/"], true, vec![component("Parser", &["crates/model/src/parse.rs", "crates/model/src/read/"], false, Vec::new())]),
            ],
            ..Default::default()
        };
        let key = |page: &str| ws_key(page);
        // A file under the path of a component: Architecture, the component, its path, and each folder down to the file
        assert_eq!(
            entry_keys(&project, "src/app/hubtree/projects.rs", false),
            vec![key("project/p/architecture"), key("project/p/architecture/Tree"), key("project/p/dir/src/app"), key("project/p/dir/src/app/hubtree")]
        );
        // A folder opens itself too; a component of a subsystem opens the subsystem over it
        assert_eq!(
            entry_keys(&project, "crates/model/src/read/x", true),
            vec![
                key("project/p/architecture"),
                key("project/p/architecture/Model"),
                key("project/p/architecture/Parser"),
                key("project/p/dir/crates/model/src/read"),
                key("project/p/dir/crates/model/src/read/x"),
            ]
        );
        // A file that is the path of a component opens no folder
        assert_eq!(entry_keys(&project, "crates/model/src/parse.rs", false).last(), Some(&key("project/p/architecture/Parser")));
        // A file at the root, under no component, is a row of Architecture
        assert_eq!(entry_keys(&project, "Cargo.toml", false), vec![key("project/p/architecture")]);
    }

    #[test]
    fn the_crumbs_of_a_path_follow_its_components() {
        let project = Project {
            name: "p".into(),
            components: vec![
                component("App", &["src/app/"], false, Vec::new()),
                component("Model", &["crates/"], true, vec![component("Parser", &["crates/model/src/parse.rs"], false, Vec::new())]),
            ],
            ..Default::default()
        };
        let crumbs = |path: &str, dir: bool| -> Vec<String> { entry_crumbs(&project, path, dir).into_iter().map(|(label, _)| label).collect() };
        assert_eq!(crumbs("src/app/tree/rows.rs", false), ["Architecture", "App", "src/app/", "tree/", "rows.rs"]);
        assert_eq!(crumbs("src/app", true), ["Architecture", "App", "src/app/"]);
        assert_eq!(crumbs("crates/model/src/parse.rs", false), ["Architecture", "Model", "Parser", "parse.rs"]);
        assert_eq!(crumbs("Cargo.toml", false), ["Architecture", "Cargo.toml"]);
        assert_eq!(crumbs("docs/guide/a.md", false), ["Architecture", "docs/", "guide/", "a.md"]);
        let links: Vec<Option<String>> = entry_crumbs(&project, "crates/model/src/parse.rs", false).into_iter().map(|(_, page)| page).collect();
        assert_eq!(links, [Some("project/p/architecture".into()), Some("project/p/architecture/Model".into()), Some("project/p/architecture/Parser".into()), None]);
    }
}
