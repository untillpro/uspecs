//! The search of the tree by contents in the files of a specifications hub itself: its deliverables, its projects, its rule sets, its
//! rules, and its design systems and their components, with their lines that match.

use super::*;
use crate::workspace::Doc;

/// A line of Markdown as the tree shows it: no bullet, no backticks, and a link by its label.
fn line_of(line: &str) -> String {
    let line = line.trim();
    hub_plain(line.strip_prefix("- ").unwrap_or(line))
}

/// The text of a file, a line each: its description, its fields, and its sections.
fn lines_of(doc: &Doc) -> Vec<String> {
    let mut lines = vec![line_of(&doc.description)];
    lines.extend(doc.fields.iter().map(|(key, value)| format!("{}: {}", spell_key(key), line_of(value))));
    lines.extend(doc.part_owners.iter().chain(&doc.intro).map(|line| line_of(line)));
    for section in &doc.sections {
        lines.push(section.title.clone());
        lines.extend(section.lines.iter().map(|line| line_of(line)));
    }
    lines
}

/// Keeps what matches of a page, by its key: the matches in its name, which its row shows, and its lines that match.
fn take(found: &mut HashMap<String, Found>, key: String, name: &str, mut lines: Vec<String>, text: &str) {
    let in_row = occurrences(name, text);
    lines.retain(|line| occurrences(line, text) > 0);
    if in_row > 0 || !lines.is_empty() {
        found.insert(key, Found { in_row, lines });
    }
}

/// The text of a rule set beside its rules: its index, and the titles and the texts of its topics.
fn set_lines(set: &RuleSet) -> Vec<String> {
    let mut lines: Vec<String> = set.index.iter().flat_map(lines_of).collect();
    for topic in &set.topics {
        lines.push(topic.title.clone());
        lines.extend(lines_of(&topic.doc));
    }
    lines
}

fn take_rules<'a>(found: &mut HashMap<String, Found>, holder: &str, rules: impl Iterator<Item = &'a ws::Rule>, text: &str) {
    for rule in rules {
        let mut lines: Vec<String> = rule.lines.iter().map(|line| line_of(line)).collect();
        lines.extend(rule.fields.iter().map(|(key, value)| format!("{}: {}", spell_key(key), line_of(value))));
        take(found, format!("{holder}#{}", rule.id), &format!("{}: {}", rule.id, rule.name), lines, text);
    }
}

/// What holds a text, in lower case, in the files of a specifications hub, by the keys of their pages: a rule apart from its rule set, and a
/// subsystem with a file of its own apart from its project.
pub(in crate::app) fn search_hub(workspace: &Workspace, text: &str) -> HashMap<String, Found> {
    let mut found = HashMap::new();
    for kind in workspace.library.iter().flat_map(|library| &library.kinds) {
        for set in kind.sets.iter().filter(|set| !set.empty) {
            let key = format!("library/{}/{}", kind.folder, set.name);
            take_rules(&mut found, &key, set.rules(), text);
            for component in &set.components {
                take(&mut found, format!("{key}/{}", component.name), &format!("{}: {}", component.name, component.title), lines_of(&component.doc), text);
            }
            take(&mut found, key, &set.name, set_lines(set), text);
        }
    }
    for doc in &workspace.deliverables {
        take(&mut found, format!("deliverable/{}", doc_name(doc)), doc_name(doc), lines_of(doc), text);
    }
    for project in &workspace.projects {
        let key = format!("project/{}", project.name);
        take_rules(&mut found, &key, project.rules(), text);
        let mut lines = lines_of(&project.doc);
        lines.extend(project.own.iter().flat_map(set_lines));
        for part in project.all_components() {
            if let Some(doc) = &part.doc {
                take(&mut found, format!("{key}/architecture/{}", part.name), &part.name, lines_of(doc), text);
            }
        }
        take(&mut found, key, &project.name, lines, text);
    }
    found
}

/// The lines of a page of the specifications hub that match, under its row, as many as the tree still shows.
pub(super) fn doc_lines(view: &HubView, key: &str, depth: usize) -> Vec<Element> {
    let Some(found) = view.docs.get(key) else { return Vec::new() };
    let mut nth = found.in_row;
    found
        .lines
        .iter()
        .filter_map(|line| {
            let at = nth;
            nth += occurrences(line, &view.searched);
            take_line().then(|| hit_row(view.state, key, Page::Hub(key.to_string()), line, &view.searched, at, 4 + depth * 12))
        })
        .collect()
}
