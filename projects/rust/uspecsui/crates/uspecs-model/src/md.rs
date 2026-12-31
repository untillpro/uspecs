//! Markdown, as the checker of SpecsHub reads it: lines, headings, bullets, and links.

use std::sync::LazyLock;

use regex::Regex;

use crate::question::{opens_question, questions_in, Question};

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

pub static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"^(#{1,6})\s+(.*?)\s*$"));
pub static DEFINITION: LazyLock<Regex> = LazyLock::new(|| re(r"^\[([^\]]+)\]:\s+(\S+)$"));
// A label, then a check that it does not start with `!`, as the alert of an open question, `[!WARNING]`, and that no `(`, `[`, or `:`
// follows it, which the regex crate cannot look ahead for; see `labels`
static LABEL: LazyLock<Regex> = LazyLock::new(|| re(r"\[(`[^`\]]+`|[^\]\[`]+)\]"));
pub static INLINE_LINK: LazyLock<Regex> = LazyLock::new(|| re(r"\[([^\]]*)\]\(([^)\s]+)\)"));
pub static TRAILING_LINKS: LazyLock<Regex> = LazyLock::new(|| re(r"^(.*?) \((\[[^\]]+\](?:, \[[^\]]+\])*)\)$"));
// A field, `- name: value`; the lifecycle of an Entity is the one field whose name has a field of its own, `- transitions of status:`
pub static FIELD_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^- (?:transitions of )?[a-z_]+:(?: .*)?$"));
pub static FIELD_TEXT: LazyLock<Regex> = LazyLock::new(|| re(r"^((?:transitions of )?[a-z_]+):(?: (.*))?$"));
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

