//! Open questions and decisions, as `questions.py` of the uspecs-specshub skill reads them since 0.35: a GitHub alert at the top level of
//! the text of the item that it is about, its ID and its question on its first line, then its fields; an open question once answered is a
//! decision, under the same ID. And a `// TODO` mark of a specification of before 0.35, read as an open question with no ID.

use std::sync::LazyLock;

use regex::Regex;

use crate::md::{prose, todo_marks};
use crate::text::todo;

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

// The first line of an alert, at the top level, as GitHub draws one only there
static ALERT: LazyLock<Regex> = LazyLock::new(|| re(r"^> \[!(CAUTION|WARNING|NOTE)\]\s*$"));
// The line after the alert: the ID in bold, then the question
static HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"^>\s*\*\*([^*]+)\*\*:?\s*(.*)$"));
static FIELD: LazyLock<Regex> = LazyLock::new(|| re(r"^>\s?- ([a-z_]+):\s*(.*)$"));
static SUB: LazyLock<Regex> = LazyLock::new(|| re(r"^>\s{2,}- (.*)$"));
// A source of a decision: one link alone, an item by its label, or a file elsewhere, at a commit, its brackets and parentheses in pairs
static SOURCE_ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"^\[(`[^`\]]+`|[^`\]]+)\]$"));
static SOURCE_FILE: LazyLock<Regex> = LazyLock::new(|| re(r"^\[(?:[^\[\]]|\[[^\[\]]*\])+\]\((https?://(?:[^()\s]|\([^()\s]*\))+)\)$"));
static AT_COMMIT: LazyLock<Regex> = LazyLock::new(|| re(r"^https?://[^/\s]+/\S+/[0-9a-f]{40}/[^#\s]+(?:#\S*)?$"));
// The label of the Stakeholder that a field names, e.g. `[Maxim]` or `[library/Maxim]`
static LABEL: LazyLock<Regex> = LazyLock::new(|| re(r"\[`?([^`\]]+)`?\]"));

/// The alert of a decision.
pub const DECIDED: &str = "NOTE";
/// Who decided, in place of a Stakeholder, when an agent took the answer from the sources, and nobody has confirmed it yet.
pub const AGENT: &str = "agent";
/// The last reading of an ambiguity, when more are possible than those listed.
pub const MORE: &str = "…";

/// The severity of an open question, from the most severe; its alert, `[!CAUTION]` for high, `[!WARNING]` for medium and low.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    High,
    Medium,
    Low,
}

impl Severity {
    pub fn parse(word: &str) -> Option<Severity> {
        match word.trim() {
            "high" => Some(Severity::High),
            "medium" => Some(Severity::Medium),
            "low" => Some(Severity::Low),
            _ => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Severity::High => "high",
            Severity::Medium => "medium",
            Severity::Low => "low",
        }
    }
}

/// An open question or a decision: its ID, none for a `// TODO` mark of before 0.35; the line of its alert, or of the mark, in its file;
/// the kind of its alert, `CAUTION`, `WARNING`, or `NOTE`, none for a mark; its question; and its fields, each with the entries of the
/// list under it, if any, in their order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Question {
    pub id: Option<String>,
    pub line: usize,
    pub alert: Option<String>,
    pub text: String,
    pub fields: Vec<(String, String)>,
    pub lists: Vec<(String, Vec<String>)>,
}

impl Question {
    /// A `// TODO` mark of before 0.35, by the text after it, e.g. `([Maxim]): gap: which order type? Proposed: EatIn`.
    pub fn mark(text: &str, line: usize) -> Question {
        let parts = todo(text);
        let mut fields = Vec::new();
        if let Some(who) = parts.who {
            fields.push(("owner".to_string(), format!("[{who}]")));
        }
        if let Some(kind) = parts.kind {
            fields.push(("kind".to_string(), kind));
        }
        if let Some(proposed) = parts.proposed {
            fields.push(("proposed".to_string(), proposed));
        }
        Question { id: None, line, alert: None, text: parts.question, fields, lists: Vec::new() }
    }

    /// Whether it is a decision, an open question answered.
    pub fn decided(&self) -> bool {
        self.alert.as_deref() == Some(DECIDED)
    }

    /// Whether it is a decision that an agent took from the sources, which nobody has confirmed yet.
    pub fn by_agent(&self) -> bool {
        self.decided() && self.field("decided_by") == Some(AGENT)
    }

    /// The sources of a decision, each a link, to an item or to a file at a commit.
    pub fn sources(&self) -> Vec<String> {
        self.entries("derived_from")
    }

