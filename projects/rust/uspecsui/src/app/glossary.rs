//! The page of the glossary of a product, `glossary.md`: its terms by section, `## Product` first, then a section per context, each a
//! heading that sticks under the search at the top of the page and collapses, by a click or all at once, over a table, Term and
//! Definition, a term a row, as the tables of an item page; and a search over the names and the entries of the terms, which opens the
//! sections that hold the text. A glossary that takes the glossary of an ExternalSpec whole shows the sections and the terms of that one,
//! with where they come from under its description, its sections with plain headings, as they name no context (Glossary-BR-3).

use super::*;
use uspecs_model::question::opens_question;
use uspecs_model::{Glossary, Term};

/// What `## Contents` of the root says of the glossary, as the checker writes it.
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
    // An open question of a term, picked in the panel or on the Product page, or a term or a section that an inline link names: its
    // section opened, and the search cleared, so that it shows for `scroll_to`
    let prefix = format!("{product}:{GLOSSARY}#");
    let (marks, marked_in) = (prefix.clone(), product.clone());
    use_effect(move || {
        let focus = state.todo_focus.read().clone();
        if let Some(anchor) = focus.as_ref().and_then(|(holder, _)| holder.strip_prefix(marks.as_str())) {
            reveal(state, &marked_in, anchor, find, searching, collapsed);
        }
    });
    let (links, linked_in) = (prefix.clone(), product.clone());
    use_effect(move || {
        let at = state.glossary_at.read().clone();
        if let Some(anchor) = at.as_deref().and_then(|place| place.strip_prefix(links.as_str())) {
            reveal(state, &linked_in, anchor, find, searching, collapsed);
        }
    });
    let focused: Option<(String, usize)> = state.todo_focus.read().as_ref().and_then(|(holder, n)| holder.strip_prefix(prefix.as_str()).map(|anchor| (anchor.to_string(), *n)));
    // The term that an inline link opened the glossary at, marked
    let linked: Option<String> = state.glossary_at.read().as_deref().and_then(|place| place.strip_prefix(prefix.as_str())).map(str::to_string);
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
    let matching = |term: &Term| text.is_empty() || term.name.to_lowercase().contains(&text) || shown_lines(glossary, term).iter().any(|line| plain(&model, line).to_lowercase().contains(&text));
    let shown: Vec<(String, Vec<&Term>)> =
        sections.iter().map(|(name, terms)| (name.clone(), terms.iter().copied().filter(|term| matching(term)).collect::<Vec<&Term>>())).filter(|(_, terms)| !terms.is_empty()).collect();
    let count: usize = shown.iter().map(|(_, terms)| terms.len()).sum();
    let count_text = if text.is_empty() { format!("{total}") } else { format!("{count} of {total}") };
    // The sections closed: the reader's while no search is on, and those closed since the text last changed while one is
    let closing = if text.is_empty() { collapsed } else { searching };
    let closed = closing.read().clone();
    let names: BTreeSet<String> = shown.iter().map(|(name, _)| name.clone()).collect();
    // Collapse all while a section shown is open, or Expand all while every one is folded: one icon, which swaps
    let folded = !names.is_empty() && names.is_subset(&closed);
    let (toggle, label) = if folded { ("expand-all", "Expand all sections") } else { ("collapse-all", "Collapse all sections") };
    let mut all = closing;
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
            if let Some(taken) = glossary.taken.as_ref() {
                p { class: "sh-desc", if taken.description.is_empty() { "{SENTENCE}" } else { "{taken.description}" } }
                p { class: "gl-taken",
                    "From "
                    {marked(&model, state, &format!("[{}]({})", lowered(&taken.text), taken.target), "")}
                }
            } else {
                p { class: "sh-desc", "{SENTENCE}" }
            }
            div { class: "gl-bar",
                label { class: if typed.is_empty() { "sh-find" } else { "sh-find has" },
                    {icon("filter")}
                    input {
                        r#type: "text",
                        placeholder: "Find a term by its name or a word of its definition",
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
                button {
                    class: "sh-iconbtn",
                    title: "{label}",
                    aria_label: "{label}",
                    onclick: move |_| all.set(if folded { BTreeSet::new() } else { names.clone() }),
                    {icon(toggle)}
                }
            }
            if shown.is_empty() {
                p { class: "status", "None." }
            }
            for (name, terms) in shown {
                {section_view(&model, state, &name, &terms, closed.contains(&name), closing, &text, focused.as_ref(), linked.as_deref())}
            }
        }
    }
}

