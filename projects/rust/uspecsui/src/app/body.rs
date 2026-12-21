//! The body of an item on its page, after its fields, under no heading of its own: its paragraphs, lists, tables, fenced code, quotes, and
//! open questions and decisions, each a box of its own, as the parser keeps them, each text drawn by `segments`, as the rest of the page, its
//! links opening their items, its inline links what they name, from the file of the item, and each `// TODO` mark of before 0.35 in it
//! marked as an open question.

use super::*;
use uspecs_model::{Block, ListItem};

/// The body of an item, of the file `from`, by its index in `Model::files`; nothing when it has none.
pub(super) fn body_view(model: &Model, state: State, from: usize, blocks: &[Block]) -> Element {
    if blocks.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "sh-body",
            for (position, block) in blocks.iter().enumerate() {
                {block_view(model, state, from, position, block)}
            }
        }
    }
}

/// The rows of the tables of a body, the header rows not among them: the rows of a Lookup.
pub(super) fn body_rows(blocks: &[Block]) -> usize {
    blocks.iter().map(|block| if let Block::Table { rows, .. } = block { rows.len() } else { 0 }).sum()
}

/// A block: a paragraph, as the description of the item; a list, of bullets or numbered, its entries each with what is indented under
/// it; a table, as the tables of the page, its header row as its header; a fenced block of code, as written, but one of `mermaid`
/// drawn as its diagram; a quote, its blocks within it; or an open question or a decision, a box of its own, marked when the panel picked
/// it.
fn block_view(model: &Model, state: State, from: usize, position: usize, block: &Block) -> Element {
    match block {
        Block::Paragraph(text) => rsx! {
            p { key: "{position}", class: "sh-desc", {inline(model, state, from, text)} }
        },
        Block::List { ordered: true, items } => rsx! {
            ol { key: "{position}", class: "bullets",
                for (at, item) in items.iter().enumerate() {
                    {item_view(model, state, from, at, item)}
                }
            }
        },
        Block::List { ordered: false, items } => rsx! {
            ul { key: "{position}", class: "bullets",
                for (at, item) in items.iter().enumerate() {
                    {item_view(model, state, from, at, item)}
                }
            }
        },
        Block::Table { head, rows } => rsx! {
            div { key: "{position}", class: "sh-body-table",
                table { class: "sh-links",
                    if !head.is_empty() {
                        thead {
                            tr {
                                for (at, cell) in head.iter().enumerate() {
                                    th { key: "{at}", {inline(model, state, from, cell)} }
                                }
                            }
                        }
                    }
                    tbody {
                        for (line, row) in rows.iter().enumerate() {
                            tr { key: "{line}",
                                for (at, cell) in row.iter().enumerate() {
                                    td { key: "{at}", {inline(model, state, from, cell)} }
                                }
                            }
                        }
                    }
                }
            }
        },
        Block::Code { info, lines } if is_diagram(info) => diagram_view(position, &lines.join("\n"), None),
        Block::Code { info, lines } => {
            let text = lines.join("\n");
            rsx! {
                pre { key: "{position}", class: "sh-code", title: "{info}", "{text}" }
            }
        }
        Block::Quote(inner) => rsx! {
            blockquote { key: "{position}",
                for (at, block) in inner.iter().enumerate() {
                    {block_view(model, state, from, at, block)}
                }
            }
        },
        Block::Question(question) => {
            let focused = question.id.is_some() && focused_id(model, state) == question.id;
            question_box(question, &position.to_string(), focused, &|text: &str| rich(model, state, from, text))
        }
    }
}

/// The ID of the open question that the panel picked last, when it is one of this product, as the item that holds it keeps it.
fn focused_id(model: &Model, state: State) -> Option<String> {
    let (holder, n) = state.todo_focus.read().clone()?;
    let (product, qid) = hub::split(&holder);
    if product != name_of(model) {
        return None;
    }
    let index = *model.by_qid.get(qid)?;
    model.items[index].questions.get(n)?.id.clone()
}

/// An entry of a list, and the blocks indented under it, such as a list within it.
fn item_view(model: &Model, state: State, from: usize, at: usize, item: &ListItem) -> Element {
    rsx! {
        li { key: "{at}",
            {inline(model, state, from, &item.text)}
            for (position, block) in item.children.iter().enumerate() {
                {block_view(model, state, from, position, block)}
            }
        }
    }
}

/// A text of the body, or of a step of a path, its links opening their items; each `// TODO` mark in it, and what follows it, marked as
/// an open question, with who answers it and its proposed answer, as the item counts the marks of its lines.
pub(super) fn inline(model: &Model, state: State, from: usize, text: &str) -> Element {
    let mut parts = text.split(TODO);
    let before = parts.next().unwrap_or_default().trim_end().to_string();
    let marks: Vec<Todo> = parts.map(|part| parse_todo(part.trim_matches(|char| char == ' ' || char == ':'))).collect();
    rsx! {
        {rich(model, state, from, &before)}
        for (at, todo) in marks.into_iter().enumerate() {
            {mark_view(model, state, from, at, todo, !before.is_empty())}
        }
    }
}

/// A `// TODO` mark: who answers it, the kind of its semantic problem, its question, and its proposed answer, if any.
fn mark_view(model: &Model, state: State, from: usize, at: usize, todo: Todo, spaced: bool) -> Element {
    let who = todo.who.map(|who| format!("({who})")).unwrap_or_default();
    let kind = todo.kind.unwrap_or_default();
    let question = todo.question;
    let proposed = todo.proposed.unwrap_or_default();
    rsx! {
        span { key: "todo-{at}", class: "sh-mark",
            if spaced || at > 0 { " " }
            span { class: "todo", "{TODO}{who}:" }
            if !kind.is_empty() { span { class: "todo", " {kind}:" } }
            if !question.is_empty() {
                " "
                {rich(model, state, from, &question)}
            }
            if !proposed.is_empty() {
                span { class: "proposed", " Proposed: " }
                {rich(model, state, from, &proposed)}
            }
        }
    }
}

/// The opening of a mark of an open question, as `uspecs.py` finds it in a line.
const TODO: &str = "// TODO";