    /// What is wrong with the sources of a decision, in the words of `uspecs.py`: a list, each one link, an item, whose label `known` tells,
    /// or a file at a commit; a decision of an agent has one at least (BR-3).
    pub(crate) fn source_faults(&self, known: impl Fn(&str) -> bool) -> Vec<String> {
        let mut faults = Vec::new();
        if self.by_agent() && self.sources().is_empty() {
            faults.push(format!("is taken by `{AGENT}`, and names no source, `- derived_from:` and a list of them; with none, the question stays open"));
        }
        if self.field("derived_from").is_some() {
            faults.push("lists its sources under `derived_from`, one link each, also when it has only one".to_string());
        }
        for source in self.list("derived_from") {
            if let Some(linked) = SOURCE_FILE.captures(source) {
                if !AT_COMMIT.is_match(&linked[1]) {
                    faults.push(format!("links a file at a commit, its full hash in the address, not at a branch: {}", &linked[1]));
                }
            } else if !SOURCE_ITEM.captures(source).is_some_and(|named| known(&named[1])) {
                let start: String = source.chars().take(60).collect();
                faults.push(format!("has a source that is no link to a file at a commit, nor to an item of the specification, e.g. `[BR-4]`: `{start}`"));
            }
        }
        faults
    }

    /// Whether it is a `// TODO` mark of before 0.35.
    pub fn is_mark(&self) -> bool {
        self.alert.is_none()
    }

    /// The value of a field, as written the last time, empty ones none.
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields.iter().rev().find(|(key, _)| key == name).map(|(_, value)| value.as_str()).filter(|value| !value.is_empty())
    }

    /// The entries of the list under a field, none when it has none.
    pub fn list(&self, name: &str) -> &[String] {
        self.lists.iter().find(|(key, _)| key == name).map_or(&[], |(_, entries)| entries.as_slice())
    }

    /// The value of a field, as one entry, or the entries of the list under it, when it has one.
    pub fn entries(&self, name: &str) -> Vec<String> {
        let listed = self.list(name);
        if !listed.is_empty() {
            return listed.to_vec();
        }
        self.field(name).map(|value| vec![value.to_string()]).unwrap_or_default()
    }

    /// The Stakeholder who answers it, or who decided it, by the label of its link, e.g. `Maxim` or `library/Maxim`.
    pub fn owner(&self) -> Option<&str> {
        let field = self.field(if self.decided() { "decided_by" } else { "owner" })?;
        LABEL.captures(field).and_then(|caps| caps.get(1)).map(|found| found.as_str())
    }

    pub fn kind(&self) -> Option<&str> {
        self.field("kind")
    }

    pub fn severity(&self) -> Option<Severity> {
        self.field("severity").and_then(Severity::parse)
    }

    pub fn proposed(&self) -> Option<&str> {
        self.field("proposed")
    }

    /// Its quotes, two for a contradiction, each where it is, then its words in double quotes.
    pub fn quotes(&self) -> Vec<String> {
        self.entries("quote")
    }

    /// Its problem, the text of the field, which the readings of an ambiguity follow.
    pub fn problem(&self) -> Option<&str> {
        self.field("problem")
    }

    /// The readings of an ambiguity, the entries of the list of its problem, `…` among them, last, when more are possible.
    pub fn readings(&self) -> &[String] {
        self.list("problem")
    }

    /// Its ID, or, for a mark, nothing.
    pub fn id_or_empty(&self) -> &str {
        self.id.as_deref().unwrap_or_default()
    }
}

/// The open questions and the decisions in the lines, outside fenced blocks, `first` the line number of the first of them: each alert at
/// the top level whose next line starts with an ID in bold, as `questions_in` of `uspecs.py` finds them.
pub fn questions_in(lines: &[String], first: usize) -> Vec<Question> {
    let outside: std::collections::HashSet<usize> = prose(lines).into_iter().map(|(index, _)| index).collect();
    let mut found = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let alert = if outside.contains(&index) { ALERT.captures(&lines[index]) } else { None };
        let head = alert.as_ref().and_then(|_| lines.get(index + 1)).and_then(|next| HEAD.captures(next));
        let (Some(alert), Some(head)) = (alert, head) else {
            index += 1;
            continue;
        };
        let mut question =
            Question { id: Some(head[1].trim().to_string()), line: first + index, alert: Some(alert[1].to_string()), text: head[2].trim().to_string(), ..Question::default() };
        index += 2;
        let mut last: Option<String> = None;
        while index < lines.len() && lines[index].starts_with('>') {
            let line = &lines[index];
            match (SUB.captures(line), &last) {
                (Some(sub), Some(name)) => {
                    let entry = sub[1].trim().to_string();
                    match question.lists.iter_mut().find(|(key, _)| key == name) {
                        Some((_, entries)) => entries.push(entry),
                        None => question.lists.push((name.clone(), vec![entry])),
                    }
                }
                _ => {
                    if let Some(entry) = FIELD.captures(line) {
                        last = Some(entry[1].to_string());
                        question.fields.push((entry[1].to_string(), entry[2].trim().to_string()));
                    }
                }
            }
            index += 1;
        }
        found.push(question);
    }
    found
}

