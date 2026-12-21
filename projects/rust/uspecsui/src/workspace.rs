//! The folders of a hub, as `.specshub/hub.yml` names them: beside its products, which have models of their own, its Library,
//! with its design systems and its rule sets, its deliverables, and its projects, each read as the Markdown of its files, off the UI thread.
//!
//! The pages of the specifications hub are keyed by their place in it: `library`, `library/code-rules`, `library/code-rules/python`, a rule
//! `library/code-rules/python#CR-2`, `deliverable/uspecsui`, `project/uspecs3`, its parts `project/uspecs3/scope`,
//! `project/uspecs3/architecture`, `project/uspecs3/rules`, and a rule of its own `project/uspecsui#CR-1`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use uspecs_model::hub_config;

mod issues;
mod marks;
mod owners;
mod problems;
mod reader;
mod scope;

pub use issues::*;
pub use marks::*;
pub use owners::*;
pub use problems::*;
pub use reader::*;
pub use scope::*;

/// The folders of a hub, relative to its root, as its config names them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub name: Option<String>,
    pub products: Vec<String>,
    pub deliverables: Vec<String>,
    pub projects: Vec<String>,
    pub library: Option<String>,
}

/// The config of a specifications hub: each key a value or a list in brackets, `products: [specs/products]`, comments and anything else skipped.
pub fn parse_config(text: &str) -> Config {
    let mut config = Config::default();
    for line in text.lines() {
        let line = line.split(" #").next().unwrap_or_default().trim();
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim();
        let list: Vec<String> = value
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .map(|part| part.trim().trim_matches('"').trim_matches('\'').trim_end_matches('/').to_string())
            .filter(|part| !part.is_empty())
            .collect();
        match key.trim() {
            "name" => config.name = list.into_iter().next(),
            "products" => config.products = list,
            "deliverables" => config.deliverables = list,
            "projects" => config.projects = list,
            "library" => config.library = list.into_iter().next(),
            _ => {}
        }
    }
    config
}

/// The root of the specifications hub that a folder is in: the folder, or the nearest above it, with `.specshub/hub.yml`, or `.uspecs/specshub.yml` before 0.24.
pub fn root_of(folder: &Path) -> Option<PathBuf> {
    folder.ancestors().find(|folder| hub_config(folder).is_some()).map(Path::to_path_buf)
}

/// What `--open` names, by its hub too: `<hub>/<product>:<id>` is `<product>:<id>` of the hub whose `name:` is `<hub>`, as the counters
/// of its IDs name the product; anything else as it is; the name of another hub, or a hub with no name, an error.
pub fn unhub(open: &str, hub: Option<&str>) -> Result<String, String> {
    let Some((product, id)) = open.split_once(':') else { return Ok(open.to_string()) };
    let Some((named, product)) = product.split_once('/') else { return Ok(open.to_string()) };
    match hub {
        Some(hub) if hub == named => Ok(format!("{product}:{id}")),
        Some(hub) => Err(format!("{open}: the hub opened is {hub}, not {named}")),
        None => Err(format!("{open}: the folder opened is in no hub with a name")),
    }
}

/// The config of the specifications hub at a root, its Library `specs/library` when it names none.
pub fn config_of(root: &Path) -> Option<Config> {
    let mut config = hub_config(root).and_then(|config| std::fs::read_to_string(config).ok()).map(|text| parse_config(&text))?;
    config.library.get_or_insert_with(|| "specs/library".to_string());
    Some(config)
}

/// A Markdown file of the specifications hub: its path from the root, its title, its description, its fields, `- key: value` after the
/// description, and its sections, each by its `##` heading.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Doc {
    pub path: String,
    pub title: String,
    pub description: String,
    pub fields: Vec<(String, String)>,
    /// The lines of the list under `- part_owners:`, of a project whose parts have owners of their own.
    pub part_owners: Vec<String>,
    /// The lines after the fields and before the first section, such as the table of a Library.
    pub intro: Vec<String>,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    pub title: String,
    /// The line of its heading, from 1.
    pub line: usize,
    /// The line of the first of its lines, from 1.
    pub first: usize,
    pub lines: Vec<String>,
}

impl Doc {
    pub fn field(&self, key: &str) -> Option<&str> {
        self.fields.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str())
    }

    pub fn section(&self, title: &str) -> Option<&Section> {
        self.sections.iter().find(|section| section.title == title)
    }

    /// The names a field lists, separated by commas, e.g. `code_rule_sets: python, go`.
    pub fn names(&self, key: &str) -> Vec<String> {
        self.field(key).map_or_else(Vec::new, |value| value.split(',').map(|name| name.trim().trim_matches('`').to_string()).filter(|name| !name.is_empty()).collect())
    }
}

