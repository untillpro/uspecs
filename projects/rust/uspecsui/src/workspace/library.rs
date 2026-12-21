//! The Library of a specifications hub: its kinds, its rule sets and their topics and rules, and its design systems with their
//! components.

use super::*;

/// A rule of a rule set: `### CR-2: All text is UTF-8, explicitly` under `## Rules` of a file of the set, with its status, and its text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub path: String,
    pub line: usize,
    pub status: Option<String>,
    pub fields: Vec<(String, String)>,
    /// Its text, its fields left out.
    pub lines: Vec<String>,
}

/// A file of the rules of a rule set, a topic, e.g. `scripts.md`, titled `# Scripts`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Topic {
    pub path: String,
    pub title: String,
    pub rules: Vec<Rule>,
    /// Its file, its rules left out.
    pub doc: Doc,
}

pub(super) fn parse_topic(path: &str, text: &str) -> Topic {
    let mut doc = parse_doc(path, text);
    let mut rules = Vec::new();
    if let Some(section) = doc.section("Rules") {
        let mut current: Option<Rule> = None;
        for (offset, line) in section.lines.iter().enumerate() {
            if let Some(head) = line.strip_prefix("### ") {
                rules.extend(current.take());
                let (id, name) = head.split_once(':').map_or((head.trim(), ""), |(id, name)| (id.trim(), name.trim()));
                current = Some(Rule { id: id.to_string(), name: name.to_string(), path: path.to_string(), line: section.first + offset, ..Rule::default() });
            } else if let Some(rule) = current.as_mut() {
                match field_of(line) {
                    Some((key, value)) => {
                        if key == "status" {
                            rule.status = Some(value.clone());
                        }
                        rule.fields.push((key, value));
                    }
                    None => rule.lines.push(line.clone()),
                }
            }
        }
        rules.extend(current);
    }
    for rule in rules.iter_mut() {
        trim_blank(&mut rule.lines);
    }
    doc.sections.retain(|section| section.title != "Rules");
    Topic { path: path.to_string(), title: doc.title.clone(), rules, doc }
}

/// A rule set of the Library, or a design system: its name, its folder, its index, if it has one, and its topics; an empty default
/// is a set of no folder, which holds for every product or project of its kind once its first rule makes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuleSet {
    pub name: String,
    pub folder: String,
    pub index: Option<Doc>,
    pub topics: Vec<Topic>,
    pub empty: bool,
    /// The components of a design system, the files of its `components/`, by name, case aside.
    pub components: Vec<DesignComponent>,
}

impl RuleSet {
    pub fn rules(&self) -> impl Iterator<Item = &Rule> + '_ {
        self.topics.iter().flat_map(|topic| topic.rules.iter())
    }

    pub fn component(&self, name: &str) -> Option<&DesignComponent> {
        self.components.iter().find(|component| component.name == name)
    }
}

/// A text with each link by a definition, `[label]` or `[text][label]`, written inline, `[label](target)` or `[text](target)`, by the
/// definitions of its file; a label with no definition, a link written inline, and a code span, as they are.
pub fn linked(text: &str, refs: &[(String, String)]) -> String {
    let target_of = |label: &str| refs.iter().find(|(own, _)| own == label).map(|(_, target)| target.as_str());
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(['[', '`']) {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        if rest.as_bytes()[at] == b'`' {
            let end = after.find('`').map_or(rest.len(), |end| at + end + 2);
            out.push_str(&rest[at..end]);
            rest = &rest[end..];
            continue;
        }
        let found = after.find(']').filter(|&end| !after[..end].contains('[')).and_then(|end| {
            let label = &after[..end];
            let next = &after[end + 1..];
            if next.starts_with('(') {
                return None;
            }
            // A full reference, `[text][label]`, ends at the `]` of its label
            if let Some(second) = next.strip_prefix('[') {
                let close = second.find(']').filter(|&close| !second[..close].contains('['))?;
                return target_of(&second[..close]).map(|target| (end + 2 + close, format!("[{label}]({target})")));
            }
            target_of(label).map(|target| (end, format!("[{label}]({target})")))
        });
        match found {
            Some((end, link)) => {
                out.push_str(&link);
                rest = &after[end + 1..];
            }
            None => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A component of a design system of the Library, a file of its `components/`, `# Button: Button`: its ID, its title, the name of its
/// custom element, `- tag:`, its status, and its file; the names of the groups that hold it, from the outermost, none when it is in no
/// group, and the rank of the innermost in the order of the index.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DesignComponent {
    pub name: String,
    pub title: String,
    pub tag: String,
    pub status: String,
    pub doc: Doc,
    pub group: Vec<String>,
    pub order: usize,
}

impl DesignComponent {
    /// A component from its file: its fields go on after a field whose value is a list, such as `- upstreams:`, its lines joined into
    /// its value, and its text after them.
    pub fn of(mut doc: Doc) -> Self {
        let mut fields = std::mem::take(&mut doc.fields);
        let mut text = Vec::new();
        let mut listed = true;
        for line in std::mem::take(&mut doc.intro) {
            if listed {
                if let Some(field) = field_of(&line) {
                    fields.push(field);
                    continue;
                }
                if line.starts_with("  ") {
                    if let Some((_, value)) = fields.last_mut() {
                        let item = line.trim().trim_start_matches("- ");
                        if !value.is_empty() {
                            value.push_str(", ");
                        }
                        value.push_str(item);
                    }
                    continue;
                }
                listed = false;
            }
            text.push(line);
        }
        trim_blank(&mut text);
        // Its links by a definition, `[library/Jane]`, written inline, so that they open what they name as an inline link does
        doc.fields = fields.into_iter().map(|(key, value)| (key, linked(&value, &doc.refs))).collect();
        doc.intro = text.iter().map(|line| linked(line, &doc.refs)).collect();
        doc.description = linked(&doc.description, &doc.refs);
        let (name, title) = doc.title.split_once(':').map_or((doc.title.trim(), ""), |(name, title)| (name.trim(), title.trim()));
        let field = |key: &str| doc.field(key).unwrap_or_default().trim().trim_matches('`').to_string();
        DesignComponent { name: name.to_string(), title: title.to_string(), tag: field("tag"), status: field("status"), doc, ..DesignComponent::default() }
    }
}

/// The kinds of the Library, in the order of the tree: their folders, their titles, the code of their tiles, and what an empty
/// default holds for.
pub const LIBRARY_KINDS: [(&str, &str, &str, &str); 4] = [
    ("design-systems", "Design systems", "DS", ""),
    ("product-spec-rules", "Product specification rule sets", "RS", "all products"),
    ("project-spec-rules", "Project specification rule sets", "RS", "all projects"),
    ("code-rules", "Code rule sets", "RS", "all projects"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LibraryKind {
    pub folder: String,
    pub title: String,
    pub code: String,
    pub sets: Vec<RuleSet>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Library {
    pub folder: String,
    pub index: Option<Doc>,
    pub kinds: Vec<LibraryKind>,
    /// Its origins, `origins/`, a file each, which the components of its design systems, and the projects as their owners, link as `library/<ID>`.
    pub origins: Vec<Doc>,
    /// The first product of the hub, whose model holds its origins, as that of each does, to open them in.
    pub taker: Option<String>,
}
