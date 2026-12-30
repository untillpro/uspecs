//! The statements of a page, the tables of what an item links and of what links it, the chips of the items, and their names and
//! texts, spelled.

use super::*;

/// A UCRequirement, a rule of an element, or a grant of an AccessRule, as a card under its owner: its ID, its name, its status, and, for
/// a requirement of a use case, the steps and the paths of the use case that cite it; its statement; its fields, its upstreams with their
/// parts, `applies_in`, and the actors, the scope, and the operations of a grant; and its body, each from the file of its owner, which
/// holds it. On the page of its use case, `page`, a step or a path that cites it goes to it on the page; elsewhere it opens its page.
pub(in crate::app) fn statement(model: &Model, state: State, part: usize, page: Option<&str>) -> Element {
    let item = &model.items[part];
    let key = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let description = item.description.clone();
    let status = item.status().unwrap_or_default().to_string();
    let tone = tone(&status);
    let fields: Vec<_> = item.fields.iter().filter(|field| field.key != "status").cloned().collect();
    let (steps, paths) = if item.kind == Kind::UCRequirement { cited_at(model, part) } else { (Vec::new(), Vec::new()) };
    let step_word = if steps.len() == 1 { "step" } else { "steps" };
    let path_word = if paths.len() == 1 { "path" } else { "paths" };
    let both = !steps.is_empty() && !paths.is_empty();
    let at_title = model.items[model.top(part)].qid.clone();
    rsx! {
        div { key: "{key}", class: "statement",
            div { class: "head",
                {chip(model, state, part)}
                if !name.is_empty() { span { class: "title", "{name}" } }
                if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } }
                {contradicts_sign(model, part)}
                if !steps.is_empty() || !paths.is_empty() {
                    span { class: "at", title: "Where it applies: the steps and the paths of {at_title} that cite it",
                        "at"
                        if !steps.is_empty() {
                            " {step_word} "
                            for &step in steps.iter() { {at_chip(model, state, step, page)} }
                        }
                        if both { "," }
                        if !paths.is_empty() {
                            " {path_word} "
                            for &path in paths.iter() { {at_chip(model, state, path, page)} }
                        }
                    }
                }
            }
            if !description.is_empty() { p { class: "sh-desc", {rich(model, state, item.file, &description)} } }
            {fields_view(model, state, item.file, &fields)}
            {body_view(model, state, item.file, &item.body)}
        }
    }
}

/// A step or a path that cites a requirement: on the page of its use case, `page`, a link to it on the page; elsewhere to its page.
fn at_chip(model: &Model, state: State, part: usize, page: Option<&str>) -> Element {
    match page {
        Some(page) => cited_chip(model, state, part, page),
        None => part_chip(model, state, part),
    }
}

/// Where a requirement of a use case applies: the steps, and the paths, of its use case that cite it, in the order of its file.
pub(in crate::app) fn cited_at(model: &Model, part: usize) -> (Vec<usize>, Vec<usize>) {
    let owner = model.top(part);
    let mut citing: Vec<usize> = model.links_in[part].iter().map(|&link| model.links[link].from).filter(|&from| from != part && model.top(from) == owner).collect();
    citing.sort_unstable();
    citing.dedup();
    let (paths, steps): (Vec<usize>, Vec<usize>) =
        citing.into_iter().filter(|&from| matches!(model.items[from].kind, Kind::ActionStep | Kind::ReferenceStep | Kind::Path)).partition(|&from| model.items[from].kind == Kind::Path);
    (steps, paths)
}

/// The context of an item in the tables of links: a Context is its own, and an item of the product has none.
pub(in crate::app) fn context_of(model: &Model, index: usize) -> Option<usize> {
    if model.items[index].kind == Kind::Context { Some(index) } else { model.items[index].context }
}

/// The order of the tables of links: by context, the items of the product first, the Context itself first in its context, then by ID.
pub(in crate::app) fn link_order(model: &Model, index: usize) -> (String, bool, Vec<(i128, String)>) {
    let context = context_of(model, index).map(|context| model.items[context].id.clone()).unwrap_or_default();
    (context, model.items[index].kind != Kind::Context, natural(&model.items[index].qid))
}

/// What the item and its parts link, split as the glossary of the skill splits them: its upstreams, the items it traces to, and the
/// items it names with no link of Tracing, e.g. its actor or an Entity; an item that is both is an upstream. Each in the order of the
/// tables of links.
pub(in crate::app) fn link_targets(model: &Model, own: &[usize]) -> (Vec<usize>, Vec<usize>) {
    let mut targets: BTreeMap<usize, bool> = BTreeMap::new();
    for &part in own {
        for &link in &model.links_out[part] {
            let link = &model.links[link];
            if !own.contains(&link.to) {
                *targets.entry(link.to).or_default() |= link.upstream;
            }
        }
    }
    let (mut upstream, mut names): (Vec<_>, Vec<_>) = targets.into_iter().partition(|&(_, up)| up);
    upstream.sort_by_cached_key(|&(target, _)| link_order(model, target));
    names.sort_by_cached_key(|&(target, _)| link_order(model, target));
    (upstream.into_iter().map(|(target, _)| target).collect(), names.into_iter().map(|(target, _)| target).collect())
}

