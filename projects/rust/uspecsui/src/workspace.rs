//! The workspace of a hub, as `.uspecs/specshub.yml` names its folders: beside its products, which have models of their own, its Library,
//! with its design systems and its rule sets, its deliverables, and its projects, each read as the Markdown of its files, off the UI thread.
//!
//! The pages of the workspace are keyed by their place in it: `library`, `library/code-rules`, `library/code-rules/python`, a rule
//! `library/code-rules/python#CR-2`, `deliverable/uspecsui`, `project/uspecs3`, its parts `project/uspecs3/scope`,
//! `project/uspecs3/architecture`, `project/uspecs3/rules`, and a rule of its own `project/uspecsui#CR-1`.

use std::path::{Path, PathBuf};

/// The file that makes a folder a workspace.
pub const CONFIG: &str = ".uspecs/specshub.yml";

/// The folders of a workspace, relative to its root, as its config names them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub products: Vec<String>,
    pub deliverables: Vec<String>,
    pub projects: Vec<String>,
    pub library: Option<String>,
}

/// The config of a workspace: each key a value or a list in brackets, `products: [specs/products]`, comments and anything else skipped.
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
            "products" => config.products = list,
            "deliverables" => config.deliverables = list,
            "projects" => config.projects = list,
            "library" => config.library = list.into_iter().next(),
            _ => {}
        }
    }
    config
}

/// The root of the workspace that a folder is in: the folder, or the nearest above it, with `.uspecs/specshub.yml`.
pub fn root_of(folder: &Path) -> Option<PathBuf> {
    folder.ancestors().find(|folder| folder.join(CONFIG).is_file()).map(Path::to_path_buf)
}

/// The config of the workspace at a root.
pub fn config_of(root: &Path) -> Option<Config> {
    std::fs::read_to_string(root.join(CONFIG)).ok().map(|text| parse_config(&text))
}

/// A Markdown file of the workspace: its path from the root, its title, its description, its fields, `- key: value` after the
/// description, and its sections, each by its `##` heading.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Doc {
    pub path: String,
    pub title: String,
    pub description: String,
    pub fields: Vec<(String, String)>,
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

pub fn parse_doc(path: &str, text: &str) -> Doc {
    let lines: Vec<String> = text.lines().map(|line| line.trim_end().to_string()).collect();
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
            Some(field) => doc.fields.push(field),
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
}

fn parse_topic(path: &str, text: &str) -> Topic {
    let doc = parse_doc(path, text);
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
    Topic { path: path.to_string(), title: doc.title, rules }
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
    /// What its scope takes: the patterns of its `## Scope`, or the folders and files at its root, folders ending in `/`.
    pub scope: Vec<String>,
    /// Its components and its subsystems: each name, and what it is.
    pub components: Vec<(String, String)>,
    pub own: Vec<RuleSet>,
}

impl Project {
    pub fn rules(&self) -> impl Iterator<Item = &Rule> + '_ {
        self.own.iter().flat_map(RuleSet::rules)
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
}

