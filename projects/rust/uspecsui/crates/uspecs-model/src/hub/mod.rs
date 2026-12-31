//! The problems of a specifications hub beside those of its products: of `.specshub/hub.yml` and `repos.yml`, of its Library, of its
//! deliverables, of its projects, and of what its products name of them.
//!
//! The checks mirror those of `uspecs.py` of the uspecs-specshub skill, its `workspace.py` and what it calls, rule by rule, each with its
//! message, so that both report the same; but those of the design systems of the Library, which `uspecs.py` makes with the products.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component as PathPart, Path, PathBuf};
use std::sync::{Arc, LazyLock};

use rayon::prelude::*;
use regex::Regex;

use crate::load::hub_config;
use crate::md::{self, Doc};
use crate::products::product_folders;
use crate::model::{Kind, Model, Problem, version_key, INDEX, LEGACY_INDEX, SPECSHUB};

mod checks;
mod deliverables;
mod flows;
mod owners;
mod project;
mod rules;
mod scope;
pub(crate) mod yaml;

use deliverables::{Deliverable, Facts};
use project::Project;
use rules::{Library, RuleSet, Taker};
use yaml::{Config, Entry, Value};

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

/// A pattern that a text matches whole.
macro_rules! pattern {
    ($name:ident, $pattern:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| re($pattern));
    };
}
use pattern;

pattern!(KEBAB, r"^[a-z0-9]+(?:-[a-z0-9]+)*$");
pattern!(LINK, r"^\[([^\]]+)\]\(([^)\s]+)\)$");
pattern!(FIELD, r"^([a-z_]+): ?(.*)$");
pattern!(SCHEME, r"^[a-z]+:");
pattern!(BACKTICKED, r"`([^`]+)`");
pattern!(VERSION, r"^\d+\.\d+$");

const FIX_COMMAND: &str = "uspecs.py fix";
const HUB_YML_KEYS: [&str; 8] = ["name", "specshub", "products", "deliverables", "projects", "library", "repos", "index"];
const REQUIRED_KEYS: [&str; 5] = ["name", "specshub", "products", "deliverables", "projects"];
const REPOSITORY_KEYS: [&str; 3] = ["name", "url", "default_branch"];
const REPOS_YML: &str = "repos.yml";

/// The words in backticks of a text.
fn backticked(text: &str) -> Vec<String> {
    BACKTICKED.captures_iter(text).map(|caps| caps[1].to_string()).collect()
}

/// Whether a link leaves the files, to a page of the web or to a heading of its own file.
fn is_outside(target: &str) -> bool {
    SCHEME.is_match(target) || target.starts_with('#')
}

/// A path with its `.` and `..` resolved by their names alone.
fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            PathPart::CurDir => {}
            PathPart::ParentDir => {
                out.pop();
            }
            part => out.push(part),
        }
    }
    out
}

/// The file that a link of a file names, its anchor left out.
fn target_of(file: &Path, link: &str) -> PathBuf {
    let folder = file.parent().unwrap_or(file);
    normal(&folder.join(link.split('#').next().unwrap_or_default()))
}

fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

fn stem_of(path: &Path) -> String {
    path.file_stem().map_or_else(String::new, |stem| stem.to_string_lossy().into_owned())
}

fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "md")
}

/// What a folder holds, in the order of the names.
fn entries(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    found.sort();
    found
}

/// Names joined as a message lists them.
fn list<T: AsRef<str>>(names: impl IntoIterator<Item = T>) -> String {
    names.into_iter().map(|name| name.as_ref().to_string()).collect::<Vec<_>>().join(", ")
}

/// A Markdown file, with the link definitions at its end, in their order, and the keys of its frontmatter.
struct Page {
    path: PathBuf,
    doc: Doc,
    defs: Vec<(String, String)>,
}

impl Page {
    /// Reads a file; an empty page when it cannot be read.
    fn read(path: &Path) -> Page {
        let text = fs::read_to_string(path).unwrap_or_default();
        let mut defs: Vec<(String, String)> = Vec::new();
        for line in text.lines().rev().skip_while(|line| line.trim().is_empty()) {
            let Some(caps) = md::DEFINITION.captures(line.trim()) else { break };
            match defs.iter_mut().find(|(label, _)| *label == caps[1]) {
                Some(known) => known.1 = caps[2].to_string(),
                None => defs.push((caps[1].to_string(), caps[2].to_string())),
            }
        }
        defs.reverse();
        Page { path: path.to_path_buf(), doc: md::parse_doc(&text), defs }
    }

