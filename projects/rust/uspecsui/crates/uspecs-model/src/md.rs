//! Markdown, as the checker of specshub reads it: lines, headings, bullets, and links.

use std::sync::LazyLock;

use regex::Regex;

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

pub static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"^(#{1,6})\s+(.*?)\s*$"));
pub static DEFINITION: LazyLock<Regex> = LazyLock::new(|| re(r"^\[([^\]]+)\]:\s+(\S+)$"));
// A label, then a check that no `(`, `[`, or `:` follows it, which the regex crate cannot look ahead for; see `labels`
static LABEL: LazyLock<Regex> = LazyLock::new(|| re(r"\[(`[^`\]]+`|[^\]\[`]+)\]"));
pub static INLINE_LINK: LazyLock<Regex> = LazyLock::new(|| re(r"\[([^\]]*)\]\(([^)\s]+)\)"));
pub static TRAILING_LINKS: LazyLock<Regex> = LazyLock::new(|| re(r"^(.*?) \((\[[^\]]+\](?:, \[[^\]]+\])*)\)$"));
pub static FIELD_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^- [a-z_]+:(?: .*)?$"));
pub static FIELD_TEXT: LazyLock<Regex> = LazyLock::new(|| re(r"^([a-z_]+):(?: (.*))?$"));
// A line that does not continue a paragraph: a list, a heading, a fence, a table, or a `// TODO` mark
static NOT_PROSE: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:\s*(?:[-*]|\d+\.) |#|```|\||//)"));
static BULLET: LazyLock<Regex> = LazyLock::new(|| re(r"^( *)- (.*)$"));
static SLUG_LINK: LazyLock<Regex> = LazyLock::new(|| re(r"\[`?([^`\]]+)`?\]"));
static SLUG_DROP: LazyLock<Regex> = LazyLock::new(|| re(r"[^\w\- ]"));
static DIGITS: LazyLock<Regex> = LazyLock::new(|| re(r"\d+"));
// A line of frontmatter, `key: value`, at any indentation, the value without its quotes
static FRONTMATTER_LINE: LazyLock<Regex> = LazyLock::new(|| re(r#"^\s*([A-Za-z_-]+):\s*["']?(.*?)["']?\s*$"#));

pub const TODO: &str = "// TODO";

/// A heading and the lines up to the next heading; `start` is the index of the line after the heading, and `end` the index of the next heading.
#[derive(Clone, Debug)]
pub struct Section {
    pub level: usize,
    pub title: String,
    pub line: usize,
    pub anchor: String,
    pub start: usize,
    pub end: usize,
}

/// A Markdown file, without the link definitions at its end.
#[derive(Clone, Debug)]
pub struct Doc {
    pub lines: Vec<String>,
    pub sections: Vec<Section>,
    /// The labels of its links outside code blocks, e.g. `G-1` or `` `Bill` ``, each with its line.
    pub labels: Vec<(String, usize)>,
    /// The targets of its inline links, each with its line.
    pub links: Vec<(String, usize)>,
}

#[derive(Clone, Debug, Default)]
pub struct Bullet {
    pub text: String,
    pub line: usize,
    pub children: Vec<Bullet>,
}

/// The labels of the links in a text, e.g. `G-1` and `` `Bill` ``, as `\[(...)\](?![(\[:])` finds them.
pub fn labels(text: &str) -> Vec<&str> {
    label_spans(text).into_iter().map(|(_, _, label)| label).collect()
}

/// The labels of the links in a text, each with where its brackets start and end.
pub fn label_spans(text: &str) -> Vec<(usize, usize, &str)> {
    let mut found = Vec::new();
    let mut pos = 0;
    while let Some(caps) = LABEL.captures_at(text, pos) {
        let whole = caps.get(0).expect("group 0");
        if matches!(text[whole.end()..].chars().next(), Some('(' | '[' | ':')) {
            pos = whole.start() + 1;
        } else {
            found.push((whole.start(), whole.end(), caps.get(1).expect("group 1").as_str()));
            pos = whole.end();
        }
    }
    found
}

/// The anchor GitHub gives a heading, before duplicates are numbered.
pub fn slug(title: &str) -> String {
    let text = SLUG_LINK.replace_all(title, "$1").to_lowercase();
    SLUG_DROP.replace_all(&text, "").replace(' ', "-")
}

/// A key that sorts IDs by their numbers, so that G-2 comes before G-10.
pub fn natural(text: &str) -> Vec<(i128, String)> {
    let mut key = Vec::new();
    let mut last = 0;
    for digits in DIGITS.find_iter(text) {
        key.push((-1, text[last..digits.start()].to_string()));
        key.push((digits.as_str().parse().unwrap_or(i128::MAX), String::new()));
        last = digits.end();
    }
    key.push((-1, text[last..].to_string()));
    key
}

/// The lines outside fenced code blocks, with their indexes.
pub fn prose(lines: &[String]) -> Vec<(usize, &str)> {
    let mut result = Vec::new();
    let mut in_fence = false;
    for (index, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        } else if !in_fence {
            result.push((index, line.as_str()));
        }
    }
    result
}

pub fn parse_doc(text: &str) -> Doc {
    let raw: Vec<&str> = text.lines().collect();
    let mut end = raw.len();
    while end > 0 && raw[end - 1].trim().is_empty() {
        end -= 1;
    }
    while end > 0 && DEFINITION.is_match(raw[end - 1].trim()) {
        end -= 1;
    }
    while end > 0 && raw[end - 1].trim().is_empty() {
        end -= 1;
    }
    let lines: Vec<String> = raw[..end].iter().map(|line| line.to_string()).collect();

    let mut headings: Vec<(usize, usize, String)> = Vec::new();
    let mut labels_found = Vec::new();
    let mut links = Vec::new();
    for (index, line) in prose(&lines) {
        if let Some(heading) = HEADING.captures(line) {
            headings.push((index, heading[1].len(), heading[2].to_string()));
        }
        for caps in INLINE_LINK.captures_iter(line) {
            links.push((caps[2].to_string(), index + 1));
        }
        for label in labels(line) {
            labels_found.push((label.to_string(), index + 1));
        }
    }

    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut sections = Vec::with_capacity(headings.len());
    for (position, (index, level, title)) in headings.iter().enumerate() {
        let base = slug(title);
        let count = seen.entry(base.clone()).or_insert(0);
        let anchor = if *count == 0 { base.clone() } else { format!("{base}-{count}") };
        *count += 1;
        let next = headings.get(position + 1).map_or(lines.len(), |next| next.0);
        sections.push(Section { level: *level, title: title.clone(), line: index + 1, anchor, start: index + 1, end: next });
    }
    Doc { lines, sections, labels: labels_found, links }
}

/// The keys and values of the frontmatter that a file starts with, between two `---` lines, a nested key by its own name, a key with
/// no value left out; none when it has none.
pub fn frontmatter(lines: &[String]) -> Option<Vec<(String, String)>> {
    if lines.first().is_none_or(|line| line.trim() != "---") {
        return None;
    }
    let mut found = Vec::new();
    for line in &lines[1..] {
        if line.trim() == "---" {
            return Some(found);
        }
        if let Some(entry) = FRONTMATTER_LINE.captures(line)
            && !entry[2].is_empty()
        {
            found.push((entry[1].to_string(), entry[2].to_string()));
        }
    }
    None
}

/// The bullet list that starts at `lines[start]`, up to the first line that is not a bullet, and the index after it.
pub fn parse_bullets(lines: &[String], start: usize, end: usize) -> (Vec<Bullet>, usize) {
    let mut flat: Vec<(usize, Bullet)> = Vec::new();
    let mut index = start;
    while index < end {
        let Some(caps) = BULLET.captures(&lines[index]) else { break };
        flat.push((caps[1].len(), Bullet { text: caps[2].trim().to_string(), line: index + 1, children: Vec::new() }));
        index += 1;
    }
    let mut position = 0;
    (tree(&mut flat, &mut position, None), index)
}

/// A bullet is a child of the closest bullet before it with a smaller indent, as the stack of the checker makes it.
fn tree(flat: &mut [(usize, Bullet)], position: &mut usize, parent: Option<usize>) -> Vec<Bullet> {
    let mut result = Vec::new();
    while *position < flat.len() && parent.is_none_or(|indent| flat[*position].0 > indent) {
        let indent = flat[*position].0;
        let mut bullet = std::mem::take(&mut flat[*position].1);
        *position += 1;
        bullet.children = tree(flat, position, Some(indent));
        result.push(bullet);
    }
    result
}

/// The paragraph of plain text that starts `lines[start..end]` after blank lines, on one line, and the index after it.
pub fn first_paragraph(lines: &[String], start: usize, end: usize) -> (String, usize) {
    let mut index = start;
    while index < end && lines[index].trim().is_empty() {
        index += 1;
    }
    let mut paragraph = Vec::new();
    while index < end && !lines[index].trim().is_empty() && !NOT_PROSE.is_match(&lines[index]) {
        paragraph.push(lines[index].trim());
        index += 1;
    }
    (paragraph.join(" "), index)
}

/// The description right after a heading, the field bullets after it, and the index after them.
pub fn item_head(lines: &[String], section: &Section) -> (String, Vec<Bullet>) {
    let (description, mut index) = first_paragraph(lines, section.start, section.end);
    while index < section.end && lines[index].trim().is_empty() {
        index += 1;
    }
    if index < section.end && FIELD_LINE.is_match(&lines[index]) {
        let (bullets, _) = parse_bullets(lines, index, section.end);
        return (description, bullets);
    }
    (description, Vec::new())
}

/// The text after each `// TODO` mark in the lines.
pub fn todo_texts<'a>(lines: impl IntoIterator<Item = &'a String>) -> Vec<String> {
    let mut texts = Vec::new();
    for line in lines {
        for part in line.split(TODO).skip(1) {
            let text = part.trim_matches(|c| c == ' ' || c == ':');
            texts.push(if text.is_empty() { "open".to_string() } else { text.to_string() });
        }
    }
    texts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_skip_inline_links_and_definitions() {
        assert_eq!(labels("[G-1], [`Bill`] and [text](x.md) [a][b] [UC-7]: x"), vec!["G-1", "`Bill`", "b"]);
    }

    #[test]
    fn slug_as_github_makes_it() {
        assert_eq!(slug("UC-12-R1: Lines with their tips"), "uc-12-r1-lines-with-their-tips");
        assert_eq!(slug("3a. Payment is declined ([R-PAY-4])"), "3a-payment-is-declined-r-pay-4");
    }

    #[test]
    fn frontmatter_keys() {
        let lines = |text: &str| text.lines().map(str::to_string).collect::<Vec<String>>();
        assert_eq!(frontmatter(&lines("---\nspecshub: 0.6\n---\n\n# Title")), Some(vec![("specshub".to_string(), "0.6".to_string())]));
        assert_eq!(frontmatter(&lines("---\nmetadata:\n  specshub: \"0.6\"\n---")), Some(vec![("specshub".to_string(), "0.6".to_string())]));
        assert_eq!(frontmatter(&lines("# Title\n---")), None);
        assert_eq!(frontmatter(&lines("---\nspecshub: 0.6")), None);
    }

    #[test]
    fn natural_order() {
        let mut ids = vec!["BR-10", "BR-2", "BR-1"];
        ids.sort_by_key(|id| natural(id));
        assert_eq!(ids, vec!["BR-1", "BR-2", "BR-10"]);
    }

    #[test]
    fn bullets_nest_by_indent() {
        let lines: Vec<String> = ["- a: 1", "  - b", "    - c", "  - d", "- e: 2", "text"].iter().map(|s| s.to_string()).collect();
        let (bullets, after) = parse_bullets(&lines, 0, lines.len());
        assert_eq!(after, 5);
        assert_eq!(bullets.len(), 2);
        assert_eq!(bullets[0].children.len(), 2);
        assert_eq!(bullets[0].children[0].children[0].text, "c");
    }
}
