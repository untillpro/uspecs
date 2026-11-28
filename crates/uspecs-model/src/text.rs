//! A text of a specification cut into what a view shows: plain text, code, links to items, and links to pages outside.

use crate::md::{label_spans, INLINE_LINK};
use crate::model::Model;

#[derive(Clone, Debug, PartialEq)]
pub enum Segment {
    Text(String),
    Code(String),
    /// A link to an item, by its label; the target is none when the label names no item.
    Link { text: String, code: bool, target: Option<usize> },
    External { text: String, url: String },
}

pub fn segments(model: &Model, text: &str) -> Vec<Segment> {
    let mut marks: Vec<(usize, usize, Segment)> = label_spans(text)
        .into_iter()
        .map(|(start, end, label)| {
            let segment = Segment::Link { text: label.trim_matches('`').to_string(), code: label.starts_with('`'), target: model.resolve(label) };
            (start, end, segment)
        })
        .collect();
    for caps in INLINE_LINK.captures_iter(text) {
        let whole = caps.get(0).expect("group 0");
        if !marks.iter().any(|(start, end, _)| *start < whole.end() && whole.start() < *end) {
            marks.push((whole.start(), whole.end(), Segment::External { text: caps[1].to_string(), url: caps[2].to_string() }));
        }
    }
    marks.sort_by_key(|(start, _, _)| *start);
    let mut result = Vec::new();
    let mut position = 0;
    for (start, end, segment) in marks {
        if start < position {
            continue;
        }
        plain(&text[position..start], &mut result);
        result.push(segment);
        position = end;
    }
    plain(&text[position..], &mut result);
    result
}

/// Plain text, with its words in backticks as code.
fn plain(text: &str, result: &mut Vec<Segment>) {
    let mut rest = text;
    while let Some(open) = rest.find('`') {
        let Some(close) = rest[open + 1..].find('`') else { break };
        if open > 0 {
            result.push(Segment::Text(rest[..open].to_string()));
        }
        result.push(Segment::Code(rest[open + 1..open + 1 + close].to_string()));
        rest = &rest[open + 2 + close..];
    }
    if !rest.is_empty() {
        result.push(Segment::Text(rest.to_string()));
    }
}
