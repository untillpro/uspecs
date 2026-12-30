//! The identifiers in the text of a specification (BR-8), as `checks_ids.py` of `uspecs.py` checks them: an item is its link, `[UC-4]`; a
//! part of a source names the link of its source in its line, `[PAY-SPEC], AUTH-03` or `AUTH-03 of [PAY-SPEC]`; a word of the form of the
//! ID of an item names one.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};

use regex::Regex;

use crate::md::{self, Doc};
use crate::model::{Kind, Model, Problem};
use crate::parse::Parsed;

const RULE: &str = "BR-8";
/// The form of the ID of an item: of a series, `UC-4`, `R-UX-1`, `AR-1-1`, `UC-4-R4`, and of a rule or a grant, `Order-BR-2`, `Web-CG-1`.
const ITEM_ID: &str = r"(?:[A-Z][A-Za-z0-9]*-)?(?:UC|BR|R|AR|G|NG|KB|SC|CG)(?:-[A-Z][A-Z0-9]*)*-[0-9]+(?:-R?[0-9]+)?";
/// The form of a part of a source that an upstream names, e.g. `AUTH-03`.
const PART: &str = r"[A-Z][A-Z0-9]*-[0-9]+";

/// Each form at the start of a text, with what may follow a word, as the regex crate has no lookaround.
static AT_START: LazyLock<[Regex; 2]> = LazyLock::new(|| [ITEM_ID, PART].map(|form| Regex::new(&format!(r"^({form})(?:[^\w-]|$)")).expect("a valid regex")));
static WHOLE_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("^{ITEM_ID}$")).expect("a valid regex"));
/// What a mention is not read in: code, the targets and the labels of links.
static HIDDEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`|\[[^\]]*\](?:\([^)]*\))?").expect("a valid regex"));
static UPSTREAM_PART: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*- part:").expect("a valid regex"));
static HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#{1,6} ").expect("a valid regex"));

/// Whether a word may not start after a character, as `(?<![\w/.#-])`.
fn joins(before: char) -> bool {
    before.is_alphanumeric() || matches!(before, '_' | '/' | '.' | '#' | '-')
}

/// The words of the form of an ID of an item, then those of the form of a part, in a text, each once, by where it starts.
fn words(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    for form in AT_START.iter() {
        let mut before: Option<char> = None;
        for (at, char) in text.char_indices() {
            if char.is_ascii_uppercase()
                && !before.is_some_and(joins)
                && !seen.contains(&at)
                && let Some(word) = form.captures(&text[at..]).and_then(|caps| caps.get(1))
            {
                seen.insert(at);
                found.push(word.as_str().to_string());
            }
            before = Some(char);
        }
    }
    found
}

fn is_origin(kind: Kind) -> bool {
    matches!(kind, Kind::Stakeholder | Kind::TargetGroup | Kind::ExternalSpec)
}

/// The problems of the identifiers of each file of the product: a known item written bare, a part of a source whose line does not link
/// its source, and a word of the form of the ID of an item that names none, in a line that links no origin; the file of an origin, which
/// names itself and lists its own parts, the files that the checker writes, and those outside the root, aside.
pub(crate) fn problems(model: &Model, files: &[(String, Arc<Parsed>)]) -> Vec<Problem> {
    let parts = source_parts(model);
    let mut problems = Vec::new();
    for (file, (rel, parsed)) in files.iter().enumerate() {
        let name = rel.rsplit('/').next().unwrap_or(rel);
        let Some(doc) = &parsed.doc else { continue };
        if name.starts_with('.') || rel.starts_with("../") {
            continue;
        }
        let own: HashSet<&str> = model.items.iter().filter(|item| item.file == file && is_origin(item.kind)).map(|item| item.id.as_str()).collect();
        check(model, &parts, &own, rel, doc, &mut problems);
    }
    problems
}

fn check(model: &Model, parts: &HashMap<String, HashSet<String>>, own: &HashSet<&str>, rel: &str, doc: &Doc, problems: &mut Vec<Problem>) {
    let none = HashSet::new();
    for (index, line) in md::prose(&doc.lines) {
        if HEADING.is_match(line) || UPSTREAM_PART.is_match(line) {
            continue;
        }
        let plain = HIDDEN.replace_all(line, |caps: &regex::Captures| " ".repeat(caps[0].len()));
        let linked: HashSet<String> =
            md::labels(line).into_iter().filter_map(|label| model.resolve(label)).filter(|&item| is_origin(model.items[item].kind)).map(|item| model.items[item].id.clone()).collect();
        for word in words(&plain) {
            let sources = parts.get(&word).unwrap_or(&none);
            if own.contains(word.as_str()) || sources.iter().any(|source| own.contains(source.as_str())) || sources.iter().any(|source| linked.contains(source)) {
                continue;
            }
            let message = if model.resolve(&word).is_some() {
                format!("{word} is an item, and a mention of it is its link, `[{word}]`")
            } else if let Some(source) = sources.iter().min() {
                format!("{word} is a part of [{source}], and names it by its link, `[{source}], {word}` or `{word} of [{source}]`")
            } else if WHOLE_ID.is_match(&word) && linked.is_empty() {
                format!("{word} has the form of the ID of an item, and names none: link the item it means, name its source by its link, `[<source>], {word}`, or write it in backticks as an example")
            } else {
                continue;
            };
            problems.push(Problem { file: rel.to_string(), line: index + 1, rule: RULE.to_string(), message });
        }
    }
}

/// The parts that the upstreams name, each word of the form of a part, by the IDs of the sources that have it.
fn source_parts(model: &Model) -> HashMap<String, HashSet<String>> {
    let mut found: HashMap<String, HashSet<String>> = HashMap::new();
    for item in &model.items {
        let Some(field) = item.field("upstreams") else { continue };
        for upstream in &field.children {
            let Some(label) = md::labels(&upstream.text).first().map(|label| label.trim_matches('`').to_string()) else { continue };
            let Some(part) = upstream.children.iter().find_map(|child| child.text.strip_prefix("part: ")) else { continue };
            for word in words(part) {
                found.entry(word).or_default().insert(label.clone());
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::words;

    #[test]
    fn the_words_of_the_form_of_an_id_or_a_part() {
        assert_eq!(words("see UC-4-R4, AUTH-03 and Order-BR-2."), ["UC-4-R4", "Order-BR-2", "AUTH-03"]);
        // Inside a path, a word, or a longer ID, no word starts
        assert_eq!(words("a/UC-4 x-UC-4 UC-4x UC-4-5x V1.UC-2"), Vec::<String>::new());
    }
}