    /// Its title, when it starts with one, a heading of the first level.
    fn title(&self) -> Option<&md::Section> {
        self.doc.sections.first().filter(|section| section.level == 1)
    }

    /// The bullets of a section, each with its line and its text.
    fn bullets(&self, section: &md::Section) -> Vec<(usize, &str)> {
        let lines = md::prose(&self.doc.lines[section.start..section.end]);
        lines.into_iter().filter_map(|(at, line)| line.strip_prefix("- ").map(|text| (section.start + at + 1, text))).collect()
    }
}

/// The index of a hub is read before anything else, as every folder has it under one name.
fn index_of(config: &Config) -> &'static str {
    match config.get("index").map(|entry| &entry.value) {
        Some(Value::Text(name)) if name == LEGACY_INDEX => LEGACY_INDEX,
        _ => INDEX,
    }
}

/// What collects the problems, the paths of their files from the root of the hub.
struct Report {
    root: PathBuf,
    index: &'static str,
    problems: Vec<Problem>,
}

impl Report {
    fn rel(&self, path: &Path) -> String {
        let path = normal(path);
        let inside = path.strip_prefix(&self.root).unwrap_or(&path);
        inside.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
    }

    fn error(&mut self, path: &Path, line: usize, rule: &str, message: impl Into<String>) {
        let file = self.rel(path);
        self.problems.push(Problem { file, line, rule: rule.to_string(), message: message.into() });
    }

    fn index(&self, folder: &Path) -> PathBuf {
        folder.join(self.index)
    }
}

/// A repository of `repos.yml`.
#[derive(Clone, Debug, PartialEq)]
pub struct Repository {
    pub name: String,
    pub url: String,
    pub default_branch: String,
}

/// What git says of the folders of a hub, kept between the checks, as asking it takes longer than all of them: the files of the root of
/// each project, and the hubs of the repository.
#[derive(Default)]
struct Listed {
    files: HashMap<PathBuf, Arc<Vec<String>>>,
    hubs: Option<Vec<PathBuf>>,
}

/// Checks a specifications hub, again and again.
pub struct HubChecker {
    root: PathBuf,
    listed: Listed,
}

impl HubChecker {
    pub fn new(root: impl AsRef<Path>) -> HubChecker {
        HubChecker { root: normal(root.as_ref()), listed: Listed::default() }
    }

    /// Asks git for the files again at the next check, as after one came or went.
    pub fn forget_files(&mut self) {
        self.listed = Listed::default();
    }

    /// The problems of the hub beside those that its products have in their models, each with its file from the root of the hub, by file and
    /// line; none when the folder is the root of no hub.
    pub fn check(&mut self, products: &[Model]) -> Vec<Problem> {
        let Some(config) = hub_config(&self.root) else { return Vec::new() };
        let mut report = Report { root: self.root.clone(), index: INDEX, problems: Vec::new() };
        if let Some(mut hub) = Hub::load(&mut report, &config, &mut self.listed) {
            hub.check(&mut report, products, &mut self.listed);
        }
        let mut problems = report.problems;
        let key = |one: &Problem| (one.file.clone(), one.line, one.rule.clone(), one.message.clone());
        problems.sort_by_key(key);
        problems.dedup_by_key(|one| key(one));
        problems
    }
}

/// A hub, as its `hub.yml` names its parts.
struct Hub {
    config: PathBuf,
    repos: String,
    repositories: Vec<Repository>,
    products: Vec<PathBuf>,
    deliverables: Vec<Deliverable>,
    projects: Vec<Project>,
    library: Option<Library>,
    takers: Vec<Taker>,
}

#[derive(Clone, Copy, PartialEq)]
enum Of {
    Products,
    Deliverables,
    Projects,
}

impl Of {
    fn key(self) -> &'static str {
        match self {
            Of::Products => "products",
            Of::Deliverables => "deliverables",
            Of::Projects => "projects",
        }
    }

    /// Whether a path is a specification of the kind.
    fn holds(self, path: &Path, report: &Report) -> bool {
        match self {
            Of::Products => product_folders(path, report.index).as_slice() == [path],
            Of::Deliverables => path.is_file() && is_markdown(path) && name_of(path) != report.index,
            Of::Projects => path.join(format!("{}.md", name_of(path))).is_file(),
        }
    }
}

