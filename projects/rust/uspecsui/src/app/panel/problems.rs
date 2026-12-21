//! The tab Format errors of the panel, the problems that `uspecs.py` reports in the files: those of `hub.yml`, then of every product, then of
//! the Library, the deliverables, and the projects.

use super::*;

/// The problems of a product, by their positions in `Model::problems`, but those of the origins of the Library, which are of the Library.
pub(in crate::app) fn product_problems(model: &Model) -> Vec<usize> {
    (0..model.problems.len()).filter(|&position| !ws::of_library(&model.problems[position])).collect()
}

/// The problems of the hub: of its products, then of its `hub.yml`, its Library, its deliverables, and its projects.
pub(in crate::app) fn hub_problems(hub: &Hub) -> usize {
    hub.products.iter().map(|model| product_problems(model).len()).sum::<usize>() + hub.workspace.as_ref().map_or(0, |workspace| workspace.problems.len())
}

/// The count of the problems of a row of the tree, `!1`: a click lists them in the panel, whose filter names `spec`, what their lines
/// start with.
pub(in crate::app) fn problem_count(state: State, count: usize, spec: &str) -> Element {
    let spec = spec.to_string();
    rsx! {
        span {
            class: "sh-count danger mark",
            title: "{count} format errors: a click lists them in the panel",
            onclick: move |event| {
                event.stop_propagation();
                show_in_panel(state, Tab::Problems, &spec);
            },
            "!{count}"
        }
    }
}

/// A line of the problems: what it starts with, where the problem is, what it says, the item that has it, and the page that a click
/// opens, if any, with the part of the page it scrolls to.
struct Line {
    spec: String,
    place: String,
    rule: String,
    message: String,
    item: String,
    page: Option<Page>,
    part: Option<&'static str>,
}

/// The problems of the hub whole, in the order of the tree, those of `hub.yml` and of its paths first.
fn lines(hub: &Hub) -> Vec<Line> {
    let mut found: Vec<Line> = Vec::new();
    let mut after: Vec<Line> = Vec::new();
    if let Some(workspace) = &hub.workspace {
        let taker = workspace.library.as_ref().and_then(|library| library.taker.as_deref());
        for one in &workspace.problems {
            let line = Line {
                spec: of_spec(hub, &one.spec),
                place: format!("{}:{}", one.place, one.problem.line),
                rule: one.problem.rule.clone(),
                message: one.problem.message.clone(),
                item: one.item.clone(),
                page: one.page.as_deref().map(|page| page_of_mark(page, taker)),
                part: None,
            };
            if one.spec == ws::Spec::Hub { found.push(line) } else { after.push(line) }
        }
    }
    for model in &hub.products {
        let spec = spec_name(hub, "product", &name_of(model));
        for position in product_problems(model) {
            let problem = &model.problems[position];
            let owner = model.problem_items[position].map(|owner| model.top(owner));
            found.push(Line {
                spec: spec.clone(),
                place: format!("{}:{}", problem.file, problem.line),
                rule: problem.rule.clone(),
                message: problem.message.clone(),
                item: owner.map(|owner| model.items[owner].qid.clone()).unwrap_or_default(),
                page: owner.map(|owner| Page::Item(key_of(model, owner))),
                part: Some("problems"),
            });
        }
    }
    found.extend(after);
    found
}

/// The problems of the hub, filtered by a text; its count says how many of all it shows.
pub(super) fn problems_panel(hub: &Hub, state: State) -> Element {
    let text = state.problem_text.read().clone();
    let needle = text.to_lowercase();
    let mut shown = lines(hub);
    let total = shown.len();
    shown.retain(|line| spec_matches(&line.spec, &format!("{} {} {} {}", line.place, line.rule, line.message, line.item), &needle));
    let shown_count = shown.len();
    let mut text_signal = state.problem_text;
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Format errors" }
            span { class: "sh-count", title: "of all of the hub", "{shown_count} of {total}" }
            span { class: "panel-label", "what is wrong in the files, as uspecs.py reports it: links, the places of the format, unique IDs" }
            input {
                class: "filter",
                r#type: "search",
                placeholder: "Filter, e.g. shop › BR-11",
                value: "{text}",
                oninput: move |event| text_signal.set(event.value()),
            }
        }
        div { class: "panel-body",
            if total == 0 { p { class: "status", "None." } }
            table { class: "links panel-table",
                tr {
                    th { "File" }
                    th { "Rule" }
                    th { "Message" }
                    th { "Item" }
                }
                for (at, line) in shown.into_iter().enumerate() {
                    {problem_row(line, state, at)}
                }
            }
        }
    }
}

/// A row of the problems; a click opens the page of what holds it, that of an item at its problems.
fn problem_row(line: Line, state: State, at: usize) -> Element {
    let Line { spec, place, rule, message, item, page, part } = line;
    rsx! {
        tr {
            key: "{at}",
            onclick: move |_| {
                if let Some(page) = &page {
                    state.unfold_page(page);
                    state.open(page.clone());
                    if let Some(part) = part {
                        scroll_to(part);
                    }
                }
            },
            td { class: "mono", "{spec} › {place}" }
            td { "{rule}" }
            td { "{message}" }
            td { class: "mono", "{item}" }
        }
    }
}