/// A field, `- key: value`, its key in lower case and underscores.
fn field_of(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("- ")?;
    let (key, value) = rest.split_once(':')?;
    let ok = !key.is_empty() && key.chars().all(|char| char.is_ascii_lowercase() || char == '_' || char.is_ascii_digit());
    ok.then(|| (key.to_string(), value.trim().to_string()))
}

/// Whether a line is a link definition, `[library/JaneDoe]: ../../library/origins/JaneDoe.md`, which the checker writes at the end of a file.
fn is_definition(line: &str) -> bool {
    line.strip_prefix('[').and_then(|rest| rest.split_once("]: ")).is_some_and(|(label, target)| !label.contains(']') && !target.trim().contains(' '))
}

/// A file without the link definitions at its end, which no page shows.
pub fn parse_doc(path: &str, text: &str) -> Doc {
    let mut lines: Vec<String> = text.lines().map(|line| line.trim_end().to_string()).collect();
    trim_blank(&mut lines);
    while lines.last().is_some_and(|line| is_definition(line)) {
        lines.pop();
    }
    let mut doc = Doc { path: path.to_string(), ..Doc::default() };
    let mut at = 0;
    while at < lines.len() && lines[at].trim().is_empty() {
        at += 1;
    }
    if let Some(title) = lines.get(at).and_then(|line| line.strip_prefix("# ")) {
        doc.title = title.trim().to_string();
        at += 1;
    }
    let first_section = lines.iter().position(|line| line.starts_with("## ")).unwrap_or(lines.len());
    // The description: the first paragraph after the title
    while at < first_section && lines[at].trim().is_empty() {
        at += 1;
    }
    let mut description = Vec::new();
    while at < first_section && !lines[at].trim().is_empty() && field_of(&lines[at]).is_none() && !lines[at].starts_with('|') && !lines[at].starts_with("- ") {
        description.push(lines[at].trim().to_string());
        at += 1;
    }
    doc.description = description.join(" ");
    while at < first_section && lines[at].trim().is_empty() {
        at += 1;
    }
    while at < first_section {
        match field_of(&lines[at]) {
            Some(field) => {
                let listed = field.0 == owners::PART_OWNERS;
                doc.fields.push(field);
                while listed && at + 1 < first_section && lines[at + 1].starts_with("  ") {
                    at += 1;
                    doc.part_owners.push(lines[at].clone());
                }
            }
            None => break,
        }
        at += 1;
    }
    doc.intro = lines[at.min(first_section)..first_section].to_vec();
    let mut current: Option<Section> = None;
    for (number, line) in lines.iter().enumerate().skip(first_section) {
        if let Some(title) = line.strip_prefix("## ") {
            doc.sections.extend(current.take());
            current = Some(Section { title: title.trim().to_string(), line: number + 1, first: 0, lines: Vec::new() });
        } else if let Some(section) = current.as_mut() {
            section.lines.push(line.clone());
        }
    }
    doc.sections.extend(current);
    for section in doc.sections.iter_mut() {
        let blank = section.lines.iter().take_while(|line| line.trim().is_empty()).count();
        section.first = section.line + 1 + blank;
        trim_blank(&mut section.lines);
    }
    trim_blank(&mut doc.intro);
    doc
}