impl Hub {
    /// None when the hub is in a newer version of the format than this reads, or its `hub.yml` is not read.
    fn load(report: &mut Report, file: &Path, listed: &mut Listed) -> Option<Hub> {
        const RULE: &str = "SpecificationsHub-BR-1";
        let folder = file.parent().unwrap_or(file).to_path_buf();
        let own = name_of(file);
        for path in entries(&folder) {
            if name_of(&path) != own && name_of(&path) != REPOS_YML {
                report.error(&path, 1, RULE, format!("`{}/` holds `{own}` and `{REPOS_YML}` alone", name_of(&folder)));
            }
        }
        let config = match yaml::parse(&fs::read_to_string(file).unwrap_or_default()) {
            Ok(config) => config,
            Err((line, message)) => {
                report.error(file, line, RULE, message);
                return None;
            }
        };
        report.index = index_of(&config);
        for (key, entry) in config.iter() {
            if !HUB_YML_KEYS.contains(&key) {
                report.error(file, entry.line, RULE, format!("`{key}` is no key of {own}; its keys: {}", list(HUB_YML_KEYS)));
            }
        }
        for key in REQUIRED_KEYS.into_iter().filter(|key| config.get(key).is_none()) {
            let example = match key {
                "specshub" => format!("`specshub: \"{SPECSHUB}\"`"),
                "name" => format!("`name: {}`, in kebab-case, unique among the hubs of the repository", name_of(&report.root)),
                _ => format!("`{key}: [specs/{key}]`, or `{key}: []` for none"),
            };
            report.error(file, 1, RULE, format!("no `{key}:`, e.g. {example}"));
        }
        if !supported(report, file, config.get("specshub")) {
            return None;
        }
        if let Some(entry) = config.get("name") {
            match &entry.value {
                Value::Text(name) if KEBAB.is_match(name) => check_name(report, file, entry.line, name, listed),
                _ => report.error(file, entry.line, RULE, "`name` is the name of the hub, in kebab-case, e.g. `ordering`"),
            }
        }
        let mut repos = ".repos".to_string();
        if let Some(entry) = config.get("repos") {
            match entry.folder() {
                Some(path) => repos = path.trim_matches('/').to_string(),
                None => report.error(file, entry.line, RULE, "`repos` is a folder, a path from the root of the hub"),
            }
        }
        if let Some(entry) = config.get("index")
            && !matches!(&entry.value, Value::Text(name) if name == INDEX || name == LEGACY_INDEX)
        {
            report.error(file, entry.line, RULE, format!("`index` names the index of every folder of the specifications: `{INDEX}` or `{LEGACY_INDEX}`"));
        }
        let repositories = repositories(report, &folder.join(REPOS_YML));
        let products = specifications(report, file, &config, Of::Products);
        check_product_ids(report, &products);
        let deliverables = specifications(report, file, &config, Of::Deliverables).iter().map(|path| deliverables::read(report, path)).collect();
        let projects: Vec<Project> = specifications(report, file, &config, Of::Projects).iter().map(|path| Project::load(report, path)).collect();
        let mut library = None;
        if let Some(entry) = config.get("library") {
            match entry.folder() {
                None => report.error(file, entry.line, RULE, "`library` is a folder, a path from the root of the hub, e.g. `specs/library`"),
                Some(path) => {
                    let folder = normal(&report.root.join(path.trim_matches('/')));
                    if folder.is_dir() {
                        library = Some(Library::load(report, &folder));
                    } else {
                        report.error(file, entry.line, "SpecificationsHub-BR-2", format!("`{path}` of `library` is no folder"));
                    }
                }
            }
        }
        let mut takers: Vec<Taker> = products.iter().map(|folder| Taker::read(report, &name_of(folder), &report.index(folder), folder, true)).collect();
        takers.extend(projects.iter().map(|project| Taker::read(report, &project.id, &project.file, &project.folder, false)));
        Some(Hub { config: file.to_path_buf(), repos, repositories, products, deliverables, projects, library, takers })
    }

