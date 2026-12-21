//! An issue of a project, as `issues.py` of the uspecs-specshub skill reads it since 0.35: a file `issues/I-<n>.md`, titled
//! `# I-<n>: <what is wrong>`, then a GitHub alert with its fields, coloured by its severity (Issue-BR-1).

use std::sync::LazyLock;

use regex::Regex;

use crate::question::Severity;

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

/// The fields of the alert of an issue, in their order, and those it must have.
pub const FIELDS: [&str; 6] = ["owner", "severity", "path", "subsystem", "consequence", "fix"];
pub const REQUIRED: [&str; 5] = ["owner", "severity", "path", "consequence", "fix"];

static TITLE: LazyLock<Regex> = LazyLock::new(|| re(r"^#\s+(I-[1-9][0-9]*):\s+(\S.*)$"));
static FILE: LazyLock<Regex> = LazyLock::new(|| re(r"^I-[1-9][0-9]*\.md$"));
static ALERT: LazyLock<Regex> = LazyLock::new(|| re(r"^> \[!(CAUTION|WARNING|NOTE|TIP|IMPORTANT)\]\s*$"));
static FIELD: LazyLock<Regex> = LazyLock::new(|| re(r"^>\s?- ([a-z_]+):\s*(.*)$"));
// The first line of the body of an issue of before 0.35, who fixes it and how
static LEGACY: LazyLock<Regex> = LazyLock::new(|| re(r"^// TODO\(([^)]*)\):?\s*(.*)$"));

/// The ID and the name of an issue, from the line of its title, `# I-4: A refused charge is retried forever`.
pub fn title_of(line: &str) -> Option<(String, String)> {
    TITLE.captures(line.trim()).map(|caps| (caps[1].to_string(), caps[2].trim().to_string()))
}

/// Whether a file name is that of an issue, `I-<n>.md`.
pub fn is_issue_file(name: &str) -> bool {
    FILE.is_match(name)
}

/// The alert of an issue: its kind, `CAUTION` or `WARNING`; its fields, each with its value and its line; and what is wrong with them, each
/// with its line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Head {
    pub alert: Option<String>,
    pub fields: Vec<(String, String, usize)>,
    pub faults: Vec<(usize, String)>,
}

impl Head {
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields.iter().find(|(known, _, _)| known == name).map(|(_, value, _)| value.as_str())
    }

    pub fn line_of(&self, name: &str) -> Option<usize> {
        self.fields.iter().find(|(known, _, _)| known == name).map(|(_, _, line)| *line)
    }

    pub fn severity(&self) -> Option<Severity> {
        self.field("severity").and_then(Severity::parse)
    }
}

/// The alert of a severity: `CAUTION` for high, `WARNING` for medium and low.
pub fn alert_of(severity: Severity) -> &'static str {
    if severity == Severity::High {
        "CAUTION"
    } else {
        "WARNING"
    }
}

/// The alert after the title of an issue, from the line `start`, counted from 0, up to `end`, as `read_head` of `issues.py` reads it.
pub fn read_head(lines: &[String], start: usize, end: usize) -> Head {
    let mut head = Head::default();
    let mut index = start;
    while index < end && lines[index].trim().is_empty() {
        index += 1;
    }
    let alert = if index < end { ALERT.captures(&lines[index]) } else { None };
    let Some(alert) = alert else {
        if index < end && LEGACY.is_match(lines[index].trim()) {
            head.faults.push((index + 1, "since 0.35 an issue has its fields in an alert, `> [!WARNING]`, then `> - owner: …`, in place of `// TODO(<who>):`; `uspecs.py fix` migrates it".to_string()));
        } else {
            let line = if end > start { index.min(end - 1) + 1 } else { start + 1 };
            head.faults.push((line, "an issue has its fields in an alert under its title, `> [!CAUTION]` or `> [!WARNING]`, then `> - owner: …`, one per line".to_string()));
        }
        return head;
    };
    head.alert = Some(alert[1].to_string());
    let alert_line = index + 1;
    index += 1;
    while index < end && lines[index].starts_with('>') {
        let entry = FIELD.captures(&lines[index]).filter(|entry| FIELDS.contains(&&entry[1]) && head.field(&entry[1]).is_none());
        match entry {
            Some(entry) => head.fields.push((entry[1].to_string(), entry[2].trim().to_string(), index + 1)),
            None => head.faults.push((index + 1, format!("a line of the alert of an issue is a field, once, one of {}: {}", FIELDS.join(", "), lines[index]))),
        }
        index += 1;
    }
    for name in FIELDS.iter().filter(|name| REQUIRED.contains(name)) {
        if head.field(name).is_none() {
            head.faults.push((alert_line, format!("no `> - {name}:` in the alert")));
        }
    }
    let severity = head.field("severity").unwrap_or_default().to_string();
    let alert = head.alert.clone().unwrap_or_default();
    match Severity::parse(&severity) {
        None if !severity.is_empty() => head.faults.push((alert_line, format!("the severity of an issue is `high`, `medium`, or `low`, and `{severity}` is none"))),
        Some(known) if alert_of(known) != alert => head.faults.push((alert_line, format!("an issue of severity `{severity}` is a `[!{}]`, not a `[!{alert}]`", alert_of(known)))),
        _ => {}
    }
    head
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }

    #[test]
    fn reads_the_alert_of_an_issue() {
        let text = lines("# I-1: A refused charge is retried forever\n\n> [!CAUTION]\n> - owner: [library/JaneDoe]\n> - severity: high\n> - path: `payments/provider.go`\n> - consequence: sent again\n> - fix: stop after five\n\nDetails.");
        assert_eq!(title_of(&text[0]), Some(("I-1".to_string(), "A refused charge is retried forever".to_string())));
        let head = read_head(&text, 1, text.len());
        assert!(head.faults.is_empty(), "{:?}", head.faults);
        assert_eq!(head.severity(), Some(Severity::High));
        assert_eq!(head.field("fix"), Some("stop after five"));
        assert_eq!(head.line_of("owner"), Some(4));
    }

    #[test]
    fn finds_what_is_wrong() {
        let text = lines("# I-2: X\n\n> [!WARNING]\n> - owner: [library/JaneDoe]\n> - severity: high\n> - size: 3");
        let head = read_head(&text, 1, text.len());
        let faults: Vec<&str> = head.faults.iter().map(|(_, fault)| fault.as_str()).collect();
        assert!(faults.iter().any(|fault| fault.starts_with("a line of the alert")));
        assert!(faults.contains(&"no `> - path:` in the alert"));
        assert!(faults.contains(&"an issue of severity `high` is a `[!CAUTION]`, not a `[!WARNING]`"));
        let legacy = lines("# X\n\n// TODO(Team): fix it\n\n- path: `a`");
        assert!(read_head(&legacy, 1, legacy.len()).faults[0].1.starts_with("since 0.35"));
    }
}