/// What a key of a page names in the workspace.
pub enum Place<'a> {
    Library(&'a Library),
    Kind(&'a LibraryKind),
    Set(&'a LibraryKind, &'a RuleSet),
    Rule(&'a RuleSet, &'a Rule),
    Deliverable(&'a Doc),
    Project(&'a Project),
    Part(&'a Project, &'static str),
    ProjectRule(&'a Project, &'a Rule),
}

impl Workspace {
    pub fn place(&self, key: &str) -> Option<Place<'_>> {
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

/// The path of a file from the root, with `/`.
fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

fn read(root: &Path, path: &Path) -> Option<Doc> {
    std::fs::read_to_string(path).ok().map(|text| parse_doc(&relative(root, path), &text))
}

/// The entries of a folder, by their names: its subfolders, then its Markdown files, the index left out.
fn entries(folder: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(folder) else { return (Vec::new(), Vec::new()) };
    let mut folders = Vec::new();
    let mut files = Vec::new();
    for entry in read.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            folders.push(path);
        } else if name.ends_with(".md") && name != "_index.md" && name != "README.md" {
            files.push(path);
        }
    }
    folders.sort();
    files.sort();
    (folders, files)
}

fn read_set(root: &Path, folder: &Path) -> RuleSet {
    let name = folder.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let index = read(root, &folder.join("_index.md"));
    let (_, files) = entries(folder);
    let topics = files.iter().filter_map(|file| std::fs::read_to_string(file).ok().map(|text| parse_topic(&relative(root, file), &text))).collect();
    RuleSet { name, folder: relative(root, folder), index, topics, empty: false }
}

fn read_library(root: &Path, folder: &str) -> Option<Library> {
    let path = root.join(folder);
    if !path.is_dir() {
        return None;
    }
    let mut kinds = Vec::new();
    for (kind, title, code, all) in LIBRARY_KINDS {
        let (sets, _) = entries(&path.join(kind));
        let mut sets: Vec<RuleSet> = sets.iter().map(|set| read_set(root, set)).collect();
        // The default first, an empty one where the kind has none, as it holds for all with no rule yet
        sets.sort_by_key(|set| set.name != "default");
        if !all.is_empty() && !sets.iter().any(|set| set.name == "default") {
            sets.insert(0, RuleSet { name: "default".to_string(), folder: format!("{folder}/{kind}/default"), empty: true, ..RuleSet::default() });
        }
        kinds.push(LibraryKind { folder: kind.to_string(), title: title.to_string(), code: code.to_string(), sets });
    }
    Some(Library { folder: folder.to_string(), index: read(root, &path.join("_index.md")), kinds })
}

/// The entries of a scope: the patterns of the `gitignore` block of `## Scope` that take files, else the folders and the files at the
/// root of the project, but those that a build makes.
fn scope_of(root: &Path, project_root: &str, doc: &Doc) -> Vec<String> {
    let patterns: Vec<String> = doc
        .section("Scope")
        .map(|section| section.lines.iter().map(|line| line.trim()).filter(|line| line.starts_with('/')).map(|line| line.trim_start_matches('/').to_string()).collect())
        .unwrap_or_default();
    if !patterns.is_empty() {
        return patterns;
    }
    let folder = root.join(project_root.trim_start_matches("./"));
    let Ok(read) = std::fs::read_dir(&folder) else { return Vec::new() };
    let mut folders = Vec::new();
    let mut files = Vec::new();
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || matches!(name.as_str(), "target" | "node_modules" | "dist") {
            continue;
        }
        if entry.path().is_dir() { folders.push(format!("{name}/")) } else { files.push(name) }
    }
    folders.sort();
    files.sort();
    folders.extend(files);
    folders
}

/// The components and the subsystems of a project: the name of each, before its paths, and what it is, after its first `: `.
fn components_of(doc: &Doc) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for title in ["Components", "Subsystems"] {
        let Some(section) = doc.section(title) else { continue };
        for line in &section.lines {
            let Some(text) = line.strip_prefix("- ") else { continue };
            let (head, what) = text.split_once(": ").unwrap_or((text, ""));
            let name = head.split(',').next().unwrap_or(head).trim();
            // A subsystem of a file of its own is a link, `[Payments](subsystems/payments.md)`
            let name = name.strip_prefix('[').and_then(|rest| rest.split_once(']')).map_or(name, |(name, _)| name);
            found.push((name.to_string(), what.trim().to_string()));
        }
    }
    found
}

fn read_project(root: &Path, file: &Path) -> Option<Project> {
    let doc = read(root, file)?;
    let name = doc_name(&doc).to_string();
    let folder = file.parent().map(|parent| relative(root, parent)).unwrap_or_default();
    let project_root = doc.field("root").unwrap_or_default().trim_matches('`').to_string();
    let scope = scope_of(root, &project_root, &doc);
    let components = components_of(&doc);
    let own = ["code-rules", "spec-rules"]
        .iter()
        .map(|sub| file.with_file_name(sub))
        .filter(|sub| sub.is_dir())
        .map(|sub| read_set(root, &sub))
        .filter(|set| set.rules().next().is_some())
        .collect();
    Some(Project { name, doc, folder, root: project_root, scope, components, own })
}

/// Reads the workspace at a root.
pub fn read_workspace(root: &Path) -> Option<Workspace> {
    let config = config_of(root)?;
    let library = config.library.as_deref().and_then(|folder| read_library(root, folder));
    let mut deliverables = Vec::new();
    for folder in &config.deliverables {
        let (_, files) = entries(&root.join(folder));
        deliverables.extend(files.iter().filter_map(|file| read(root, file)));
    }
    let mut projects = Vec::new();
    for folder in &config.projects {
        let (folders, files) = entries(&root.join(folder));
        for sub in folders {
            let name = sub.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
            projects.extend(read_project(root, &sub.join(format!("{name}.md"))));
        }
        projects.extend(files.iter().filter_map(|file| read_project(root, file)));
    }
    projects.sort_by(|a, b| a.name.cmp(&b.name));
    let name = root.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    Some(Workspace { root: root.to_path_buf(), name, config, library, deliverables, projects })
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