    /// The checks across the specifications.
    fn check(&mut self, report: &mut Report, products: &[Model], listed: &mut Listed) {
        for taker in &self.takers {
            taker.check(report, self.library.as_ref());
        }
        let shared = self.library.iter().flat_map(|library| library.rule_sets.iter());
        let sets: Vec<&RuleSet> = shared.chain(self.takers.iter().flat_map(|taker| &taker.own)).collect();
        for set in sets {
            set.check_index(report);
        }
        let project_files: HashSet<PathBuf> = self.projects.iter().map(|project| project.file.clone()).collect();
        for deliverable in &self.deliverables {
            deliverable.check(report, &project_files);
        }
        let levels: Vec<PathBuf> = self.deliverables.iter().map(|one| one.file.clone()).chain(self.projects.iter().map(|project| project.folder.clone())).collect();
        for folder in &self.products {
            let Some(model) = products.iter().find(|model| normal(&model.root) == *folder) else { continue };
            let facts = Facts::of(folder, model);
            facts.check_deliverables(report, &self.deliverables);
            facts.check_links(report, &levels);
        }
        self.check_levels(report);
        self.list_files(listed);
        for project in &self.projects {
            project.check(report, &project_files);
            self.check_code(report, project);
        }
        let people = owners::stakeholders(self.library.as_ref().map(|library| library.folder.as_path()), report.index);
        for project in &self.projects {
            owners::check(report, project, &people);
        }
        self.check_overlaps(report);
    }

    /// The files of the code of each project that is there, in its scope, as git lists them.
    fn list_files(&mut self, listed: &mut Listed) {
        let roots: HashSet<PathBuf> = self.projects.iter().filter_map(|project| project.root(&self.root())).filter(|root| !listed.files.contains_key(root) && root.is_dir()).collect();
        let found: Vec<(PathBuf, Arc<Vec<String>>)> = roots.into_par_iter().map(|root| (root.clone(), Arc::new(scope::list_files(&root)))).collect();
        listed.files.extend(found);
        let home = self.root();
        self.projects.par_iter_mut().for_each(|project| {
            let files = project.root(&home).filter(|root| root.is_dir()).and_then(|root| listed.files.get(&root));
            project.files = files.map(|files| files.iter().filter(|file| project.scope.holds(file, false)).cloned().collect());
        });
    }

    fn root(&self) -> PathBuf {
        self.config.parent().and_then(Path::parent).map(Path::to_path_buf).unwrap_or_default()
    }

    /// The paths of a project and what its components cover, with its code there.
    fn check_code(&self, report: &mut Report, project: &Project) {
        let Some(rel) = &project.root_rel else { return };
        let there = report.root.join(rel).is_dir();
        let parts: Vec<&str> = rel.trim_matches('/').split('/').collect();
        let depth = self.repos.split('/').count();
        if parts[..depth.min(parts.len())].join("/") == self.repos {
            if !parts.get(depth).is_some_and(|name| self.repositories.iter().any(|repository| repository.name == *name)) {
                let mut names: Vec<&str> = self.repositories.iter().map(|repository| repository.name.as_str()).collect();
                names.sort_unstable();
                let known = if names.is_empty() { String::new() } else { format!("; its repositories: {}", list(names)) };
                report.error(&project.file, project.root_line, "SpecificationsHub-BR-3", format!("`{rel}` is under `{}/`, and names no repository of {REPOS_YML}{known}", self.repos));
                return;
            }
            if !there {
                return;
            }
        } else if !there {
            report.error(&project.file, project.root_line, "ProjectSpecification-BR-3", format!("`{rel}` is no folder of the hub"));
            return;
        }
        project.check_paths(report);
        project.check_coverage(report);
    }

    /// Each level links the one under it alone: a project no deliverable and no product, a deliverable no product.
    fn check_levels(&self, report: &mut Report) {
        let above: Vec<PathBuf> = self.products.iter().cloned().chain(self.deliverables.iter().map(|one| one.file.clone())).collect();
        let mut sources: Vec<(&Page, &[PathBuf], &str)> = Vec::new();
        for project in &self.projects {
            sources.extend(project.pages().map(|page| (page, above.as_slice(), "a project links no deliverable and no product")));
        }
        sources.extend(self.deliverables.iter().map(|one| (&one.page, self.products.as_slice(), "a deliverable links no product")));
        for (page, levels, message) in sources {
            // The quote of an open question may link any item of the hub, as it goes once the question is decided
            let quoting = crate::question::quote_lines(&page.doc.lines);
            for (target, line) in page.doc.links.iter().filter(|(target, line)| !is_outside(target) && !quoting.contains(line)) {
                let resolved = target_of(&page.path, target);
                if levels.iter().any(|level| resolved.starts_with(level)) {
                    report.error(&page.path, *line, "SpecificationsHub-BR-4", format!("{target}: {message}; the level above links it"));
                }
            }
        }
    }

