//! The page of the glossary of a product, `glossary.md`: its terms by section, `## Product` first, then a section per context, each a
//! band that sticks at the top of the page and collapses, by a click or all at once; and a search over the names and the entries of the
//! terms, which opens the sections that hold the text.

use super::*;
use uspecs_model::Term;

/// What `## Contents` of the root says of the glossary, as `check.py --fix` writes it.
const SENTENCE: &str = "The important terms of the specification that its model does not define, by the context they belong to.";
/// The section of the glossary of the product as a whole; the others are named by the IDs of their contexts.
const PRODUCT_SECTION: &str = "Product";

/// The page of the glossary of a product, by its name. The sections that the reader collapsed are kept apart from those collapsed while a
/// search is on, which every change of the text opens again, so that clearing the search brings back the sections as they were.
#[component]
pub(super) fn GlossaryPage(product: String) -> Element {
    let state = use_context::<State>();
    let mut find = use_signal(String::new);
    let collapsed = use_signal(BTreeSet::<String>::new);
    let mut searching = use_signal(BTreeSet::<String>::new);
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! {};
    };
    let Some(model) = hub.product(&product).cloned() else {
        return rsx! {};
    };
    let Some(glossary) = model.glossary.as_ref() else {
        return rsx! {};
    };
    let typed = find.read().clone();
    let text = typed.trim().to_lowercase();
    let file = model.files[glossary.file].clone();
    // The sections in the order of the file, each with its terms, and those of its terms that the search shows
    let mut sections: Vec<(String, Vec<&Term>)> = Vec::new();
    for term in &glossary.terms {
        let name = term.section.clone().unwrap_or_default();
        match sections.last_mut() {
            Some((last, terms)) if *last == name => terms.push(term),
            _ => sections.push((name, vec![term])),
        }
    }
    let total = glossary.terms.len();
    let matching = |term: &Term| text.is_empty() || term.name.to_lowercase().contains(&text) || entry_lines(term).iter().any(|line| plain(&model, line).to_lowercase().contains(&text));
    let shown: Vec<(String, Vec<&Term>)> =
        sections.iter().map(|(name, terms)| (name.clone(), terms.iter().copied().filter(|term| matching(term)).collect::<Vec<&Term>>())).filter(|(_, terms)| !terms.is_empty()).collect();
    let count: usize = shown.iter().map(|(_, terms)| terms.len()).sum();
    let count_text = if text.is_empty() { format!("{total}") } else { format!("{count} of {total}") };
    // The sections closed: the reader's while no search is on, and those closed since the text last changed while one is
    let closing = if text.is_empty() { collapsed } else { searching };
    let closed = closing.read().clone();
    let names: BTreeSet<String> = shown.iter().map(|(name, _)| name.clone()).collect();
    let mut all = closing;
    let mut none = closing;
    rsx! {
        article { class: "glossary",
            div { class: "sh-head",
                div { class: "kindline",
                    {glossary_tile()}
                    span { "Glossary" }
                    span { class: "file", "{file}" }
                }
                h1 { span { "Glossary" } }
            }
            p { class: "sh-desc", "{SENTENCE}" }
            div { class: "gl-bar",
                label { class: if typed.is_empty() { "sh-find" } else { "sh-find has" },
                    {icon("filter")}
                    input {
                        r#type: "text",
                        placeholder: "Find a term by its name or a word of its entry",
                        value: "{typed}",
                        oninput: move |event| {
                            find.set(event.value());
                            searching.set(BTreeSet::new());
                        },
                        onkeydown: move |event| {
                            if event.key() == Key::Escape {
                                find.set(String::new());
                                searching.set(BTreeSet::new());
                            }
                        },
                    }
                    span { class: "n", "{count_text}" }
                    if !typed.is_empty() {
                        button {
                            class: "sh-iconbtn x",
                            title: "Clear",
                            onclick: move |_| {
                                find.set(String::new());
                                searching.set(BTreeSet::new());
                            },
                            {icon("close")}
                        }
                    }
                }
                button { class: "sh-btn", title: "Collapse every section", onclick: move |_| all.set(names.clone()), "Collapse all" }
                button { class: "sh-btn", title: "Expand every section", onclick: move |_| none.set(BTreeSet::new()), "Expand all" }
            }
            if shown.is_empty() {
                p { class: "status", "None." }
            }
            for (name, terms) in shown {
                {section_view(&model, state, &name, &terms, closed.contains(&name), closing, &text)}
            }
        }
    }
}