/// The table of what an item links, its upstreams or the items it names: the context, the ID, and the name.
pub(in crate::app) fn links_table(model: &Model, state: State, rows: Vec<usize>) -> Element {
    rsx! {
        table { class: "sh-links",
            tr { th { "Context" } th { "ID" } th { "Name" } }
            for target in rows {
                {link_row(model, state, target, None)}
            }
        }
    }
}

/// The rows of a table of what links an item: the item that holds the links, and the parts of it that link.
pub(in crate::app) type LinkSources = Vec<(usize, Vec<usize>)>;

/// What links the item or its parts, by the items that hold the links, each with the parts of it that link, split as
/// [`link_targets`] splits them: its downstreams, the items that trace to it, and the items that name it with no link of Tracing;
/// an item that does both is a downstream. Each in the order of the tables of links.
pub(in crate::app) fn link_sources(model: &Model, index: usize, own: &[usize]) -> (LinkSources, LinkSources) {
    let mut sources: BTreeMap<usize, (bool, Vec<usize>)> = BTreeMap::new();
    for &part in own {
        for &link in &model.links_in[part] {
            let link = &model.links[link];
            let from = link.from;
            let top = model.top(from);
            if top == index {
                continue;
            }
            let (downstream, via) = sources.entry(top).or_default();
            *downstream |= link.upstream;
            if from != top && !via.contains(&from) {
                via.push(from);
            }
        }
    }
    let (downstream, named_by): (Vec<_>, Vec<_>) = sources.into_iter().partition(|(_, (down, _))| *down);
    let rows = |rows: Vec<(usize, (bool, Vec<usize>))>| -> LinkSources {
        let mut rows: LinkSources = rows.into_iter().map(|(top, (_, mut via))| {
            via.sort_unstable();
            (top, via)
        }).collect();
        rows.sort_by_cached_key(|(top, _)| link_order(model, *top));
        rows
    };
    (rows(downstream), rows(named_by))
}

/// The table of what links an item, its downstreams or the items that name it: the context, the ID, the name, and the steps that
/// link.
pub(in crate::app) fn linked_by_table(model: &Model, state: State, rows: LinkSources) -> Element {
    rsx! {
        table { class: "sh-links",
            tr { th { "Context" } th { "ID" } th { "Name" } th { "Steps" } }
            for (top, via) in rows {
                {link_row(model, state, top, Some(&via))}
            }
        }
    }
}

/// A row of a table of links: the context, the ID, with how far a goal, a use case, a Scenario, or an item that writes it is implemented,
/// the name, and, in a table of what links an item, the steps that link.
pub(in crate::app) fn link_row(model: &Model, state: State, index: usize, steps: Option<&[usize]>) -> Element {
    let key = model.items[index].qid.clone();
    let name = model.items[index].name.clone().unwrap_or_default();
    let context = context_of(model, index);
    rsx! {
        tr { key: "{key}",
            td { if let Some(context) = context { {chip(model, state, context)} } }
            td { {chip(model, state, index)} {item_sign(model, index)} {contradicts_sign(model, index)} }
            td { class: "nm", "{name}" }
            if let Some(steps) = steps {
                td {
                    span { class: "via",
                        for &step in steps {
                            {part_chip(model, state, step)}
                        }
                    }
                }
            }
        }
    }
}

pub(in crate::app) fn labels_text(labels: &[(String, usize)]) -> String {
    labels.iter().map(|(label, _)| format!("[{label}]")).collect::<Vec<_>>().join(", ")
}

/// A link to an item: its kind tile and its qualified ID, and its name as a tooltip.
pub(in crate::app) fn chip(model: &Model, state: State, index: usize) -> Element {
    chip_titled(model, state, index, model.items[index].name.clone().unwrap_or_default())
}

/// A link to an item, as [`chip`] draws it, with a tooltip of its own.
pub(in crate::app) fn chip_titled(model: &Model, state: State, index: usize, title: String) -> Element {
    let qid = model.items[index].qid.clone();
    let open = page_of(model, index);
    rsx! {
        a { class: "chip", title: "{title}", onclick: move |event| state.click(&event, open.clone()),
            {kind_tile(model, index, false)}
            span { class: "sh-ref", "{qid}" }
        }
    }
}

/// The kind of an item in words, as the kind line of its page and the column Type of an index have it: the type of a model element, e.g.
/// Entity; the word of `uspecs.py` for a kind of a folder of several kinds, e.g. Rule or System; or the kind spelled out, e.g. Use case.
pub(in crate::app) fn kind_words(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    match (item.kind, item.element_type()) {
        (Kind::ModelElement, Some(element_type)) => element_type.to_string(),
        // A DesignItem by what it is, as before the design was typed by class: its class, e.g. HTMLComponent, is its design system's
        (Kind::InteractionContext, _) => "Interaction context".to_string(),
        (Kind::Component, _) => "Component".to_string(),
        (kind, _) => type_word(kind).map_or_else(|| spell(kind.name()), str::to_string),
    }
}