/// A `// TODO` mark: the text after it, e.g. `([Maxim]): gap: which order type?`, and its line in its file.
#[derive(Clone, Debug, PartialEq)]
pub struct TodoMark {
    pub text: String,
    pub line: usize,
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

/// The labels of the links in a text, e.g. `G-1` and `` `Bill` ``, as `\[(?!!)(...)\](?![(\[:])` finds them.
pub fn labels(text: &str) -> Vec<&str> {
    label_spans(text).into_iter().map(|(_, _, label)| label).collect()
}

/// The labels of the links in a text, each with where its brackets start and end.
pub fn label_spans(text: &str) -> Vec<(usize, usize, &str)> {
    let mut found = Vec::new();
    let mut pos = 0;
    while let Some(caps) = LABEL.captures_at(text, pos) {
        let whole = caps.get(0).expect("group 0");
        let label = caps.get(1).expect("group 1").as_str();
        if label.starts_with('!') || matches!(text[whole.end()..].chars().next(), Some('(' | '[' | ':')) {
            pos = whole.start() + 1;
        } else {
            found.push((whole.start(), whole.end(), label));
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

/// The folder of a file, relative to the root, e.g. `normative` for `normative/BR-1.md`; empty for a file of the root.
pub(crate) fn folder_of(rel: &str) -> &str {
    rel.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// A path relative to the root, from the folder of a file and a relative link in it, with its `.` and `..` resolved.
pub(crate) fn joined(folder: &str, target: &str) -> String {
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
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

/// Whether the frontmatter that a file starts with has the version of the format at most, no other key, list, or comment on a line of its own;
/// none when it has none.
pub fn only_version(lines: &[String]) -> Option<bool> {
    frontmatter(lines)?;
    let inner = lines[1..].iter().map(|line| line.trim()).take_while(|line| *line != "---");
    Some(inner.filter(|line| !line.is_empty()).all(|line| line.starts_with("specshub:")))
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

/// The description right after a heading, the field bullets after it, and the index after them, where its body starts.
pub fn item_head(lines: &[String], section: &Section) -> (String, Vec<Bullet>, usize) {
    let (description, mut index) = first_paragraph(lines, section.start, section.end);
    let after = index;
    while index < section.end && lines[index].trim().is_empty() {
        index += 1;
    }
    if index < section.end && FIELD_LINE.is_match(&lines[index]) {
        let (bullets, after) = parse_bullets(lines, index, section.end);
        return (description, bullets, after);
    }
    (description, Vec::new(), after)
}

/// A block of the body of an item, its text as written, which the page draws by `segments`: a paragraph, on one line; a list, of bullets
/// or numbered; a table, its header row, if it has one, and its rows, a text per cell; a fenced block of code, with the words after its
/// opening fence, and its lines; a quote, with the blocks within it; or an open question or a decision, an alert at the top level, as
/// `uspecs.py` reads it, its line counted from the first line of the blocks.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Paragraph(String),
    List { ordered: bool, items: Vec<ListItem> },
    Table { head: Vec<String>, rows: Vec<Vec<String>> },
    Code { info: String, lines: Vec<String> },
    Quote(Vec<Block>),
    Question(Question),
}

/// An entry of a list: its text, on one line, and what is indented under it, such as a list within it.
#[derive(Clone, Debug, PartialEq)]
pub struct ListItem {
    pub text: String,
    pub children: Vec<Block>,
}

/// The marker of an entry of a list, `-`, `*`, `+`, or a number, with its indent and its text.
static LIST_ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"^([ \t]*)([-*+]|\d+[.)]) +(.*)$"));

/// The indent of a line, in spaces, a tab as four.
fn indent(line: &str) -> usize {
    line.chars().take_while(|char| *char == ' ' || *char == '\t').map(|char| if char == '\t' { 4 } else { 1 }).sum()
}

/// Whether a line opens a block of its own, and so does not continue a paragraph: a list, a heading, a fence, a table, a `// TODO` mark,
/// as `first_paragraph` has it, a quote, or a list of any marker, `+` and `1)` too.
fn opens_block(line: &str) -> bool {
    NOT_PROSE.is_match(line) || line.trim_start().starts_with('>') || LIST_ITEM.is_match(line)
}

/// The blocks of the lines of a body, as GitHub draws them, but its link definitions, which it does not draw, and its fences: only
/// those of three backticks, as `prose` knows them.
pub fn blocks(lines: &[String]) -> Vec<Block> {
    blocks_at(lines, true)
}

/// The blocks of lines, at the top level of a body, where an alert is an open question, or within a list or a quote, where it is a quote.
fn blocks_at(lines: &[String], top: bool) -> Vec<Block> {
    let mut found = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index].as_str();
        let trimmed = line.trim();
        if trimmed.is_empty() || DEFINITION.is_match(trimmed) {
            index += 1;
        } else if let Some(info) = trimmed.strip_prefix("```") {
            let close = lines[index + 1..].iter().position(|line| line.trim_start().starts_with("```")).map_or(lines.len(), |at| index + 1 + at);
            found.push(Block::Code { info: info.trim().to_string(), lines: lines[index + 1..close].to_vec() });
            index = close + 1;
        } else if trimmed.starts_with('|') {
            let end = lines[index..].iter().position(|line| !line.trim_start().starts_with('|')).map_or(lines.len(), |at| index + at);
            found.push(table(&lines[index..end]));
            index = end;
        } else if top && opens_question(&lines[index..]) {
            // An open question or a decision, its lines while they start with `>`, as `uspecs.py` reads them
            let end = lines[index..].iter().position(|line| !line.starts_with('>')).map_or(lines.len(), |at| index + at);
            found.extend(questions_in(&lines[index..end], index + 1).into_iter().map(Block::Question));
            index = end;
        } else if trimmed.starts_with('>') {
            let end = lines[index..].iter().position(|line| !line.trim_start().starts_with('>')).map_or(lines.len(), |at| index + at);
            let inner: Vec<String> = lines[index..end].iter().map(|line| unquote(line).to_string()).collect();
            found.push(Block::Quote(blocks_at(&inner, false)));
            index = end;
        } else if LIST_ITEM.is_match(line) {
            let (list, end) = list(lines, index);
            found.push(list);
            index = end;
        } else {
            let mut text = trimmed.to_string();
            index += 1;
            while index < lines.len() && !lines[index].trim().is_empty() && !opens_block(lines[index].trim_start()) && !DEFINITION.is_match(lines[index].trim()) {
                text.push(' ');
                text.push_str(lines[index].trim());
                index += 1;
            }
            found.push(Block::Paragraph(text));
        }
    }
    found
}

/// A line of a quote without its `>` and the space after it.
fn unquote(line: &str) -> &str {
    let rest = line.trim_start().strip_prefix('>').unwrap_or(line);
    rest.strip_prefix(' ').unwrap_or(rest)
}

/// A table: its header row, when the line under it is the row of dashes, and its rows; with no row of dashes, every line a row.
fn table(lines: &[String]) -> Block {
    let dashes = |line: &str| line.contains('-') && line.trim().chars().all(|char| matches!(char, '|' | '-' | ':' | ' '));
    match lines {
        [head, under, rows @ ..] if dashes(under) => Block::Table { head: cells(head), rows: rows.iter().map(|row| cells(row)).collect() },
        rows => Block::Table { head: Vec::new(), rows: rows.iter().map(|row| cells(row)).collect() },
    }
}

/// The cells of a row of a table, split at each `|` that is not escaped, with the escaped `|` in them unescaped, as `table_cells` of
/// `uspecs.py` has them.
fn cells(line: &str) -> Vec<String> {
    let row = line.trim();
    let row = row.strip_prefix('|').unwrap_or(row);
    let row = row.strip_suffix('|').filter(|rest| !rest.ends_with('\\')).unwrap_or(row);
    let mut found = Vec::new();
    let mut cell = String::new();
    let mut previous = None;
    for char in row.chars() {
        if char == '|' && previous != Some('\\') {
            found.push(cell.trim().replace("\\|", "|"));
            cell.clear();
        } else {
            cell.push(char);
        }
        previous = Some(char);
    }
    found.push(cell.trim().replace("\\|", "|"));
    found
}

/// The list that starts at `lines[start]`, and the index after it: its entries at the indent of its first, each with the lines that
/// continue its text, and the blocks indented under it, the lines after a blank line too while they are indented; a list of the other
/// kind, bullets after numbers or numbers after bullets, is a list of its own.
fn list(lines: &[String], start: usize) -> (Block, usize) {
    let first = LIST_ITEM.captures(&lines[start]).expect("a list starts with an entry");
    let level = indent(&lines[start]);
    let ordered = first[2].starts_with(|char: char| char.is_ascii_digit());
    let mut items: Vec<ListItem> = Vec::new();
    let mut index = start;
    while index < lines.len() {
        let Some(entry) = LIST_ITEM.captures(&lines[index]).filter(|_| indent(&lines[index]) == level) else { break };
        if entry[2].starts_with(|char: char| char.is_ascii_digit()) != ordered {
            break;
        }
        let mut text = entry[3].trim().to_string();
        index += 1;
        // The lines that continue its text: not blank, no entry, and no block of their own
        while index < lines.len() && !lines[index].trim().is_empty() && !opens_block(lines[index].trim_start()) && !DEFINITION.is_match(lines[index].trim()) {
            text.push(' ');
            text.push_str(lines[index].trim());
            index += 1;
        }
        // What is indented under it, past blank lines while an indented line follows them
        let mut under: Vec<String> = Vec::new();
        while index < lines.len() {
            let line = &lines[index];
            if line.trim().is_empty() {
                let next = lines[index..].iter().position(|line| !line.trim().is_empty()).map(|at| index + at);
                match next {
                    Some(next) if indent(&lines[next]) > level => {
                        under.extend(lines[index..next].iter().cloned());
                        index = next;
                    }
                    _ => break,
                }
            } else if indent(line) > level {
                under.push(line.clone());
                index += 1;
            } else {
                break;
            }
        }
        let cut = under.iter().filter(|line| !line.trim().is_empty()).map(|line| indent(line)).min().unwrap_or(0);
        let dedented: Vec<String> = under.iter().map(|line| dedent(line, cut)).collect();
        items.push(ListItem { text, children: blocks_at(&dedented, false) });
        // A blank line between two entries of the list keeps it open
        if index < lines.len() && lines[index].trim().is_empty() {
            let next = lines[index..].iter().position(|line| !line.trim().is_empty()).map(|at| index + at);
            match next {
                Some(next) if indent(&lines[next]) == level && LIST_ITEM.is_match(&lines[next]) => index = next,
                _ => break,
            }
        }
    }
    (Block::List { ordered, items }, index)
}

/// A line without the first `cut` columns of its indent.
fn dedent(line: &str, cut: usize) -> String {
    let mut width = 0;
    let mut at = 0;
    for (position, char) in line.char_indices() {
        if width >= cut || !(char == ' ' || char == '\t') {
            at = position;
            break;
        }
        width += if char == '\t' { 4 } else { 1 };
        at = position + char.len_utf8();
    }
    line[at..].to_string()
}

/// Each `// TODO` mark in the lines, the first of which is the line `first` of their file.
pub fn todo_marks<'a>(lines: impl IntoIterator<Item = &'a String>, first: usize) -> Vec<TodoMark> {
    let mut marks = Vec::new();
    for (at, line) in lines.into_iter().enumerate() {
        for part in line.split(TODO).skip(1) {
            let text = part.trim_matches(|c| c == ' ' || c == ':');
            marks.push(TodoMark { text: if text.is_empty() { "open".to_string() } else { text.to_string() }, line: first + at });
        }
    }
    marks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_skip_inline_links_and_definitions() {
        assert_eq!(labels("[G-1], [`Bill`] and [text](x.md) [a][b] [UC-7]: x"), vec!["G-1", "`Bill`", "b"]);
        assert_eq!(labels("> [!WARNING] [Maxim]"), vec!["Maxim"]);
    }

    #[test]
    fn marks_with_their_lines() {
        let lines = ["A fee. // TODO([Maxim]): gap: how much? // TODO", "", "// TODO: when?"].map(str::to_string);
        let marks: Vec<(String, usize)> = todo_marks(&lines, 7).into_iter().map(|mark| (mark.text, mark.line)).collect();
        assert_eq!(marks, [("([Maxim]): gap: how much?".to_string(), 7), ("open".to_string(), 7), ("when?".to_string(), 9)]);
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

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }

    fn item(text: &str, children: Vec<Block>) -> ListItem {
        ListItem { text: text.to_string(), children }
    }

    #[test]
    fn blocks_of_a_body() {
        let body = lines(concat!(
            "A paragraph\non two lines, see [BR-1].\n// TODO([Maxim]): which? Proposed: this\n\n",
            "| Where | [`Order`] |\n| ----- | :-: |\n| at a table | `EatIn` |\n| a \\| b | |\n\n",
            "- On screen: the receipt\n  continued\n  - within it\n- Email: sent\n\n  its own paragraph\n\n- After a blank line\n",
            "1. First\n2. Second\n\n",
            "> A quote of [PRD]\n> - with a list\n\n",
            "```json\n{ \"a\": 1 }\n\n// TODO in code\n```\n\n",
            "[BR-1]: BR-1.md\n[`Order`]: ../model/Order.md\n",
        ));
        let expected = vec![
            Block::Paragraph("A paragraph on two lines, see [BR-1].".to_string()),
            Block::Paragraph("// TODO([Maxim]): which? Proposed: this".to_string()),
            Block::Table {
                head: vec!["Where".to_string(), "[`Order`]".to_string()],
                rows: vec![vec!["at a table".to_string(), "`EatIn`".to_string()], vec!["a | b".to_string(), String::new()]],
            },
            Block::List {
                ordered: false,
                items: vec![
                    item("On screen: the receipt continued", vec![Block::List { ordered: false, items: vec![item("within it", Vec::new())] }]),
                    item("Email: sent", vec![Block::Paragraph("its own paragraph".to_string())]),
                    item("After a blank line", Vec::new()),
                ],
            },
            Block::List { ordered: true, items: vec![item("First", Vec::new()), item("Second", Vec::new())] },
            Block::Quote(vec![
                Block::Paragraph("A quote of [PRD]".to_string()),
                Block::List { ordered: false, items: vec![item("with a list", Vec::new())] },
            ]),
            Block::Code { info: "json".to_string(), lines: lines("{ \"a\": 1 }\n\n// TODO in code") },
        ];
        assert_eq!(blocks(&body), expected);
    }

    #[test]
    fn blocks_of_other_lists_and_tables() {
        // A list of the other kind is a list of its own; a table with no row of dashes has no header; a fence never closed runs to the end
        let body = lines("- a\n1. b\n+ c\n\n| x | y |\n| z | w |\n```\nopen");
        let expected = vec![
            Block::List { ordered: false, items: vec![item("a", Vec::new())] },
            Block::List { ordered: true, items: vec![item("b", Vec::new())] },
            Block::List { ordered: false, items: vec![item("c", Vec::new())] },
            Block::Table { head: Vec::new(), rows: vec![vec!["x".to_string(), "y".to_string()], vec!["z".to_string(), "w".to_string()]] },
            Block::Code { info: String::new(), lines: lines("open") },
        ];
        assert_eq!(blocks(&body), expected);
    }

    #[test]
    fn the_body_starts_after_the_fields() {
        let text = lines("# BR-1: A rule\n\nIt holds.\n\n- status: approved\n\n- note: a bullet of the body, no field\n");
        let section = Section { level: 1, title: "BR-1: A rule".to_string(), line: 1, anchor: String::new(), start: 1, end: text.len() };
        let (description, fields, after) = item_head(&text, &section);
        assert_eq!((description.as_str(), fields.len(), after), ("It holds.", 1, 5));
        let no_fields = lines("# BR-1\n\nIt holds.\nStill the description.\n\nThe body.");
        let section = Section { end: no_fields.len(), ..section };
        assert_eq!(item_head(&no_fields, &section).2, 4);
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