/// A section of the glossary: its heading, with its twisty, its kind tile, its name, and the count of its terms shown, which a click
/// collapses or expands, or Enter or Space on its twisty, but on its name, a link to the page of its context, or to the Product page;
/// then, open, the table of its terms, Term and Definition, the mark of an open question picked in the panel marked, by the anchor of its
/// term and its place among the marks of the term, and the term that an inline link opened the glossary at marked, by its anchor.
#[allow(clippy::too_many_arguments)]
fn section_view(
    model: &Model,
    state: State,
    name: &str,
    terms: &[&Term],
    closed: bool,
    closing: Signal<BTreeSet<String>>,
    text: &str,
    focused: Option<&(String, usize)>,
    linked: Option<&str>,
) -> Element {
    let (code, kind) = if name == PRODUCT_SECTION { ("PRD", "The product as a whole") } else { ("CTX", "A context") };
    // A section of a glossary taken whole names no context, and has a plain heading
    let taken = model.glossary.as_ref().is_some_and(|glossary| glossary.taken.is_some());
    // Its heading, by the anchor of the `##` of the section, which an inline link scrolls to
    let id = model.glossary.as_ref().and_then(|glossary| glossary.sections.iter().find(|(section, _)| section == name)).map_or_else(String::new, |(_, anchor)| glossary_id(anchor));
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
    let action = if closed { "Expand" } else { "Collapse" };
    // The page that the name opens: the Product page, or the page of the context that the section names, as every section but Product
    // does (Glossary-BR-1); a name that names no context is no link
    let target: Option<(Page, String)> = if taken {
        None
    } else if name == PRODUCT_SECTION {
        Some((Page::Product(name_of(model)), "Open the Product page".to_string()))
    } else {
        model.items.iter().position(|item| item.kind == Kind::Context && item.id == name).map(|index| {
            let title = model.items[index].name.as_ref().map_or_else(|| format!("Open the context {name}"), |named| format!("Open the context {name}: {named}"));
            (page_of(model, index), title)
        })
    };
    let label = match target {
        Some((page, title)) => {
            let pressed = page.clone();
            rsx! {
                a {
                    class: "nm gl-open",
                    tabindex: "0",
                    title: "{title}",
                    onclick: move |event| {
                        event.stop_propagation();
                        state.click(&event, page.clone());
                    },
                    onkeydown: move |event| {
                        if event.key() == Key::Enter {
                            event.prevent_default();
                            state.open(pressed.clone());
                        }
                    },
                    {highlighted(name, text)}
                }
            }
        }
        None => rsx! { span { class: "nm", {highlighted(name, text)} } },
    };
    rsx! {
        section { key: "{name}", class: "{class}",
            h2 { class: "gl-head", id: "{id}", onclick: move |_| toggle(&clicked),
                span {
                    class: "tw",
                    role: "button",
                    tabindex: "0",
                    title: "{action} the section",
                    "aria-expanded": "{!closed}",
                    onkeydown: move |event| {
                        if event.key() == Key::Enter || event.key() == Key::Character(" ".to_string()) {
                            event.prevent_default();
                            toggle(&keyed);
                        }
                    },
                    {icon(twisty)}
                }
                if !taken {
                    span { class: "sh-kind product", title: "{kind}", "{code}" }
                }
                {label}
                span { class: "sh-count", "{count}" }
            }
            if !closed {
                table { class: "sh-links gl-table",
                    colgroup {
                        col { class: "gl-name-col" }
                        col {}
                    }
                    thead {
                        tr {
                            th { "Term" }
                            th { "Definition" }
                        }
                    }
                    tbody {
                        for term in terms.iter() {
                            {term_view(model, state, term, text, focused.filter(|(anchor, _)| *anchor == term.anchor).map(|(_, n)| *n), linked == Some(term.anchor.as_str()))}
                        }
                    }
                }
            }
        }
    }
}

