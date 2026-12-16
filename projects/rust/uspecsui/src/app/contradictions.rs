//! What an item states of its sources that it departs from: the section of its page that lists it, and the sign of an item that has some, in
//! the tree, on the head of its page, on its card, and in the tables of links.

use uspecs_model::Contradiction;

use super::*;

/// The contradictions of an item and of its parts, such as the requirements of a use case, each with the one that states it.
fn stated(model: &Model, index: usize) -> Vec<(usize, Contradiction)> {
    std::iter::once(index).chain(model.parts(index)).flat_map(|part| model.items[part].contradictions().into_iter().map(move |one| (part, one))).collect()
}

/// The sign of an item that departs from a source, its tooltip the sources, each with its part; nothing for any other.
pub(super) fn contradicts_sign(model: &Model, index: usize) -> Element {
    let mut sources: Vec<String> = Vec::new();
    for (_, one) in stated(model, index) {
        let source = one.part.map_or_else(|| one.source.clone(), |part| format!("{} {part}", one.source));
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    if sources.is_empty() {
        return rsx! {};
    }
    let title = format!("contradicts {}", sources.join("; "));
    rsx! {
        span { class: "sh-sign contradicts", role: "img", title: "{title}", aria_label: "{title}", {icon("contradicts")} }
    }
}

/// The section Contradictions of the page of an item, none when it states none: a row each, the part of the item that states it, when it is
/// not the item, the source, a link, the part of the source, what the source says, and why the item departs from it.
pub(super) fn contradictions_section(model: &Model, state: State, index: usize) -> Option<Section> {
    let rows = stated(model, index);
    if rows.is_empty() {
        return None;
    }
    let of_parts = rows.iter().any(|&(part, _)| part != index);
    let count = rows.len();
    let body = rsx! {
        table { class: "sh-links contradictions",
            tr {
                if of_parts { th { "Item" } }
                th { "Source" }
                th { "Part" }
                th { "The source says" }
                th { "Why the item departs from it" }
            }
            for (at, (part, one)) in rows.into_iter().enumerate() {
                {contradiction_row(model, state, at, of_parts.then_some(part), part, one)}
            }
        }
    };
    Some(Section::plain("sec-contradictions", "Contradictions", count, body))
}

fn contradiction_row(model: &Model, state: State, at: usize, shown: Option<usize>, part: usize, one: Contradiction) -> Element {
    let from = model.items[part].file;
    let source = format!("[{}]", one.source);
    let part = one.part.unwrap_or_default();
    rsx! {
        tr { key: "{at}",
            if let Some(shown) = shown { td { {chip(model, state, shown)} } }
            td { {rich(model, state, from, &source)} }
            td { "{part}" }
            td { {rich(model, state, from, &one.says)} }
            td { {rich(model, state, from, &one.why)} }
        }
    }
}