fn trim_blank(lines: &mut Vec<String>) {
    while lines.first().is_some_and(|line| line.trim().is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
}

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

fn parse_topic(path: &str, text: &str) -> Topic {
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
}

impl RuleSet {
    pub fn rules(&self) -> impl Iterator<Item = &Rule> + '_ {
        self.topics.iter().flat_map(|topic| topic.rules.iter())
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

/// A component or a subsystem of a project, a line of `## Components` or `## Subsystems`: its name, its paths from the root of the
/// project, what it does, and where its line is; a subsystem with a file of its own holds its own components and subsystems, `parts`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Component {
    pub name: String,
    pub paths: Vec<String>,
    pub what: String,
    /// The file that lists it, from the root of the specifications hub, and its line there.
    pub path: String,
    pub line: usize,
    pub subsystem: bool,
    pub parts: Vec<Component>,
    /// The file of a subsystem with a file of its own, `subsystems/<ID>.md`, which its page draws as the Architecture of a project.
    pub doc: Option<Doc>,
}

/// A project: its file, its folder, the entries of its scope, its components, and its own rules, `code-rules/` and `spec-rules/` of its
/// folder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Project {
    pub name: String,
    pub doc: Doc,
    pub folder: String,
    /// The root of its files, as `root:` names it, e.g. `projects/rust/uspecsui/`.
    pub root: String,
    /// The patterns of its `## Scope`, matched from its root.
    pub matcher: Arc<Scope>,
    /// What its scope holds at its root: its folders, each ending in `/`, then its files.
    pub scope: Vec<String>,
    /// Its components, then its subsystems, each a subsystem with a file holding its own.
    pub components: Vec<Component>,
    /// The owners of some of its parts, where they are others than its `owner`.
    pub part_owners: Vec<PartOwner>,
    pub own: Vec<RuleSet>,
    /// The folders of its scope that no component holds, by their paths from its root, the topmost of each.
    pub loose: Vec<String>,
    /// Its issues, the files of `issues/`.
    pub issues: Vec<Doc>,
}