/// A term, a row: its name in a column of its own, and its entry beside it, a definition with its source, the link of the item it names,
/// or an open question, `// TODO`, marked as one, and the one picked in the panel, the `focus`-th, marked as picked; the whole row marked
/// when an inline link opened the glossary at the term, `linked`.
fn term_view(model: &Model, state: State, term: &Term, text: &str, focus: Option<usize>, linked: bool) -> Element {
    // Each line with whether it is the mark picked, by its place among the marks of the term
    let mut marks = 0;
    let Some(glossary) = model.glossary.as_ref() else {
        return rsx! {};
    };
    let lines: Vec<(String, bool)> = shown_lines(glossary, term)
        .into_iter()
        .map(|line| {
            let mark = line.starts_with("// TODO");
            let picked = mark && focus == Some(marks);
            marks += usize::from(mark);
            (line, picked)
        })
        .collect();
    let id = glossary_id(&term.anchor);
    // A term of an external glossary, its entry the link of its heading there alone (Term-BR-4): its definition read from there
    let external = match lines.as_slice() {
        [(line, _)] if glossary.taken.is_none() => external_definition(model, line),
        _ => None,
    };
    rsx! {
        tr { key: "{term.anchor}", id: "{id}", class: if linked { "linked" } else { "" },
            td { class: "gl-name", {highlighted(&term.name, text)} }
            td { class: "gl-def",
                if let Some((definition, source)) = external {
                    for (position, paragraph) in definition.into_iter().enumerate() {
                        p { key: "{position}", class: "gl-entry", {highlighted(&paragraph, text)} }
                    }
                    p { class: "gl-entry gl-source",
                        "From the glossary of {source}: "
                        {marked(model, state, &lines[0].0, text)}
                    }
                } else {
                    for (position, (line, picked)) in lines.into_iter().enumerate() {
                        {entry_line(model, state, position, &line, text, picked)}
                    }
                }
            }
        }
    }
}

/// The definition of a term of an external glossary, whose entry is the link of its heading there alone, `[Name](<path>/glossary.md#anchor)`,
/// a path relative to the glossary in the same repository (Term-BR-4): the paragraphs under that heading, up to the next heading, their
/// links shown by their text; and the name of the folder of that glossary, which says where it comes from. None for a URL, or a heading
/// that it does not have.
fn external_definition(model: &Model, line: &str) -> Option<(Vec<String>, String)> {
    let target = line.trim().strip_prefix('[')?.split_once("](")?.1.strip_suffix(')')?;
    let (path, anchor) = target.split_once('#')?;
    if path.contains("://") || !path.ends_with("glossary.md") {
        return None;
    }
    let glossary = model.glossary.as_ref()?;
    let own = model.root.join(&model.files[glossary.file]);
    let file = own.parent()?.join(path);
    let text = std::fs::read_to_string(&file).ok()?;
    let mut paragraphs: Vec<String> = Vec::new();
    let mut inside = false;
    let mut open = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(title) = trimmed.strip_prefix('#').map(|rest| rest.trim_start_matches('#').trim()) {
            if inside {
                break;
            }
            inside = uspecs_model::slug(title) == anchor;
            continue;
        }
        if !inside || (trimmed.starts_with('[') && trimmed.contains("]: ")) {
            continue;
        }
        if trimmed.is_empty() {
            open = false;
            continue;
        }
        let plain = link_texts(trimmed).replace('`', "");
        match paragraphs.last_mut() {
            Some(last) if open => {
                last.push(' ');
                last.push_str(&plain);
            }
            _ => paragraphs.push(plain),
        }
        open = true;
    }
    let source = file.parent()?.file_name()?.to_string_lossy().into_owned();
    (!paragraphs.is_empty()).then_some((paragraphs, source))
}

