//! The Markdown of a file of the specifications hub, as blocks, each text with its links, which open the pages of the files they name.

use super::*;
use uspecs_model::{blocks, Block, ListItem};

/// Lines of Markdown, as blocks: paragraphs, lists, tables, code, quotes, and open questions and decisions, each a box of its own, each
/// text with its links; a `### ` heading in them, such
/// as the diagram of a foundation part under `## Flows`, heads the blocks after it.
pub(super) fn markdown(draw: &Draw, from: &str, lines: &[String]) -> Element {
    if lines.is_empty() {
        return rsx! {};
    }
    let parts = subsections(lines);
    rsx! {
        div { class: "sh-body",
            for (at, (heading, chunk)) in parts.iter().enumerate() {
                div { key: "{at}", class: "sh-subsection",
                    if let Some(heading) = heading {
                        h3 { class: "sh-sub", {text(draw, from, heading)} }
                    }
                    for (position, block) in blocks(chunk).iter().enumerate() {
                        {block_of(draw, from, position, block)}
                    }
                }
            }
        }
    }
}

/// Lines split at their `### ` headings, outside code: the lines before the first, with no heading, then each heading with its lines.
fn subsections(lines: &[String]) -> Vec<(Option<String>, Vec<String>)> {
    let mut found: Vec<(Option<String>, Vec<String>)> = vec![(None, Vec::new())];
    let mut fenced = false;
    for line in lines {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        match line.strip_prefix("### ") {
            Some(heading) if !fenced => found.push((Some(heading.trim().to_string()), Vec::new())),
            _ => {
                if let Some((_, chunk)) = found.last_mut() {
                    chunk.push(line.clone());
                }
            }
        }
    }
    found.retain(|(heading, chunk)| heading.is_some() || chunk.iter().any(|line| !line.trim().is_empty()));
    found
}

fn block_of(draw: &Draw, from: &str, position: usize, block: &Block) -> Element {
    match block {
        Block::Paragraph(line) => rsx! {
            p { key: "{position}", class: "sh-desc", {text(draw, from, line)} }
        },
        Block::List { ordered, items } => {
            let shown: Vec<Element> = items.iter().enumerate().map(|(at, item)| entry_of(draw, from, at, item)).collect();
            if *ordered {
                rsx! { ol { key: "{position}", class: "bullets", {shown.into_iter()} } }
            } else {
                rsx! { ul { key: "{position}", class: "bullets", {shown.into_iter()} } }
            }
        }
        Block::Table { head, rows } => rsx! {
            div { key: "{position}", class: "sh-body-table",
                table { class: "sh-links",
                    if !head.is_empty() {
                        thead {
                            tr {
                                for (at, cell) in head.iter().enumerate() {
                                    th { key: "{at}", {text(draw, from, cell)} }
                                }
                            }
                        }
                    }
                    tbody {
                        for (row_at, row) in rows.iter().enumerate() {
                            tr { key: "{row_at}",
                                for (at, cell) in row.iter().enumerate() {
                                    td { key: "{at}", {text(draw, from, cell)} }
                                }
                            }
                        }
                    }
                }
            }
        },
        Block::Code { info, lines } if is_diagram(info) => diagram_view(position, &lines.join("\n"), draw.nodes),
        Block::Code { info, lines } => {
            let code = lines.join("\n");
            rsx! {
                pre { key: "{position}", class: "sh-code", "data-info": "{info}", code { "{code}" } }
            }
        }
        Block::Quote(inner) => rsx! {
            blockquote { key: "{position}",
                for (at, block) in inner.iter().enumerate() {
                    {block_of(draw, from, at, block)}
                }
            }
        },
        Block::Question(question) => question_box(question, &position.to_string(), false, &|line: &str| text(draw, from, line)),
    }
}

fn entry_of(draw: &Draw, from: &str, at: usize, item: &ListItem) -> Element {
    rsx! {
        li { key: "{at}",
            {text(draw, from, &item.text)}
            for (position, block) in item.children.iter().enumerate() {
                {block_of(draw, from, position, block)}
            }
        }
    }
}

/// A piece of a text: plain, code, or a link, its label and its target.
#[derive(Debug, PartialEq)]
pub(super) enum Piece {
    Plain(String),
    Code(String),
    Link(String, String),
}

/// A text of a file of the specifications hub with no marks of Markdown: code with no backticks, and a link by its label.
pub(in crate::app) fn hub_plain(text: &str) -> String {
    pieces(text)
        .into_iter()
        .map(|piece| match piece {
            Piece::Plain(text) | Piece::Code(text) | Piece::Link(text, _) => text,
        })
        .collect()
}

/// A text with no marks of Markdown, as `hub_plain` has it, and a link by a definition, `[label]`, by its label too, outside code alone,
/// so that `items[0]` stays as written.
pub(in crate::app) fn hub_text(text: &str) -> String {
    pieces(text)
        .into_iter()
        .map(|piece| match piece {
            Piece::Plain(text) => unbracketed(&text),
            Piece::Code(text) | Piece::Link(text, _) => text,
        })
        .collect()
}