/// A section of the glossary: its band, with its twisty, its kind tile, its name, and the count of its terms shown, which a click, Enter,
/// or Space collapses or expands; then, open, its terms.
fn section_view(model: &Model, state: State, name: &str, terms: &[&Term], closed: bool, closing: Signal<BTreeSet<String>>, text: &str) -> Element {
    let (code, kind) = if name == PRODUCT_SECTION { ("PRD", "The product as a whole") } else { ("CTX", "A context") };
    let count = terms.len();
    let twisty = if closed { "twisty" } else { "twisty-open" };
    let class = if closed { "gl-sec closed" } else { "gl-sec" };
    let (clicked, keyed) = (name.to_string(), name.to_string());
    let toggle = move |name: &str| {
        let mut closing = closing;
        let mut set = closing.write();
        if !set.remove(name) {
            set.insert(name.to_string());
        }
    };
    rsx! {
        section { key: "{name}", class: "{class}",
            h2 {
                class: "gl-head",
                role: "button",
                tabindex: "0",
                "aria-expanded": "{!closed}",
                onclick: move |_| toggle(&clicked),
                onkeydown: move |event| {
                    if event.key() == Key::Enter || event.key() == Key::Character(" ".to_string()) {
                        event.prevent_default();
                        toggle(&keyed);
                    }
                },
                span { class: "tw", {icon(twisty)} }
                span { class: "sh-kind product", title: "{kind}", "{code}" }
                span { class: "nm", {highlighted(name, text)} }
                span { class: "sh-count", "{count}" }
            }
            if !closed {
                dl { class: "gl-terms",
                    for term in terms.iter() {
                        {term_view(model, state, term, text)}
                    }
                }
            }
        }
    }
}

/// A term: its name on a line of its own, above its entry, a definition with its source, the link of the item it names, or an open
/// question, `// TODO`, marked as one.
fn term_view(model: &Model, state: State, term: &Term, text: &str) -> Element {
    let lines = entry_lines(term);
    rsx! {
        div { key: "{term.anchor}", id: "{term.anchor}", class: "gl-term",
            dt { {highlighted(&term.name, text)} }
            dd {
                for (position, line) in lines.into_iter().enumerate() {
                    {entry_line(model, state, position, &line, text)}
                }
            }
        }
    }
}

/// A line of an entry, its links opening the items they name, and the text searched marked; an open question with who answers it.
fn entry_line(model: &Model, state: State, position: usize, line: &str, text: &str) -> Element {
    if let Some(rest) = line.strip_prefix("// TODO") {
        let todo = parse_todo(rest);
        let who = todo.who.map(|who| format!("({who})")).unwrap_or_default();
        let proposed = todo.proposed.unwrap_or_default();
        return rsx! {
            p { key: "{position}", class: "gl-entry",
                span { class: "todo", "// TODO{who}:" }
                " "
                {marked(model, state, &todo.question, text)}
                if !proposed.is_empty() {
                    span { class: "proposed", " Proposed: " }
                    {marked(model, state, &proposed, text)}
                }
            }
        };
    }
    rsx! {
        p { key: "{position}", class: "gl-entry", {marked(model, state, line, text)} }
    }
}

/// A text of the specification with its links, and the text searched marked in its plain parts.
fn marked(model: &Model, state: State, line: &str, text: &str) -> Element {
    if text.is_empty() {
        return rich(model, state, line);
    }
    rsx! {
        for (position, segment) in segments(model, line).into_iter().enumerate() {
            match segment {
                Segment::Text(plain) => rsx! { span { key: "{position}", {highlighted(&plain, text)} } },
                other => segment_view(model, state, position, other),
            }
        }
    }
}

/// The lines of the entry of a term, a paragraph each, without the link definitions that end the file, which the last term would hold.
fn entry_lines(term: &Term) -> Vec<String> {
    let mut paragraphs: Vec<String> = Vec::new();
    let mut open = false;
    for line in &term.entry {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            open = false;
        } else if !(trimmed.starts_with('[') && trimmed.contains("]: ")) {
            match paragraphs.last_mut() {
                Some(last) if open && !trimmed.starts_with("// TODO") => {
                    last.push(' ');
                    last.push_str(trimmed);
                }
                _ => paragraphs.push(trimmed.to_string()),
            }
            open = true;
        }
    }
    paragraphs
}
