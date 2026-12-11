//! The workspace of a hub, as `.uspecs/specshub.yml` names its folders: beside its products, which have models of their own, its Library,
//! with its design systems and its rule sets, its deliverables, and its projects, each read as the Markdown of its files, off the UI thread.
//!
//! The pages of the workspace are keyed by their place in it: `library`, `library/code-rules`, `library/code-rules/python`, a rule
//! `library/code-rules/python#CR-2`, `deliverable/uspecsui`, `project/uspecs3`, its parts `project/uspecs3/scope`,
//! `project/uspecs3/architecture`, `project/uspecs3/rules`, and a rule of its own `project/uspecsui#CR-1`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use globset::Glob;
use ignore::overrides::{Override, OverrideBuilder};
use ignore::{Match, WalkBuilder};

/// The file that makes a folder a workspace.
pub const CONFIG: &str = ".uspecs/specshub.yml";

/// The folders of a workspace, relative to its root, as its config names them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub name: Option<String>,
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

/// The root of the workspace that a folder is in: the folder, or the nearest above it, with `.uspecs/specshub.yml`.
pub fn root_of(folder: &Path) -> Option<PathBuf> {
    folder.ancestors().find(|folder| folder.join(CONFIG).is_file()).map(Path::to_path_buf)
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

/// A component or a subsystem of a project, a line of `## Components` or `## Subsystems`: its name, its paths from the root of the
/// project, what it does, and where its line is; a subsystem with a file of its own holds its own components and subsystems, `parts`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Component {
    pub name: String,
    pub paths: Vec<String>,
    pub what: String,
    /// The file that lists it, from the root of the workspace, and its line there.
    pub path: String,
    pub line: usize,
    pub subsystem: bool,
    pub parts: Vec<Component>,
}

/// The patterns of `## Scope` of a project, in the syntax of `.gitignore`, matched by the overrides of `ignore`, the crate of ripgrep,
/// so that the tree and the search take the same files: a pattern selects, `!` leaves out, the last that matches decides, a pattern
/// that matches a folder holding all under it; with no pattern that selects, the whole root, less what `!` leaves out.
#[derive(Clone, Debug)]
pub struct Scope {
    /// The root of the project, which the paths matched are from.
    pub root: PathBuf,
    /// The patterns, as written, those that `ignore` takes.
    pub lines: Vec<String>,
    overrides: Override,
    selecting: bool,
}

impl PartialEq for Scope {
    fn eq(&self, other: &Scope) -> bool {
        self.root == other.root && self.lines == other.lines
    }
}

impl Default for Scope {
    fn default() -> Scope {
        Scope { root: PathBuf::new(), lines: Vec::new(), overrides: Override::empty(), selecting: false }
    }
}

/// The names that a build or a tool makes, left out of a project unless a pattern selects them.
const MADE: [&str; 4] = [".git", "target", "node_modules", "dist"];

impl Scope {
    pub fn new(root: &Path, lines: &[String]) -> Scope {
        let mut builder = OverrideBuilder::new(root);
        let mut kept = Vec::new();
        for line in lines {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (bang, rest) = line.strip_prefix('!').map_or(("", line), |rest| ("!", rest));
            let body = rest.trim_end_matches('/');
            if body.trim_start_matches('/').is_empty() {
                continue;
            }
            // What is under a folder that a pattern matches, as Git takes it: `ignore` matches the path alone, and a walk need not
            // pass the folder, e.g. a listing of a folder under it
            let under = match (body.ends_with("/**"), body.contains('/')) {
                (true, _) => None,
                (false, true) => Some(format!("{bang}{body}/**")),
                (false, false) => Some(format!("{bang}**/{body}/**")),
            };
            if builder.add(line).is_ok() && under.is_none_or(|under| builder.add(&under).is_ok()) {
                kept.push(line.to_string());
            }
        }
        let overrides = builder.build().unwrap_or_else(|error| {
            tracing::warn!("the scope of {} is not read: {error}", root.display());
            Override::empty()
        });
        let selecting = kept.iter().any(|line| !line.starts_with('!'));
        Scope { root: root.to_path_buf(), lines: kept, overrides, selecting }
    }