/// The lines, from 1, of the `quote` of each open question and of the list under it, whose links may name any item of the hub, a
/// deliverable, an item of another product, or of a project, as the quote goes once the question is decided, as `quote_lines` of
/// `uspecs.py` finds them (ProductDeliverables-BR-2, SpecificationsHub-BR-4).
pub fn quote_lines(lines: &[String]) -> std::collections::HashSet<usize> {
    let outside: std::collections::HashSet<usize> = prose(lines).into_iter().map(|(index, _)| index).collect();
    let mut found = std::collections::HashSet::new();
    let mut index = 0;
    while index < lines.len() {
        let alert = if outside.contains(&index) { ALERT.captures(&lines[index]) } else { None };
        let Some(alert) = alert.filter(|_| lines.get(index + 1).is_some_and(|next| HEAD.is_match(next))) else {
            index += 1;
            continue;
        };
        let open = &alert[1] != DECIDED;
        index += 2;
        let mut last: Option<String> = None;
        while index < lines.len() && lines[index].starts_with('>') {
            if let Some(entry) = FIELD.captures(&lines[index]) {
                last = Some(entry[1].to_string());
            }
            if open && last.as_deref() == Some("quote") {
                found.insert(index + 1);
            }
            index += 1;
        }
    }
    found
}

/// The open questions of the lines of an item or of a term: its `// TODO` marks of before 0.35, then its alerts, in the order of their lines.
pub fn questions_of(lines: &[String], first: usize) -> Vec<Question> {
    let mut found: Vec<Question> = todo_marks(lines, first).into_iter().map(|mark| Question::mark(&mark.text, mark.line)).collect();
    found.extend(questions_in(lines, first));
    found.sort_by_key(|question| question.line);
    found
}

/// Whether a block of quoted lines, as they start at the top level, is an open question or a decision: an alert whose next line has an ID in
/// bold.
pub fn opens_question(lines: &[String]) -> bool {
    lines.first().is_some_and(|line| ALERT.is_match(line)) && lines.get(1).is_some_and(|line| HEAD.is_match(line))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }

    #[test]
    fn an_ambiguity_with_its_readings() {
        let text = lines(concat!(
            "A rule.\n\n",
            "> [!CAUTION]\n",
            "> **Q-3**: does a tip go on the card?\n",
            "> - owner: [JaneDoe]\n",
            "> - kind: ambiguity\n",
            "> - severity: high\n",
            "> - quote: step 4a1, \"System sets the [`Payment`] to `Declined`\"\n",
            "> - problem: it reads two ways:\n",
            ">   - on the card of the order\n",
            ">   - apart\n",
            ">   - …\n",
            "> - proposed: on the card\n",
            "\n> [!NOTE]\n> **Q-1**: who keeps the cards?\n> - decided_by: [Maxim]\n> - decided_on: 2026-11-30\n> - decision: the provider\n",
            "\n```\n> [!WARNING]\n> **Q-9**: in code\n```\n",
            "\n- a list\n  > [!WARNING]\n  > **Q-8**: indented, a quote\n",
        ));
        let found = questions_in(&text, 10);
        assert_eq!(found.len(), 2);
        let open = &found[0];
        assert_eq!((open.id.as_deref(), open.line, open.text.as_str()), (Some("Q-3"), 12, "does a tip go on the card?"));
        assert_eq!((open.owner(), open.kind(), open.severity()), (Some("JaneDoe"), Some("ambiguity"), Some(Severity::High)));
        assert_eq!(open.quotes(), ["step 4a1, \"System sets the [`Payment`] to `Declined`\""]);
        assert_eq!((open.problem(), open.readings().len(), open.proposed()), (Some("it reads two ways:"), 3, Some("on the card")));
        assert!(!open.decided());
        let decision = &found[1];
        assert!(decision.decided());
        assert_eq!((decision.owner(), decision.field("decided_on"), decision.field("decision")), (Some("Maxim"), Some("2026-11-30"), Some("the provider")));
    }

    #[test]
    fn marks_and_alerts_in_order() {
        let text = lines("> [!WARNING]\n> **Q-2**: which?\n> - owner: [Maxim]\n\nLater. // TODO([Maxim]): gap: when? Proposed: soon\n");
        let found = questions_of(&text, 1);
        assert_eq!(found.iter().map(|question| (question.id_or_empty(), question.line)).collect::<Vec<_>>(), [("Q-2", 1), ("", 5)]);
        let mark = &found[1];
        assert_eq!((mark.owner(), mark.kind(), mark.text.as_str(), mark.proposed(), mark.is_mark()), (Some("Maxim"), Some("gap"), "when?", Some("soon"), true));
    }

    #[test]
    fn the_lines_of_the_quote_of_an_open_question() {
        let text = lines(
            "> [!WARNING]\n> **Q-2**: which?\n> - quote:\n>   - [a](a.md): \"one\"\n>   - [b](b.md): \"two\"\n> - problem: [c](c.md)\n\n> [!NOTE]\n> **Q-1**: done?\n> - quote: [d](d.md): \"three\"\n",
        );
        let mut found: Vec<usize> = quote_lines(&text).into_iter().collect();
        found.sort_unstable();
        // Its field and its list, not its problem, and nothing of a decision
        assert_eq!(found, [3, 4, 5]);
    }
}
