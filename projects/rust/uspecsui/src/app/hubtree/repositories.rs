//! The section Projects of the tree of a hub: a row per repository, which opens to its projects; one with no project greyed.

use super::*;
use ws::Repository;

/// The projects, under the repositories that they are in.
pub(in crate::app) fn projects_section(view: &HubView) -> Element {
    let workspace = view.workspace;
    let shown: Vec<Element> = workspace.repositories.iter().filter_map(|repository| repository_view(view, repository)).collect();
    if shown.is_empty() {
        return rsx! {};
    }
    let open = view.unshut(&section_key("Projects"));
    let under: Vec<String> = workspace.repositories.iter().flat_map(|repository| std::iter::once(ws_key(&repository.page())).chain(repository_keys(workspace, repository))).collect();
    let fold = view.fold(open, None, under, "Projects");
    rsx! {
        div { class: "group",
            {section_head(view.state, "Projects", workspace.projects.len(), open, None, false, rsx! { if let Some(fold) = fold { {fold} } {section_star(view.state, "Projects", view.starred(PROJECTS))} })}
            if open { {shown.into_iter()} }
        }
    }
}

/// The keys of the rows under a repository: its projects, and what is under each.
fn repository_keys(workspace: &Workspace, repository: &Repository) -> Vec<String> {
    let projects = workspace.projects_of(&repository.id);
    projects.into_iter().flat_map(|project| std::iter::once(ws_key(&format!("project/{}", project.name))).chain(project_keys(project))).collect()
}

/// A repository with the projects of it that show: all of them; searched, all when its own name matches, else those that match; and
/// with Starred only or a workset shown, all when it is in it, else those that are; none when neither it nor a project of it shows.
fn repository_view(view: &HubView, repository: &Repository) -> Option<Element> {
    let page = repository.page();
    let named = !view.searching() || view.repository_hit(repository);
    let all = view.workspace.projects_of(&repository.id);
    let bare = all.is_empty();
    let count = all.len();
    let shown: Vec<&Project> = all.into_iter().filter(|project| (named || view.project_found(project)) && view.listed(&[&page, &format!("project/{}", project.name)])).collect();
    if shown.is_empty() && !(named && view.listed(&[&page])) {
        return None;
    }
    let key = ws_key(&page);
    let open = !bare && view.open(&key);
    let fold = view.fold(open, Some(&key), repository_keys(view.workspace, repository), &repository.name);
    Some(rsx! {
        div { key: "{key}", class: "group",
            {repository_row(view, repository, (!bare).then_some((count, open)), fold)}
            if open {
                for project in shown {
                    {project_view(view, project)}
                }
            }
        }
    })
}

/// The row of a repository: its arrow and the count of its projects, `projects` with whether it is open, none when it has no project; its
/// name, a click opening its page; its URL its tooltip; its star; and its right-click menu, when it has a URL to open.
fn repository_row(view: &HubView, repository: &Repository, projects: Option<(usize, bool)>, fold: Option<Element>) -> Element {
    let state = view.state;
    let controls = consume_context::<Controls>();
    let page = repository.page();
    let key = ws_key(&page);
    let (target, pointed) = (Page::Hub(page.clone()), Page::Hub(page.clone()));
    let mut class = String::from("sh-row repository");
    if projects.is_none() {
        class.push_str(" bare");
    }
    if target == *view.page {
        class.push_str(" sel");
    }
    let mut title = repository.url.clone().unwrap_or_else(|| repository.name.clone());
    if projects.is_none() {
        title.push_str("\nNo project of it is specified yet");
    }
    let has_menu = repository.url.is_some();
    rsx! {
        div {
            class: "{class}",
            style: "padding-left: 16px",
            title: "{title}",
            onclick: move |event| state.click(&event, target.clone()),
            oncontextmenu: move |event| {
                if has_menu {
                    row_context(controls, event, pointed.clone());
                } else {
                    event.prevent_default();
                    event.stop_propagation();
                }
            },
            span {
                class: "tw",
                onclick: move |event| {
                    if projects.is_some() {
                        event.stop_propagation();
                        state.toggle(&key);
                    }
                },
                if let Some((_, open)) = projects { {icon(if open { "twisty-open" } else { "twisty" })} }
            }
            span { class: "fi", {icon("repository")} }
            span { class: "nm", "{repository.name}" }
            span { class: "end",
                if let Some((count, _)) = projects { span { class: "sh-count", "{count}" } }
                if let Some(fold) = fold { {fold} }
                {star_button(state, Star::Hub(page.clone()), &repository.name, view.starred(&page))}
            }
        }
    }
}