    /// Whether a path from the root, with `/`, a folder or a file, is in the scope.
    pub fn holds(&self, path: &str, dir: bool) -> bool {
        match self.overrides.matched(path, dir) {
            Match::Whitelist(_) => true,
            Match::Ignore(_) => false,
            Match::None => !self.selecting,
        }
    }

    /// Whether a folder from the root leads to what a pattern selects under it, such as `projects` to `/projects/uspecs/`: a pattern
    /// with no `/` but at its end matches at any depth, and an anchored one whose first parts match those of the folder.
    fn leads(&self, dir: &str) -> bool {
        let parts: Vec<&str> = dir.split('/').collect();
        self.lines.iter().filter(|line| !line.starts_with('!')).any(|line| {
            let body = line.trim_end_matches('/');
            if !body.contains('/') {
                return true;
            }
            let globs: Vec<&str> = body.trim_start_matches('/').split('/').collect();
            for (at, part) in parts.iter().enumerate() {
                match globs.get(at) {
                    Some(&"**") => return true,
                    Some(glob) if Glob::new(glob).is_ok_and(|glob| glob.compile_matcher().is_match(part)) => {}
                    _ => return false,
                }
            }
            globs.len() > parts.len()
        })
    }

    /// Whether a folder or a file of the project, by its path from the root, shows in the tree and is searched: what the scope holds,
    /// or a folder that leads to it; a name with a dot first, or one that a build makes, only when a pattern selects it.
    pub fn admits(&self, path: &str, dir: bool) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        let shown = self.holds(path, dir) || (dir && self.selecting && self.leads(path));
        let hidden = name == ".git" || ((name.starts_with('.') || MADE.contains(&name)) && !(self.selecting && shown));
        shown && !hidden
    }

    /// A walk of the project from a folder of it, as ripgrep walks: what Git ignores left out, then what the scope does not admit, a
    /// folder it does not admit not entered.
    pub fn walker(&self, start: &Path) -> WalkBuilder {
        let mut builder = WalkBuilder::new(start);
        builder.hidden(false).follow_links(true).overrides(self.overrides.clone());
        let scope = self.clone();
        builder.filter_entry(move |entry| {
            if entry.depth() == 0 {
                return true;
            }
            let Ok(path) = entry.path().strip_prefix(&scope.root) else { return false };
            scope.admits(&slashed(path), is_dir(entry.path(), entry.file_type()))
        });
        builder
    }
}

/// A path with `/` between its parts.
pub fn slashed(path: &Path) -> String {
    path.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

/// Whether an entry is a folder, or a link to one.
fn is_dir(path: &Path, kind: Option<std::fs::FileType>) -> bool {
    kind.is_some_and(|kind| kind.is_dir() || (kind.is_symlink() && path.is_dir()))
}

/// The patterns of `## Scope`, the lines of its fenced block.
fn scope_lines(doc: &Doc) -> Vec<String> {
    let Some(section) = doc.section("Scope") else { return Vec::new() };
    let mut fenced = false;
    let mut found = Vec::new();
    for line in &section.lines {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if fenced {
            found.push(line.clone());
        }
    }
    found
}

/// A folder or a file of a project: its name, and its size, a file's.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    pub size: u64,
}

/// A path from a root with `/`, as a path of the system, a part at a time, so that it compares with what the system gives.
pub fn join(root: &Path, path: &str) -> PathBuf {
    let mut full = root.to_path_buf();
    for part in path.split('/').filter(|part| !part.is_empty() && *part != ".") {
        full.push(part);
    }
    full
}

