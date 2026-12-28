//! The page of a repository of a hub: its URL, its default branch, and its projects, all of it what the hub says, with nothing mounted.

use super::*;
use ws::Repository;

/// The mark of a repository, a book, in its tab and in the head of its page.
pub(super) fn repository_mark() -> Element {
    rsx! {
        span { class: "fi repository", {icon("repository")} }
    }
}

pub(super) fn repository_page(draw: &Draw, key: &str, repository: &Repository) -> Element {
    let state = draw.state;
    let projects = draw.workspace.projects_of(&repository.id);
    let section = Section::plain("sec-projects", "Projects", projects.len(), projects_list(draw, &projects));
    rsx! {
        article {
            {head(repository_mark(), "Repository", "", &repository.file, &repository.name, "", "", page_star(draw, key))}
            if repository.url.is_some() || repository.branch.is_some() {
                dl { class: "sh-fields",
                    if let Some(url) = &repository.url {
                        dt { "URL" }
                        dd { {url_link(url)} }
                    }
                    if let Some(branch) = &repository.branch {
                        dt { "Default branch" }
                        dd { "{branch}" }
                    }
                }
            }
            {sections_view(state, key, vec![section])}
        }
    }
}

/// A URL whole, a link that opens it in the browser of the system.
pub(super) fn url_link(url: &str) -> Element {
    web_link(0, rsx! { "{url}" }, url.to_string())
}

/// A link to the page of the repository of a project.
pub(super) fn repository_link(state: State, project: &Project, name: &str) -> Element {
    let page = Page::Hub(format!("{}{}", ws::REPOSITORY, project.repository));
    rsx! {
        a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{name}" }
    }
}

/// The projects of a repository, a line each: a link to its page, and what it is.
fn projects_list(draw: &Draw, projects: &[&Project]) -> Element {
    let state = draw.state;
    if projects.is_empty() {
        return rsx! { p { class: "sh-desc", "No project of this repository has a specification yet." } };
    }
    rsx! {
        ul { class: "plain sh-components",
            for project in projects.iter() {
                {
                    let name = project.name.clone();
                    let page = Page::Hub(format!("project/{name}"));
                    rsx! {
                        li { key: "{name}",
                            {tile("project", "PRJ", "Project")}
                            " "
                            a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{name}" }
                            if !project.doc.description.is_empty() {
                                span { class: "what", ": ", {text(draw, &project.doc.path, &project.doc.description)} }
                            }
                        }
                    }
                }
            }
        }
    }
}