    /// A file of a repository is in the scope of one project at most.
    fn check_overlaps(&self, report: &mut Report) {
        let mut owners: HashMap<PathBuf, &str> = HashMap::new();
        let mut reported: HashSet<(&str, &str)> = HashSet::new();
        for project in &self.projects {
            let (Some(root), Some(files)) = (project.root(&report.root), &project.files) else { continue };
            for file in files {
                let path = root.join(file);
                match owners.get(&path).copied() {
                    None => {
                        owners.insert(path, &project.id);
                    }
                    Some(other) if reported.insert((other, &project.id)) => {
                        let file = report.rel(&path);
                        let message = format!("{file} is in the scope of {other} and of {}; leave it out of one with a `!` pattern in its `## Scope`", project.id);
                        report.error(&project.file, project.root_line, "ProjectSpecification-BR-2", message);
                    }
                    Some(_) => {}
                }
            }
        }
    }
}

/// The version of the format that `hub.yml` names, against the one this reads (BR-29); false when it is newer.
fn supported(report: &mut Report, file: &Path, entry: Option<&Entry>) -> bool {
    let Some(entry) = entry else { return true };
    let version = match &entry.value {
        Value::Text(version) if VERSION.is_match(version) => version,
        _ => {
            report.error(file, entry.line, "BR-29", format!("`specshub` is the version of the format, `specshub: \"{SPECSHUB}\"`"));
            return true;
        }
    };
    if version_key(version) > version_key(SPECSHUB) {
        report.error(file, entry.line, "BR-29", format!("SpecsHub {version}, and the skill writes {SPECSHUB}; update the skill to check it"));
        return false;
    }
    true
}

/// The name of the hub once among the hubs of its repository, which share the branch of the counters of the IDs.
fn check_name(report: &mut Report, file: &Path, line: usize, name: &str, listed: &mut Listed) {
    let hubs = listed.hubs.get_or_insert_with(|| scope::hubs_of(&report.root));
    for other in hubs.iter().filter(|other| normal(other) != normal(file) && other.is_file()) {
        let Some(root) = other.parent().and_then(Path::parent) else { continue };
        let config = hub_config(root).and_then(|config| yaml::parse(&fs::read_to_string(config).ok()?).ok());
        let same = config.is_some_and(|config| matches!(config.get("name").map(|entry| &entry.value), Some(Value::Text(other)) if other == name));
        if same && normal(root) != report.root {
            let top = scope::repository_of(&report.root).unwrap_or_default();
            let listed = other.strip_prefix(&top).unwrap_or(other).to_string_lossy().replace('\\', "/");
            report.error(file, line, "SpecificationsHub-BR-1", format!("`name: {name}` names the hub `{listed}` of the repository too"));
        }
    }
}

/// The ID of each product, the name of its folder, in kebab-case, once among the products of the hub.
fn check_product_ids(report: &mut Report, products: &[PathBuf]) {
    let mut seen: HashMap<String, &Path> = HashMap::new();
    for folder in products {
        let (name, index) = (name_of(folder), report.index(folder));
        if !KEBAB.is_match(&name) {
            report.error(&index, 1, "ProductSpecification-BR-1", format!("`{name}/`: the ID of a product is the name of its folder, in kebab-case"));
        } else if let Some(first) = seen.get(&name) {
            let first = report.rel(first);
            report.error(&index, 1, "ProductSpecification-BR-1", format!("`{name}` is the ID of `{first}` too"));
        } else {
            seen.insert(name, folder);
        }
    }
}

/// The repositories that the `repos.yml` of the hub at a root lists, those well written, in its order; none with no such file.
pub fn repositories_of(root: &Path) -> Vec<Repository> {
    let Some(file) = hub_config(root).and_then(|config| Some(config.parent()?.join(REPOS_YML))) else { return Vec::new() };
    repositories(&mut Report { root: root.to_path_buf(), index: INDEX, problems: Vec::new() }, &file)
}