/// The folders, then the files, of a folder of a project, `dir` from its root, those that its scope admits and Git does not ignore,
/// as the walk of the search takes them.
pub fn list_dir(scope: &Scope, dir: &str) -> std::io::Result<Vec<Entry>> {
    let start = join(&scope.root, dir);
    std::fs::read_dir(&start)?;
    let mut found = Vec::new();
    for entry in scope.walker(&start).max_depth(Some(1)).build().flatten() {
        if entry.depth() == 0 {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let dir = is_dir(entry.path(), entry.file_type());
        let size = if dir { 0 } else { entry.metadata().map_or(0, |meta| meta.len()) };
        found.push(Entry { name, dir, size });
    }
    found.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(found)
}

/// A file of a project as its page shows it: its size, and its text, its first megabyte at most, or none when it is not text.
#[derive(Clone, Debug, PartialEq)]
pub struct FileText {
    pub size: u64,
    pub text: Option<String>,
    pub cut: bool,
}

/// What a page shows of a file at most.
pub const SHOWN: usize = 1024 * 1024;

pub fn read_file(path: &Path) -> std::io::Result<FileText> {
    use std::io::Read;
    let size = std::fs::metadata(path)?.len();
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.take(SHOWN as u64).read_to_end(&mut bytes)?;
    let cut = size > SHOWN as u64;
    if bytes.iter().take(8192).any(|&byte| byte == 0) {
        return Ok(FileText { size, text: None, cut });
    }
    // A character that the megabyte cuts in two is dropped
    let text = match String::from_utf8(bytes) {
        Ok(text) => Some(text),
        Err(error) => {
            let valid = error.utf8_error().valid_up_to();
            let bytes = error.into_bytes();
            if cut && bytes.len() - valid < 4 { Some(String::from_utf8_lossy(&bytes[..valid]).into_owned()) } else { None }
        }
    };
    Ok(FileText { size, text, cut })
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
    pub own: Vec<RuleSet>,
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

/// What the scope of a project holds at its root: its folders, each ending in `/`, then its files.
fn scope_of(matcher: &Scope) -> Vec<String> {
    let Ok(entries) = list_dir(matcher, "") else { return Vec::new() };
    entries.into_iter().map(|entry| if entry.dir { format!("{}/", entry.name) } else { entry.name }).collect()
}

/// The paths of a line of a component, the words in backticks before what it does.
fn paths_of(head: &str) -> Vec<String> {
    head.split('`').skip(1).step_by(2).map(|path| path.trim().to_string()).filter(|path| !path.is_empty()).collect()
}

/// The components and the subsystems of a project, or of a subsystem with a file: the name of each, before its paths, and what it is,
/// after its first `: `; a subsystem linked to a file of its own read from it, with its own, at most eight deep.
fn components_of(root: &Path, file: &Path, doc: &Doc, depth: usize) -> Vec<Component> {
    let mut found = Vec::new();
    for title in ["Components", "Subsystems"] {
        let Some(section) = doc.section(title) else { continue };
        for (offset, line) in section.lines.iter().enumerate() {
            let Some(text) = line.strip_prefix("- ") else { continue };
            let (head, what) = text.split_once(": ").unwrap_or((text, ""));
            let first = head.split(',').next().unwrap_or(head).trim();
            // A subsystem of a file of its own is a link, `[Payments](subsystems/payments.md)`
            let (name, target) = match first.strip_prefix('[').and_then(|rest| rest.split_once("](")) {
                Some((name, rest)) => (name, rest.split(')').next()),
                None => (first, None),
            };
            let parts = match (target, depth < 8) {
                (Some(target), true) => {
                    let sub = file.parent().map(|parent| join(parent, target)).unwrap_or_default();
                    read(root, &sub).map(|sub_doc| components_of(root, &sub, &sub_doc, depth + 1)).unwrap_or_default()
                }
                _ => Vec::new(),
            };
            found.push(Component {
                name: name.to_string(),
                paths: paths_of(head),
                what: what.trim().to_string(),
                path: doc.path.clone(),
                line: section.first + offset,
                subsystem: title == "Subsystems",
                parts,
            });
        }
    }
    found
}

fn read_project(root: &Path, file: &Path) -> Option<Project> {
    let doc = read(root, file)?;
    let name = doc_name(&doc).to_string();
    let folder = file.parent().map(|parent| relative(root, parent)).unwrap_or_default();
    let project_root = doc.field("root").unwrap_or_default().trim_matches('`').to_string();
    let matcher = Arc::new(Scope::new(&join(root, &project_root), &scope_lines(&doc)));
    let scope = scope_of(&matcher);
    let components = components_of(root, file, &doc, 0);
    let own = ["code-rules", "spec-rules"]
        .iter()
        .map(|sub| file.with_file_name(sub))
        .filter(|sub| sub.is_dir())
        .map(|sub| read_set(root, &sub))
        .filter(|set| set.rules().next().is_some())
        .collect();
    Some(Project { name, doc, folder, root: project_root, matcher, scope, components, own })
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
    fn scope_patterns() {
        let lines = |lines: &[&str]| lines.iter().map(|line| line.to_string()).collect::<Vec<_>>();
        let scope = Scope::new(Path::new("."), &lines(&["/.claude/", "/projects/uspecs/", "!tools/", "*.log", "# a comment"]));
        assert_eq!(scope.lines.len(), 4);
        assert!(scope.holds(".claude/skills/a.md", false));
        assert!(scope.holds("projects/uspecs/tests", true));
        assert!(!scope.holds("projects/other", true));
        assert!(!scope.holds("projects/uspecs/tools/gen.go", false));
        assert!(scope.leads("projects"));
        assert!(scope.admits("projects", true));
        assert!(scope.admits(".claude", true));
        assert!(scope.holds("deep/x.log", false));
        let leave = Scope::new(Path::new("."), &lines(&["!tools/"]));
        assert!(leave.holds("cmd/server/main.go", false));
        assert!(!leave.holds("tools", true));
        assert!(!leave.holds("tools/gen.go", false));
        assert!(!leave.admits(".hidden", true));
        assert!(!leave.admits("target", true));
        let globs = Scope::new(Path::new("."), &lines(&["/src/*/x/", "src/**/*.rs"]));
        assert!(globs.holds("src/app/mod.rs", false));
        assert!(!globs.holds("lib/mod.rs", false));
        assert!(globs.leads("src/app"));
        assert!(Scope::new(Path::new("."), &lines(&["/src/*/x/"])).leads("src/app"));
        assert!(!Scope::new(Path::new("."), &lines(&["/src/*/x/"])).leads("lib"));
    }

    #[test]
    fn components_and_their_paths() {
        let doc = parse_doc(
            "p/p.md",
            "# p\n\nA project.\n\n## Components\n\n- Hub, `src/hub.rs`, `src/watch.rs`: the products\n- App, `src/app/`: the window\n\n## Subsystems\n\n- [Payments](subsystems/payments.md), `payments/`: settles\n",
        );
        let components = components_of(Path::new("."), Path::new("p/p.md"), &doc, 0);
        assert_eq!(components.len(), 3);
        assert_eq!(components[0].paths, ["src/hub.rs", "src/watch.rs"]);
        assert_eq!(components[0].line, 7);
        assert!(components[2].subsystem);
        assert_eq!(components[2].name, "Payments");
        let project = Project { components, ..Project::default() };
        assert_eq!(project.component_of("src/app/tree.rs").map(|one| one.name.as_str()), Some("App"));
        assert_eq!(project.component_of("src/watch.rs").map(|one| one.name.as_str()), Some("Hub"));
        assert_eq!(project.component_of("src/"), None);
        assert_eq!(project.component("Payments").map(|one| one.paths.clone()), Some(vec!["payments/".to_string()]));
    }

    #[test]
    fn a_folder_listed_by_its_scope() {
        let root = std::env::temp_dir().join(format!("uspecsui-list-{}", std::process::id()));
        for dir in ["src", "tools", ".hidden", "target"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(root.join("Cargo.toml"), "x").unwrap();
        std::fs::write(root.join("src").join("main.rs"), "x").unwrap();
        let leave = Scope::new(&root, &["!tools/".to_string()]);
        let names: Vec<String> = list_dir(&leave, "").unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["src", "Cargo.toml"]);
        let names: Vec<String> = list_dir(&leave, "src").unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["main.rs"]);
        let only = Scope::new(&root, &["/src/".to_string()]);
        let names: Vec<String> = list_dir(&only, "").unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["src"]);
        let names: Vec<String> = list_dir(&only, "src").unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["main.rs"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn library_links_are_no_fields() {
        let doc = parse_doc("l.md", "# Library\n\nWhat is shared.\n\n- [code-rules/default](code-rules/default/_index.md): the rules\n");
        assert!(doc.fields.is_empty());
        assert_eq!(doc.intro.len(), 1);
    }
}