impl Project {
    pub fn rules(&self) -> impl Iterator<Item = &Rule> + '_ {
        self.own.iter().flat_map(RuleSet::rules)
    }

    /// Its components and its subsystems, at any depth.
    pub fn all_components(&self) -> Vec<&Component> {
        fn walk<'a>(list: &'a [Component], found: &mut Vec<&'a Component>) {
            for component in list {
                found.push(component);
                walk(&component.parts, found);
            }
        }
        let mut found = Vec::new();
        walk(&self.components, &mut found);
        found
    }

    pub fn component(&self, name: &str) -> Option<&Component> {
        self.all_components().into_iter().find(|component| component.name == name)
    }

    /// The component that a path of the project, from its root, is of: the one whose path holds it most closely.
    pub fn component_of(&self, path: &str) -> Option<&Component> {
        let path = path.trim_end_matches('/');
        let mut best: Option<(&Component, usize)> = None;
        for component in self.all_components() {
            for own in &component.paths {
                let own = own.trim_start_matches("./").trim_end_matches('/');
                let holds = !own.is_empty() && (path == own || path.starts_with(&format!("{own}/")));
                if holds && best.is_none_or(|(_, length)| own.len() > length) {
                    best = Some((component, own.len()));
                }
            }
        }
        best.map(|(component, _)| component)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Workspace {
    pub root: PathBuf,
    /// The name of the hub, the name of the folder of its root.
    pub name: String,
    pub config: Config,
    pub library: Option<Library>,
    pub deliverables: Vec<Doc>,
    pub projects: Vec<Project>,
    /// The open questions of all of it.
    pub marks: Vec<Mark>,
    /// The issues of its projects, which are no open questions.
    pub issues: Vec<CodeIssue>,
    /// Its problems, but those of its products, once it is checked.
    pub problems: Vec<HubProblem>,
}

/// What a key of a page names in the specifications hub.
pub enum Place<'a> {
    Library(&'a Library),
    Kind(&'a LibraryKind),
    Set(&'a LibraryKind, &'a RuleSet),
    Rule(&'a RuleSet, &'a Rule),
    Deliverable(&'a Doc),
    Project(&'a Project),
    Part(&'a Project, &'static str),
    ProjectRule(&'a Project, &'a Rule),
    Component(&'a Project, &'a Component),
    /// A folder or a file of a project, by its path from the root of the project.
    Dir(&'a Project, String),
    File(&'a Project, String),
}

impl Workspace {
    pub fn place(&self, key: &str) -> Option<Place<'_>> {
        // A component, a folder, or a file of a project, whose name or path may hold `/` or `#`
        if let Some(rest) = key.strip_prefix("project/") {
            let mut parts = rest.splitn(3, '/');
            if let (Some(name), Some(what), Some(path)) = (parts.next(), parts.next(), parts.next()) {
                let project = self.projects.iter().find(|one| one.name == name);
                match what {
                    "architecture" => return project.and_then(|project| project.component(path).map(|component| Place::Component(project, component))),
                    "dir" => return project.map(|project| Place::Dir(project, path.trim_end_matches('/').to_string())),
                    "file" => return project.map(|project| Place::File(project, path.to_string())),
                    _ => {}
                }
            }
        }
        let (path, rule) = key.split_once('#').map_or((key, None), |(path, rule)| (path, Some(rule)));
        let parts: Vec<&str> = path.split('/').collect();
        match parts.as_slice() {
            ["library"] => self.library.as_ref().map(Place::Library),
            ["library", kind] => self.kind(kind).map(Place::Kind),
            ["library", kind, set] => {
                let kind = self.kind(kind)?;
                let set = kind.sets.iter().find(|one| one.name == *set)?;
                match rule {
                    Some(id) => set.rules().find(|one| one.id == id).map(|one| Place::Rule(set, one)),
                    None => Some(Place::Set(kind, set)),
                }
            }
            ["deliverable", name] => self.deliverables.iter().find(|doc| doc_name(doc) == *name).map(Place::Deliverable),
            ["project", name] => {
                let project = self.projects.iter().find(|one| one.name == *name)?;
                match rule {
                    Some(id) => project.rules().find(|one| one.id == id).map(|one| Place::ProjectRule(project, one)),
                    None => Some(Place::Project(project)),
                }
            }
            ["project", name, part] => {
                let part: &'static str = match *part {
                    "scope" => "scope",
                    "architecture" => "architecture",
                    "rules" => "rules",
                    _ => return None,
                };
                self.projects.iter().find(|one| one.name == *name).map(|project| Place::Part(project, part))
            }
            _ => None,
        }
    }

    pub fn kind(&self, folder: &str) -> Option<&LibraryKind> {
        self.library.as_ref()?.kinds.iter().find(|kind| kind.folder == folder)
    }

    /// The rule sets of the Library that a product or a project takes: those its field names, and the default of the kind, which holds
    /// for all, whether it has rules yet or not.
    pub fn taken<'a>(&'a self, kind: &str, named: &[String]) -> Vec<&'a RuleSet> {
        let Some(kind) = self.kind(kind) else { return Vec::new() };
        kind.sets.iter().filter(|set| set.name == "default" || named.contains(&set.name)).collect()
    }
}

/// The name of a deliverable or of a project, the name of its file.
pub fn doc_name(doc: &Doc) -> &str {
    doc.path.rsplit('/').next().unwrap_or_default().trim_end_matches(".md")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config() {
        let config = parse_config("# a comment\nspecshub: \"0.21\"\nproducts: [specs/products]\ndeliverables: [specs/deliverables, more/]\nlibrary: specs/library\n");
        assert_eq!(config.products, ["specs/products"]);
        assert_eq!(config.deliverables, ["specs/deliverables", "more"]);
        assert_eq!(config.library.as_deref(), Some("specs/library"));
        assert_eq!(parse_config("name: shop\nproducts: []\n").name.as_deref(), Some("shop"));
    }

    #[test]
    fn open_by_hub() {
        assert_eq!(unhub("shop/ordering:UC-3", Some("shop")), Ok("ordering:UC-3".to_string()));
        assert_eq!(unhub("ordering:payment/Payment", Some("shop")), Ok("ordering:payment/Payment".to_string()));
        assert_eq!(unhub("library/code-rules/python#CR-2", Some("shop")), Ok("library/code-rules/python#CR-2".to_string()));
        assert!(unhub("other/ordering:UC-3", Some("shop")).is_err());
        assert!(unhub("shop/ordering:UC-3", None).is_err());
    }

    #[test]
    fn docs_and_rules() {
        let doc = parse_doc("p.md", "# uspecs3\n\nThe plugin.\n\n- root: `./`\n- code_rule_sets: python, go\n\n## Scope\n\n```gitignore\n/.claude/\n```\n");
        assert_eq!(doc.title, "uspecs3");
        assert_eq!(doc.description, "The plugin.");
        assert_eq!(doc.names("code_rule_sets"), ["python", "go"]);
        assert_eq!(doc.section("Scope").map(|section| section.line), Some(8));
        let topic = parse_topic("t.md", "# Scripts\n\n## Rules\n\n### CR-1: A rule\n\nIts text.\n\n- status: approved\n- when: always\n\n### CR-2: Another\n");
        assert_eq!(topic.rules.len(), 2);
        assert_eq!(topic.rules[0].id, "CR-1");
        assert_eq!(topic.rules[0].line, 5);
        assert_eq!(topic.rules[0].status.as_deref(), Some("approved"));
        assert_eq!(topic.rules[0].lines, ["Its text."]);
    }

    #[test]
    fn library_links_are_no_fields() {
        let doc = parse_doc("l.md", "# Library\n\nWhat is shared.\n\n- [code-rules/default](code-rules/default/_index.md): the rules\n");
        assert!(doc.fields.is_empty());
        assert_eq!(doc.intro.len(), 1);
    }
}
