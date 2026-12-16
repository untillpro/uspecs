//! Who owns a project and its parts, as the pages show it: the owner of a project, of a component, or of a subsystem, the owners of the parts
//! of a project, and what a Stakeholder of the Library owns.

use super::*;
use ws::{library_origin, Component, PartOwner};

/// An owner, as the file of a project writes them: a link to the page of the Stakeholder of the Library, or the text as it is when it names none.
pub(in crate::app) fn owner_link(state: State, workspace: &Workspace, written: &str) -> Element {
    let library = workspace.library.as_ref();
    let origin = library_origin(written).and_then(|id| library?.origin(id).map(|doc| (id.to_string(), doc.description.clone())));
    match origin.zip(library.and_then(|library| library.taker.clone())) {
        Some(((id, tip), product)) => {
            let page = Page::Item(format!("{product}:library/{id}"));
            rsx! { a { class: "chip", title: "{tip}", onclick: move |event| state.click(&event, page.clone()), "{id}" } }
        }
        None => rsx! { span { "{written}" } },
    }
}

/// The owners of parts of a project, a line each: who, what they answer for, and their parts.
pub(super) fn part_owners_list(draw: &Draw, project: &Project) -> Element {
    rsx! {
        ul { class: "plain sh-components",
            for (at, owner) in project.part_owners.iter().enumerate() {
                li { key: "{at}",
                    {owner_link(draw.state, draw.workspace, &owner.person)}
                    {answered(draw.state, project, owner)}
                }
            }
        }
    }
}

/// What an owner of parts answers for, then their parts, each a link to its page, or its label as it is when the project has no such part.
fn answered(state: State, project: &Project, owner: &PartOwner) -> Element {
    let parts: Vec<(String, Option<&Component>)> = owner.parts.iter().map(|label| (label.clone(), project.part(label))).collect();
    rsx! {
        if !owner.responsibility.is_empty() { span { class: "what", ": {owner.responsibility}" } }
        for (label, part) in parts {
            " "
            if let Some(part) = part {
                {part_link(state, project, part)}
            } else {
                span { key: "{label}", class: "muted", "{label}" }
            }
        }
    }
}

fn part_link(state: State, project: &Project, part: &Component) -> Element {
    let page = Page::Hub(format!("project/{}/architecture/{}", project.name, part.name));
    let (code, words) = if part.subsystem { ("SUB", "Subsystem") } else { ("CMP", "Component") };
    let name = part.name.clone();
    rsx! {
        span { key: "{name}", class: "sh-cpath",
            span { class: "sh-kind project", title: "{words}", "{code}" }
            " "
            a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{name}" }
        }
    }
}

/// The section Owns of the page of a Stakeholder of the Library: the projects they own whole, then those with parts of theirs; none for who
/// owns nothing.
pub(in crate::app) fn owns_section(state: State, id: &str) -> Option<Section> {
    let hub = state.hub.read();
    let owned = hub.as_ref()?.workspace.as_ref()?.owned(id);
    if owned.is_empty() {
        return None;
    }
    let body = rsx! {
        ul { class: "plain sh-components",
            for one in owned.iter() {
                {
                    let page = Page::Hub(format!("project/{}", one.project.name));
                    let name = one.project.name.clone();
                    rsx! {
                        li { key: "{name}",
                            span { class: "sh-kind project", title: "Project", "PRJ" }
                            " "
                            a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{name}" }
                            if let Some(part) = one.part { {answered(state, one.project, part)} }
                        }
                    }
                }
            }
        }
    };
    Some(Section::plain("sec-owns", "Owns", owned.len(), body))
}