/// The repositories of `repos.yml`.
fn repositories(report: &mut Report, file: &Path) -> Vec<Repository> {
    const RULE: &str = "SpecificationsHub-BR-1";
    let mut found: Vec<Repository> = Vec::new();
    let Ok(text) = fs::read_to_string(file) else { return found };
    let config = match yaml::parse(&text) {
        Ok(config) => config,
        Err((line, message)) => {
            report.error(file, line, RULE, message);
            return found;
        }
    };
    for (key, entry) in config.iter().filter(|(key, _)| *key != "repos") {
        report.error(file, entry.line, RULE, format!("`{key}` is no key of {REPOS_YML}; it has `repos` alone"));
    }
    let Some(repos) = config.get("repos") else {
        report.error(file, 1, RULE, format!("no `repos:`, the list of the repositories; or no {REPOS_YML}"));
        return found;
    };
    let Value::List(entries) = &repos.value else {
        report.error(file, repos.line, RULE, "`repos` is a list");
        return found;
    };
    for (position, entry) in entries.iter().enumerate() {
        let at = repos.line + 1 + position;
        let entry = match entry {
            yaml::Item::Map(entry) => entry,
            yaml::Item::Text(text) => {
                report.error(file, at, RULE, format!("a repository has {}: {text}", list(REPOSITORY_KEYS)));
                continue;
            }
        };
        for (key, _) in entry.iter().filter(|(key, _)| !REPOSITORY_KEYS.contains(&key.as_str())) {
            report.error(file, at, RULE, format!("`{key}` is no key of a repository; its keys: {}", list(REPOSITORY_KEYS)));
        }
        let value = |key: &str| entry.iter().find(|(name, _)| name == key).map(|(_, value)| value.as_str()).filter(|value| !value.is_empty());
        let missing: Vec<&str> = REPOSITORY_KEYS.into_iter().filter(|key| value(key).is_none()).collect();
        if !missing.is_empty() {
            report.error(file, at, RULE, format!("a repository with no {}", list(missing)));
            continue;
        }
        let name = value("name").unwrap_or_default();
        if name.contains('/') || found.iter().any(|one| one.name == name) {
            report.error(file, at, RULE, format!("`{name}`: the name of a repository is a folder, once"));
            continue;
        }
        let text = |key: &str| value(key).unwrap_or_default().to_string();
        found.push(Repository { name: name.to_string(), url: text("url"), default_branch: text("default_branch") });
    }
    found
}

/// The specifications that a key names: each path is one, or a folder of them.
fn specifications(report: &mut Report, file: &Path, config: &Config, of: Of) -> Vec<PathBuf> {
    let key = of.key();
    let mut found: Vec<PathBuf> = Vec::new();
    let Some(entry) = config.get(key) else { return found };
    let Value::List(paths) = &entry.value else {
        report.error(file, entry.line, "SpecificationsHub-BR-1", format!("`{key}` is a list of paths, `[]` for none"));
        return found;
    };
    for path in paths {
        let path = match path {
            yaml::Item::Text(path) if !path.is_empty() => path,
            _ => {
                report.error(file, entry.line, "SpecificationsHub-BR-1", format!("`{key}` is a list of paths"));
                continue;
            }
        };
        let folder = normal(&report.root.join(path.trim_matches('/')));
        if !folder.is_dir() && !(of == Of::Deliverables && of.holds(&folder, report)) {
            let more = if of == Of::Deliverables { ", and no deliverable" } else { "" };
            report.error(file, entry.line, "SpecificationsHub-BR-2", format!("`{path}` of `{key}` is no folder{more}"));
            continue;
        }
        let named = match of {
            // A path of `products:` is a product, or a folder of them, by the format alone, as no file of theirs says it
            Of::Products => product_folders(&folder, report.index),
            _ if of.holds(&folder, report) => vec![folder],
            _ => entries(&folder).into_iter().filter(|sub| of.holds(sub, report)).collect(),
        };
        if named.is_empty() {
            let more = if of == Of::Products { "; the index of a product named by its own path has a `purpose`" } else { "" };
            report.error(file, entry.line, "SpecificationsHub-BR-2", format!("`{path}` of `{key}` is no {} specification, and holds none{more}", key.trim_end_matches('s')));
        }
        for spec in named {
            if found.contains(&spec) {
                let spec = report.rel(&spec);
                report.error(file, entry.line, "SpecificationsHub-BR-2", format!("`{spec}` is reached twice by `{key}`"));
            } else {
                found.push(spec);
            }
        }
    }
    found
}