/// What the column Type of the index of a folder of several kinds says of a kind, as the checker writes it, e.g. Rule for a
/// BusinessRule, or System for an ExternalSystem; none for a kind of a folder of its own.
pub(in crate::app) fn type_word(kind: Kind) -> Option<&'static str> {
    let word = match kind {
        Kind::ProductGoal => "Goal",
        Kind::ProductNonGoal => "Non-goal",
        Kind::Stakeholder => "Stakeholder",
        Kind::TargetGroup => "Target group",
        Kind::ExternalSpec => "Spec",
        Kind::Role => "Role",
        Kind::RoleGroup => "Role group",
        Kind::ExternalSystem => "System",
        Kind::BusinessRule => "Rule",
        Kind::ProductRequirement => "Requirement",
        Kind::AccessRule => "Access rule",
        Kind::Knowledge => "Knowledge",
        _ => return None,
    };
    Some(word)
}

/// A name in camel case as words, in sentence case, its acronyms kept: `UseCase` as Use case, `UCRequirement` as UC requirement.
pub(in crate::app) fn spell(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut words: Vec<String> = Vec::new();
    for (at, &char) in chars.iter().enumerate() {
        let after_lower = at > 0 && chars[at - 1].is_lowercase();
        let acronym_ends = at > 0 && chars[at - 1].is_uppercase() && chars.get(at + 1).is_some_and(|next| next.is_lowercase());
        if words.is_empty() || (char.is_uppercase() && (after_lower || acronym_ends)) {
            words.push(String::new());
        }
        words.last_mut().expect("a word was pushed").push(char);
    }
    words
        .into_iter()
        .enumerate()
        .map(|(at, word)| if at > 0 && !word.chars().all(char::is_uppercase) { word.to_lowercase() } else { word })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A link to a part, by its label within the item that holds it, e.g. `3a1` for a step.
pub(in crate::app) fn part_chip(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let open = key_of(model, index);
    let label = if item.label.is_empty() { item.qid.clone() } else { item.label.clone() };
    let name = item.name.clone().unwrap_or_default();
    rsx! {
        a { key: "{open}", class: "part", title: "{name}", onclick: move |event| state.click(&event, Page::Item(open.clone())), "{label}" }
    }
}

/// A text of the specification, of the file `from`, by its index in `Model::files`, with its links to items clickable, its inline links
/// opening what they name, resolved from the file, its code in code, and its broken links marked.
pub(in crate::app) fn rich(model: &Model, state: State, from: usize, text: &str) -> Element {
    let parts = segments(model, text);
    rsx! {
        for (position, segment) in parts.into_iter().enumerate() {
            {segment_view(model, state, from, position, segment)}
        }
    }
}

pub(in crate::app) fn segment_view(model: &Model, state: State, from: usize, position: usize, segment: Segment) -> Element {
    match segment {
        Segment::Text(text) => rsx! { span { key: "{position}", "{text}" } },
        Segment::Code(code) => rsx! { code { key: "{position}", "{code}" } },
        Segment::Link { text, target: Some(target), .. } => {
            let open = key_of(model, target);
            let title = model.items[target].name.clone().unwrap_or_default();
            // A term of the product's language is underlined with dots; any other item is named by its ID, a link in mono
            let class = if model.items[target].kind.is_language() { "sh-term" } else { "sh-ref" };
            rsx! {
                a { key: "{position}", class: "{class}", title: "{title}", onclick: move |event| state.click(&event, Page::Item(open.clone())), "{text}" }
            }
        }
        Segment::Link { text, target: None, .. } => rsx! { span { key: "{position}", class: "broken", title: "names no item", "{text}" } },
        Segment::Inline { text, target } => inline_link(model, state, from, position, &text, &target),
    }
}

/// A text of the specification as plain text: its links by their labels, its code without its backticks.
pub(in crate::app) fn plain(model: &Model, text: &str) -> String {
    segments(model, text)
        .into_iter()
        .map(|segment| match segment {
            Segment::Text(text) | Segment::Code(text) => text,
            Segment::Link { text, .. } | Segment::Inline { text, .. } => text,
        })
        .collect()
}

/// Scrolls the page on the right to an element of it, once the page has been drawn.
pub(in crate::app) fn scroll_to(id: &str) {
    let _ = document::eval(&format!("setTimeout(() => document.getElementById('{id}')?.scrollIntoView({{ block: 'center' }}), 200);"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelled() {
        assert_eq!(spell("UseCase"), "Use case");
        assert_eq!(spell("UCRequirement"), "UC requirement");
        assert_eq!(spell("ProductNonGoal"), "Product non goal");
        assert_eq!(spell_key("success_guarantee"), "Success guarantee");
    }
}
