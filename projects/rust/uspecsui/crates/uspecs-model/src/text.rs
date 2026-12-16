//! A text of a specification cut into what a view shows: plain text, code, links to items, and inline links, to pages outside or to
//! files of the specification; and the parts of a `// TODO` mark.

use std::sync::LazyLock;

use regex::Regex;

use crate::md::{label_spans, INLINE_LINK};
use crate::model::Model;

// Who answers a `// TODO` mark, at the start of its text, e.g. `([Maxim]): `, and where its proposed answer starts, as uspecs.py has them
static WHO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\(\[([^\]\[`]+)\]\):?\s*").expect("a valid pattern"));
// The kind of the semantic problem that a mark asks about, after who answers it, one of `ProblemKind` of the format, e.g. `gap: `
static KIND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(contradiction|ambiguity|vagueness|gap):\s*").expect("a valid pattern"));
static PROPOSED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\bProposed:\s*").expect("a valid pattern"));

// An attribute, `name: type`, its mark after its name, as uspecs.py has it; what its type starts with: links joined by `|`, a built-in
// type, whose end the code checks, since the regex crate cannot look ahead, or `one of` with its values, links or words in backticks
static ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([a-z][a-z0-9_]*)([?+*]?):(?: (.*))?$").expect("a valid pattern"));
static LEADING_LABELS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[`[^`\]]+`\](?: \| \[`[^`\]]+`\])*").expect("a valid pattern"));
static BUILT_IN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:(?:string|text)\(\d+\)|(?:image|file)\(\d+(?:\.\d+)? ?(?:KB|MB|GB)\)|integer|decimal|bool|datetime|date|time|duration)").expect("a valid pattern")
});
static VALUES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^one of (?:\[`[^`\]]+`\]|`[^`]+`)(?:, (?:\[`[^`\]]+`\]|`[^`]+`))*").expect("a valid pattern"));

/// An attribute of a model element, a sub-bullet of its `fields`, as the uspecs-specshub skill writes it: its name; its mark, how many values
/// it holds, `?` one or none, `+` one or more, `*` any number, none for exactly one; what it holds, its type, which comes first: links
/// joined by `|`, a built-in type, or `one of` with its values, none for an inline ValueObject; and the words after it, its note.
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub mark: Option<char>,
    pub holds: String,
    pub note: String,
}

/// The parts of an attribute, e.g. ``branding?: [`Branding`], an override of the one of its tenant``; none for a text that is not one.
pub fn attribute(text: &str) -> Option<Attribute> {
    let caps = ATTRIBUTE.captures(text)?;
    let rest = caps.get(3).map_or("", |rest| rest.as_str()).trim();
    let (holds, note) = rest.split_at(type_end(rest));
    let note = note.trim_start_matches([',', ';', ':']).trim();
    Some(Attribute { name: caps[1].to_string(), mark: caps[2].chars().next(), holds: holds.trim().to_string(), note: note.to_string() })
}

/// Where the type at the start of the text of an attribute ends; at its start, when it starts with no type.
fn type_end(text: &str) -> usize {
    if let Some(values) = VALUES.find(text) {
        return values.end();
    }
    if let Some(labels) = LEADING_LABELS.find(text) {
        return labels.end();
    }
    if let Some(built_in) = BUILT_IN.find(text)
        && text[built_in.end()..].chars().next().is_none_or(|next| next == ',' || next == ';' || next.is_whitespace())
    {
        return built_in.end();
    }
    if text.starts_with("one of ") { "one of".len() } else { 0 }
}

/// A `// TODO` mark: the Stakeholder who answers it, the kind of its semantic problem, none in a mark of before 0.32, the question, and its proposed answer, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct Todo {
    pub who: Option<String>,
    pub kind: Option<String>,
    pub question: String,
    pub proposed: Option<String>,
}

/// The parts of the text of a `// TODO` mark, as an item keeps it, e.g. `([Maxim]): gap: which order type? Proposed: EatIn`.
pub fn todo(text: &str) -> Todo {
    let (who, rest) = match WHO.captures(text) {
        Some(caps) => (Some(caps[1].to_string()), &text[caps.get(0).expect("group 0").end()..]),
        None => (None, text),
    };
    let (kind, rest) = match KIND.captures(rest) {
        Some(caps) => (Some(caps[1].to_string()), &rest[caps.get(0).expect("group 0").end()..]),
        None => (None, rest),
    };
    match PROPOSED.find(rest) {
        Some(found) => Todo { who, kind, question: rest[..found.start()].trim().to_string(), proposed: Some(rest[found.end()..].trim().to_string()) },
        None => Todo { who, kind, question: rest.trim().to_string(), proposed: None },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_parts() {
        let parsed = todo("([Maxim]): which order type for VAT? Proposed: EatIn");
        assert_eq!(parsed, Todo { who: Some("Maxim".into()), kind: None, question: "which order type for VAT?".into(), proposed: Some("EatIn".into()) });
        assert_eq!(todo("open").who, None);
    }

    #[test]
    fn attribute_parts() {
        let parts = |text: &str| attribute(text).map(|found| (found.name, found.mark, found.holds, found.note));
        let owned = |name: &str, mark: Option<char>, holds: &str, note: &str| Some((name.to_string(), mark, holds.to_string(), note.to_string()));
        assert_eq!(parts("tenant: [`Tenant`]"), owned("tenant", None, "[`Tenant`]", ""));
        assert_eq!(parts("branding?: [`Branding`], an override of the one of its tenant"), owned("branding", Some('?'), "[`Branding`]", "an override of the one of its tenant"));
        assert_eq!(parts("venue_url: string(100), `order.example.com/x`, unique"), owned("venue_url", None, "string(100)", "`order.example.com/x`, unique"));
        assert_eq!(
            parts("channels*: one of [`Kiosk`], [`TableQR`], the channels it offers"),
            owned("channels", Some('*'), "one of [`Kiosk`], [`TableQR`]", "the channels it offers")
        );
        assert_eq!(parts("font: one of `Clean`, `Classic`"), owned("font", None, "one of `Clean`, `Classic`", ""));
        assert_eq!(parts("source: one of [`Kiosk`], [`POS`]: a channel, or the POS itself"), owned("source", None, "one of [`Kiosk`], [`POS`]", "a channel, or the POS itself"));
        assert_eq!(parts("payer: [`TableGuest`] | [`Staff`], who pays it"), owned("payer", None, "[`TableGuest`] | [`Staff`]", "who pays it"));
        assert_eq!(parts("slot_max?: integer, 1 or more"), owned("slot_max", Some('?'), "integer", "1 or more"));
        assert_eq!(parts("at: datetime"), owned("at", None, "datetime", ""));
        assert_eq!(parts("vat*: one per VAT rate"), owned("vat", Some('*'), "", "one per VAT rate"));
        assert_eq!(parts("timeout: timezone of the venue"), owned("timeout", None, "", "timezone of the venue"));
        assert_eq!(parts("Not an attribute"), None);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Segment {
    Text(String),
    Code(String),
    /// A link to an item, by its label; the target is none when the label names no item.
    Link { text: String, code: bool, target: Option<usize> },
    /// An inline link, `[text](target)`, its target as written: a URL, or a path relative to the file of the text, which
    /// `Model::target` resolves.
    Inline { text: String, target: String },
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
            marks.push((whole.start(), whole.end(), Segment::Inline { text: caps[1].to_string(), target: caps[2].to_string() }));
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