/// A plain text with each `[label]` by its label; a footnote, `[^1]`, as written.
fn unbracketed(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('[') {
        out.push_str(&rest[..at]);
        match rest[at + 1..].find(']').map(|end| at + 1 + end) {
            Some(end) if !rest[at + 1..end].contains('[') && !rest[at + 1..end].starts_with('^') => {
                out.push_str(&rest[at + 1..end]);
                rest = &rest[end + 1..];
            }
            _ => {
                out.push('[');
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The pieces of a line of Markdown: code in backticks, and links, `[label](target)`.
pub(super) fn pieces(line: &str) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut plain = String::new();
    let mut rest = line;
    while let Some(char) = rest.chars().next() {
        if char == '`'
            && let Some(end) = rest[1..].find('`')
        {
            if !plain.is_empty() {
                found.push(Piece::Plain(std::mem::take(&mut plain)));
            }
            found.push(Piece::Code(rest[1..1 + end].to_string()));
            rest = &rest[end + 2..];
            continue;
        }
        if char == '['
            && let Some(close) = rest.find("](")
            && let Some(end) = rest[close..].find(')')
        {
            let label = &rest[1..close];
            if !label.contains('[') {
                if !plain.is_empty() {
                    found.push(Piece::Plain(std::mem::take(&mut plain)));
                }
                found.push(Piece::Link(label.to_string(), rest[close + 2..close + end].to_string()));
                rest = &rest[close + end + 1..];
                continue;
            }
        }
        plain.push(char);
        rest = &rest[char.len_utf8()..];
    }
    if !plain.is_empty() {
        found.push(Piece::Plain(plain));
    }
    found
}

/// The link from a file of the specifications hub to another, both from its root.
pub(super) fn relative(from: &str, to: &str) -> String {
    let mut from: Vec<&str> = from.split('/').collect();
    from.pop();
    let to: Vec<&str> = to.split('/').collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<&str> = vec![".."; from.len() - common];
    parts.extend(&to[common..]);
    parts.join("/")
}

/// A path from the root of the specifications hub, with `..` and `.` resolved, for a link of a file.
pub(super) fn resolve(from: &str, target: &str) -> String {
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// The page that a file of the specifications hub is, if any: the Library, a rule set by its index or a topic of it, a deliverable, a project,
/// or a product by its index.
pub(super) fn page_of_file(draw: &Draw, path: &str) -> Option<Page> {
    let workspace = draw.workspace;
    if let Some(library) = &workspace.library
        && let Some(rest) = path.strip_prefix(&format!("{}/", library.folder))
    {
        let parts: Vec<&str> = rest.split('/').collect();
        return match parts.as_slice() {
            ["_index.md"] => Some(Page::Hub("library".to_string())),
            // An origin opens as an item of a product; their index, whose rows the tree shows, has no page
            ["origins", .., file] => {
                let id = file.strip_suffix(".md").filter(|id| library.origin(id).is_some())?;
                library.taker.as_ref().map(|product| Page::Item(format!("{product}:library/{id}")))
            }
            [kind, set, ..] => Some(Page::Hub(format!("library/{kind}/{set}"))),
            [kind] => Some(Page::Hub(format!("library/{kind}"))),
            _ => None,
        };
    }
    if let Some(doc) = workspace.deliverables.iter().find(|doc| doc.path == path) {
        return Some(Page::Hub(format!("deliverable/{}", doc_name(doc))));
    }
    if let Some(project) = workspace.projects.iter().find(|project| project.doc.path == path) {
        return Some(Page::Hub(format!("project/{}", project.name)));
    }
    let full = workspace.root.join(path);
    draw.hub.products.iter().find(|model| full.starts_with(&model.root)).map(|model| Page::Product(name_of(model)))
}

/// A line of text, its code in code, and its links opening the pages they name, a link to the web in the browser of the system.
pub(super) fn text(draw: &Draw, from: &str, line: &str) -> Element {
    let state = draw.state;
    let shown: Vec<Element> = pieces(line)
        .into_iter()
        .enumerate()
        .map(|(position, piece)| match piece {
            Piece::Plain(plain) => rsx! { span { key: "{position}", "{plain}" } },
            Piece::Code(code) => rsx! { code { key: "{position}", "{code}" } },
            Piece::Link(label, target) if target.starts_with("http://") || target.starts_with("https://") => web_link(position, rsx! { "{label}" }, target),
            Piece::Link(label, target) => {
                let path = resolve(from, target.split('#').next().unwrap_or_default());
                match page_of_file(draw, &path) {
                    Some(page) => rsx! {
                        a { key: "{position}", class: "link", title: "{path}", onclick: move |event| state.click(&event, page.clone()), "{label}" }
                    },
                    None => rsx! { span { key: "{position}", class: "unlinked", title: "{path}", "{label}" } },
                }
            }
        })
        .collect();
    rsx! {
        {shown.into_iter()}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_subsections() {
        let lines: Vec<String> = ["Lead.", "```mermaid", "### not a heading", "```", "### Window", "What it is."].iter().map(|line| line.to_string()).collect();
        let parts = subsections(&lines);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].0, None);
        assert_eq!(parts[0].1.len(), 4);
        assert_eq!(parts[1].0.as_deref(), Some("Window"));
    }

    #[test]
    fn markdown_pieces() {
        assert_eq!(
            pieces("a `b` [c](d.md) e"),
            vec![Piece::Plain("a ".into()), Piece::Code("b".into()), Piece::Plain(" ".into()), Piece::Link("c".into(), "d.md".into()), Piece::Plain(" e".into())]
        );
        assert_eq!(resolve("specs/library/_index.md", "code-rules/default/_index.md"), "specs/library/code-rules/default/_index.md");
        assert_eq!(resolve("specs/deliverables/u.md", "../projects/u/u.md"), "specs/projects/u/u.md");
        assert_eq!(relative("specs/projects/u/u.md", "specs/deliverables/u.md"), "../../deliverables/u.md");
    }
}