/// A text of Markdown with each link by its text alone: `[text](target)`, `[text][label]`, and `[text]`.
fn link_texts(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            out.push_str(&rest[open..]);
            return out;
        };
        out.push_str(&after[..close]);
        rest = &after[close + 1..];
        for (start, end) in [('(', ')'), ('[', ']')] {
            if rest.starts_with(start) {
                if let Some(stop) = rest.find(end) {
                    rest = &rest[stop + 1..];
                }
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A line of an entry, its links opening the items they name, and the text searched marked; an open question with who answers it,
/// marked when the panel picked it.
fn entry_line(model: &Model, state: State, position: usize, line: &str, text: &str, picked: bool) -> Element {
    if let Some(rest) = line.strip_prefix("// TODO") {
        let todo = parse_todo(rest);
        let who = todo.who.map(|who| format!("({who})")).unwrap_or_default();
        let kind = todo.kind.unwrap_or_default();
        let proposed = todo.proposed.unwrap_or_default();
        return rsx! {
            p { key: "{position}", class: if picked { "gl-entry focus" } else { "gl-entry" }, id: if picked { "todo-focus" } else { "" },
                span { class: "todo", "// TODO{who}:" }
                if !kind.is_empty() { span { class: "todo", " {kind}:" } }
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

/// A text of the glossary with its links, its inline links resolved from the glossary, and the text searched marked in its plain parts.
fn marked(model: &Model, state: State, line: &str, text: &str) -> Element {
    let from = model.glossary.as_ref().map_or(0, |glossary| glossary.file);
    if text.is_empty() {
        return rich(model, state, from, line);
    }
    rsx! {
        for (position, segment) in segments(model, line).into_iter().enumerate() {
            match segment {
                Segment::Text(plain) => rsx! { span { key: "{position}", {highlighted(&plain, text)} } },
                other => segment_view(model, state, from, position, other),
            }
        }
    }
}

/// The key of a term in `State::todo_focus`, as a term is no item: the glossary of its product, then its anchor, e.g. `shop:glossary#course`.
pub(super) fn term_holder(model: &Model, term: &Term) -> String {
    glossary_place(&name_of(model), &term.anchor)
}

/// The name of the section that a term or a section of the glossary is in, by its anchor; none for an anchor of neither.
fn section_at(glossary: &Glossary, anchor: &str) -> Option<String> {
    match glossary.terms.iter().find(|term| term.anchor == anchor) {
        Some(term) => Some(term.section.clone().unwrap_or_default()),
        None => glossary.sections.iter().find(|(_, heading)| heading == anchor).map(|(name, _)| name.clone()),
    }
}

/// Shows a term or a section of the glossary of a product, by its anchor: the search cleared, and its section open, so that `scroll_to`
/// finds it on the page.
fn reveal(state: State, product: &str, anchor: &str, mut find: Signal<String>, mut searching: Signal<BTreeSet<String>>, mut collapsed: Signal<BTreeSet<String>>) {
    let section: Option<String> = {
        let hub = state.hub.peek();
        hub.as_ref().and_then(|hub| hub.product(product)).and_then(|model| model.glossary.as_ref()).and_then(|glossary| section_at(glossary, anchor))
    };
    let Some(section) = section else {
        return;
    };
    if !find.peek().is_empty() {
        find.set(String::new());
        searching.set(BTreeSet::new());
    }
    if collapsed.peek().contains(&section) {
        collapsed.write().remove(&section);
    }
}

/// A link to an open question of a term, by the place of the term in the glossary, as the chip of an item links its page: the tile of
/// the glossary and the name of the term; a click opens the glossary at the `n`-th mark of the term, its section open.
pub(super) fn term_chip(model: &Model, state: State, term: usize, n: usize) -> Element {
    let Some(term) = model.glossary.as_ref().and_then(|glossary| glossary.terms.get(term)) else {
        return rsx! {};
    };
    let holder = term_holder(model, term);
    let page = collection_page_of(model, GLOSSARY);
    let name = term.name.clone();
    let mut focus = state.todo_focus;
    rsx! {
        a {
            class: "chip",
            title: "The term {name} of the glossary",
            onclick: move |event| {
                focus.set(Some((holder.clone(), n)));
                state.click(&event, page.clone());
                scroll_to("todo-focus");
            },
            {glossary_tile()}
            span { class: "sh-ref", "{name}" }
        }
    }
}

/// The lines of the entry of a term as the page shows them: of a glossary taken whole, each link by its text alone, as its targets are
/// relative to the file taken, not to the glossary of the product, and would open nothing right.
fn shown_lines(glossary: &Glossary, term: &Term) -> Vec<String> {
    let lines = entry_lines(term);
    if glossary.taken.is_none() {
        return lines;
    }
    lines.iter().map(|line| link_texts(line)).collect()
}

/// A text with its first letter in lowercase, for the text of a link within a sentence, e.g. `the glossary of uspecs-specshub`.
fn lowered(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| first.to_lowercase().chain(chars).collect())
}

/// The lines of the entry of a term, a paragraph each, without the link definitions that end the file, which the last term would hold,
/// and without its open questions and decisions, the alerts that `term_view` draws as boxes.
fn entry_lines(term: &Term) -> Vec<String> {
    let mut paragraphs: Vec<String> = Vec::new();
    let mut open = false;
    let mut alert = false;
    for (at, line) in term.entry.iter().enumerate() {
        let trimmed = line.trim();
        alert = if alert { trimmed.starts_with('>') } else { opens_question(&term.entry[at..]) };
        if alert || trimmed.is_empty() {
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
