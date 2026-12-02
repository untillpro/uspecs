//! The files of a specification found, as the format places them, read in parallel, and kept between loads, so that a load reads
//! again only the files that changed.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::{Instant, SystemTime};

use rayon::prelude::*;
use regex::Regex;

use crate::build::build;
use crate::md::natural;
use crate::model::{Container, Kind, Model, Problem, Stats};
use crate::parse::{parse, Parsed, Role};

static LOWER_KEBAB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$").expect("a valid pattern"));

/// The entries of the root, `glossary.md` among them since 0.15: the terms that the model does not define, which are no items.
const ROOT_ENTRIES: [&str; 14] = [
    "README.md", "glossary.md", "origins", "goals", "actors", "channels", "variations", "model", "normative", "constraints", "journeys", "contexts",
    "verification", "design",
];
/// The files of the shared design system, `design/ds/`, beside its README.md and `components/`; a channel's own has them but the tokens.
const DS_FILES: [&str; 5] = ["assets.css", "tokens.resolver.json", "tokens.css", "components.css", "components.js"];
const CHANNEL_DS_FILES: [&str; 3] = ["assets.css", "components.css", "components.js"];
/// The folders of the root whose items are of several kinds, told by the prefixes of their IDs.
const PREFIXED: [(&str, &[(&str, Kind)]); 4] = [
    ("goals", &[("G", Kind::ProductGoal), ("NG", Kind::ProductNonGoal)]),
    ("normative", &[("BR", Kind::BusinessRule), ("R", Kind::ProductRequirement), ("AR", Kind::AccessRule), ("KB", Kind::Knowledge)]),
    ("constraints", &[("AC", Kind::ArchitectureConstraint), ("UX", Kind::UIUXConstraint)]),
    ("verification", &[("RV", Kind::Review)]),
];
/// The folders of the root whose items say their kind in `- type:`.
const TYPED: [(&str, Kind, &[Kind]); 2] =
    [("origins", Kind::Origin, &[Kind::Stakeholder, Kind::ExternalSpec]), ("actors", Kind::Actor, &[Kind::Role, Kind::RoleGroup, Kind::ExternalSystem])];
/// The folders of the root whose subfolders are topics, each written as the folder itself.
const TOPICS: [&str; 6] = ["origins", "actors", "model", "normative", "constraints", "verification"];

/// Reads a specification, again and again: each load reads only the files whose time or size changed since the one before.
pub struct Loader {
    root: PathBuf,
    cache: HashMap<PathBuf, Cached>,
}

struct Cached {
    stamp: Stamp,
    role: Role,
    parsed: Arc<Parsed>,
}

#[derive(Clone, Copy, PartialEq)]
struct Stamp {
    modified: Option<SystemTime>,
    len: u64,
}

impl Loader {
    pub fn new(root: impl Into<PathBuf>) -> Loader {
        Loader { root: root.into(), cache: HashMap::new() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn load(&mut self) -> Model {
        let start = Instant::now();
        let walk = Walk::run(&self.root);
        let read: Vec<(Arc<Parsed>, bool)> = walk
            .files
            .par_iter()
            .map(|file| match self.cache.get(&file.path) {
                Some(cached) if cached.stamp == file.stamp && cached.role == file.role => (cached.parsed.clone(), false),
                _ => (Arc::new(parse(&file.path, &file.role)), true),
            })
            .collect();
        let parsed = read.iter().filter(|(_, fresh)| *fresh).count();
        self.cache = walk
            .files
            .iter()
            .zip(&read)
            .map(|(file, (parsed, _))| (file.path.clone(), Cached { stamp: file.stamp, role: file.role.clone(), parsed: parsed.clone() }))
            .collect();
        let files: Vec<(String, Arc<Parsed>)> = walk.files.iter().zip(read).map(|(file, (parsed, _))| (file.rel.clone(), parsed)).collect();
        let mut model = build(&self.root, &files, walk.problems);
        model.stats = Stats { files: files.len(), parsed, millis: start.elapsed().as_secs_f64() * 1000.0 };
        model
    }
}

struct WalkFile {
    path: PathBuf,
    rel: String,
    role: Role,
    stamp: Stamp,
}

struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    is_file: bool,
}

impl Entry {
    fn has_extension(&self, extension: &str) -> bool {
        self.is_file && self.path.extension().is_some_and(|ext| ext == extension)
    }
}

/// How a folder of the root, or one of its topics, is read.
#[derive(Clone)]
enum Load {
    Kinds(&'static str),
    Items(Kind, Container),
}

/// The files of a specification in the order the loader of `check.py` reads them, each with its role, and what is not in the format.
struct Walk {
    root: PathBuf,
    files: Vec<WalkFile>,
    problems: Vec<Problem>,
}

impl Walk {
    fn run(root: &Path) -> Walk {
        let mut walk = Walk { root: root.to_path_buf(), files: Vec::new(), problems: Vec::new() };
        let readme = root.join("README.md");
        if !readme.is_file() {
            walk.problem(root, "BR-19", "a specification has a README.md that holds its Product");
            return walk;
        }
        walk.push(readme, Role::Product);
        for entry in walk.entries(root) {
            if !ROOT_ENTRIES.contains(&entry.name.as_str()) {
                walk.problem(&entry.path, "BR-12", "not part of the format of a specshub specification");
            }
        }
        for name in ["goals", "normative", "constraints", "verification", "origins", "actors"] {
            let folder = root.join(name);
            if folder.is_dir() {
                walk.topics(&folder, TOPICS.contains(&name), &Load::Kinds(name));
            }
        }
        for (name, kind) in [("channels", Kind::Channel), ("variations", Kind::Variation)] {
            let folder = root.join(name);
            if folder.is_dir() {
                walk.item_folder(&folder, kind, false, Container::None);
            }
        }
        let model = root.join("model");
        if model.is_dir() {
            walk.topics(&model, true, &Load::Items(Kind::ModelElement, Container::ProductModel));
        }
        let journeys = root.join("journeys");
        if journeys.is_dir() {
            walk.use_cases(&journeys, None);
        }
        let contexts = root.join("contexts");
        if contexts.is_dir() {
            walk.contexts(&contexts);
        }
        let design = root.join("design");
        if design.is_dir() {
            walk.design(&design);
        }
        walk
    }

    fn rel(&self, path: &Path) -> String {
        path.strip_prefix(&self.root).unwrap_or(path).components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
    }

    fn problem(&mut self, path: &Path, rule: &str, message: &str) {
        let file = self.rel(path);
        self.problems.push(Problem { file, line: 0, rule: rule.to_string(), message: message.to_string() });
    }

    fn push(&mut self, path: PathBuf, role: Role) {
        let stamp = fs::metadata(&path).map_or(Stamp { modified: None, len: 0 }, |meta| Stamp { modified: meta.modified().ok(), len: meta.len() });
        let rel = self.rel(&path);
        self.files.push(WalkFile { path, rel, role, stamp });
    }

    /// The files and folders in a folder, in the natural order of their names, so that BR-2 comes before BR-10; none whose name starts with a dot.
    fn entries(&self, folder: &Path) -> Vec<Entry> {
        let mut entries: Vec<Entry> = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    return None;
                }
                let kind = entry.file_type().ok()?;
                Some(Entry { name, path: entry.path(), is_dir: kind.is_dir(), is_file: kind.is_file() })
            })
            .collect();
        entries.sort_by_key(|entry| natural(&entry.name));
        entries
    }

    /// A folder of the root, and with topics each of its subfolders, named in lowercase kebab-case (BR-25).
    fn topics(&mut self, folder: &Path, topics: bool, load: &Load) {
        let name = folder.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        if folder.parent() != Some(self.root.as_path()) && !LOWER_KEBAB.is_match(&name) {
            self.problem(folder, "BR-25", "a topic is named in lowercase kebab-case");
        }
        match load {
            Load::Kinds(kinds) => self.kinds_folder(folder, kinds, topics),
            Load::Items(kind, container) => self.item_folder(folder, *kind, topics, container.clone()),
        }
        if topics {
            for entry in self.entries(folder) {
                if entry.is_dir {
                    self.topics(&entry.path, topics, load);
                }
            }
        }
    }

    /// A folder of one kind: a file per item, named by its ID, and a README.md that indexes them.
    fn item_folder(&mut self, folder: &Path, kind: Kind, topics: bool, container: Container) {
        for entry in self.entries(folder) {
            if entry.name == "README.md" || (topics && entry.is_dir) {
                continue;
            }
            if entry.has_extension("md") {
                self.push(entry.path, Role::Item { kind, container: container.clone() });
            } else {
                self.problem(&entry.path, "BR-12", "a folder of items holds its README.md and a file per item");
            }
        }
        self.index(folder);
    }

    /// A folder of several kinds: a file per item, whose kind the prefix of its ID tells, or its `type`, and in `verification/` the
    /// `.feature` files of Scenarios.
    fn kinds_folder(&mut self, folder: &Path, name: &str, topics: bool) {
        let prefixes: &[(&str, Kind)] = PREFIXED.iter().find(|(folder, _)| *folder == name).map_or(&[], |(_, prefixes)| prefixes);
        let typed = TYPED.iter().find(|(folder, _, _)| *folder == name);
        for entry in self.entries(folder) {
            if entry.name == "README.md" || (topics && entry.is_dir) {
                continue;
            }
            let prefix = entry.path.file_stem().map(|stem| stem.to_string_lossy().split('-').next().unwrap_or_default().to_string()).unwrap_or_default();
            if name == "verification" && entry.has_extension("feature") {
                self.push(entry.path, Role::Feature { product_level: true, context: None });
            } else if entry.has_extension("md") && let Some((_, kind, types)) = typed {
                self.push(entry.path, Role::Typed { kind: *kind, types });
            } else if entry.has_extension("md") && let Some((_, kind)) = prefixes.iter().find(|(known, _)| *known == prefix) {
                self.push(entry.path, Role::Item { kind: *kind, container: Container::None });
            } else {
                self.problem(&entry.path, "BR-12", "not a file of this folder of the format");
            }
        }
        self.index(folder);
    }

    fn index(&mut self, folder: &Path) {
        let readme = folder.join("README.md");
        if readme.is_file() {
            self.push(readme, Role::Index);
        } else {
            self.problem(folder, "BR-11", "every folder has a README.md");
        }
    }

    fn use_cases(&mut self, folder: &Path, context: Option<&str>) {
        for entry in self.entries(folder) {
            if entry.name == "README.md" {
                continue;
            }
            if entry.has_extension("md") {
                self.push(entry.path, Role::UseCase { context: context.map(str::to_string) });
            } else {
                self.problem(&entry.path, "BR-12", "a folder of use cases holds its README.md and a file per use case");
            }
        }
        self.index(folder);
    }

    fn contexts(&mut self, folder: &Path) {
        for entry in self.entries(folder) {
            if entry.name == "README.md" {
                continue;
            }
            if entry.is_dir {
                self.context(&entry.path, &entry.name);
            } else {
                self.problem(&entry.path, "BR-12", "`contexts/` holds its README.md and a folder per Context");
            }
        }
        self.index(folder);
    }

    fn context(&mut self, folder: &Path, name: &str) {
        let readme = folder.join("README.md");
        if !readme.is_file() {
            self.problem(folder, "BR-11", "every folder has a README.md");
            return;
        }
        self.push(readme, Role::Context { name: name.to_string() });
        for entry in self.entries(folder) {
            match (entry.name.as_str(), entry.is_dir) {
                ("README.md", _) => {}
                ("model", true) => self.item_folder(&entry.path, Kind::ModelElement, false, Container::Context(name.to_string())),
                ("uc", true) => self.use_cases(&entry.path, Some(name)),
                ("verification", true) => self.features(&entry.path, name),
                _ => self.problem(&entry.path, "BR-12", "a context folder holds its README.md, `model/`, `uc/`, and `verification/`"),
            }
        }
    }

    /// `design/`: its README.md, the design system that the channels share, `ds/`, and `channels/`, a folder per channel of kind `ui`.
    fn design(&mut self, folder: &Path) {
        self.index(folder);
        for entry in self.entries(folder) {
            match (entry.name.as_str(), entry.is_dir) {
                ("README.md", _) => {}
                ("ds", true) => self.design_system(&entry.path, None),
                ("channels", true) => self.channel_designs(&entry.path),
                _ => self.problem(&entry.path, "BR-12", "`design/` holds its README.md, `ds/`, and `channels/`"),
            }
        }
    }

    /// A design system: its README.md, its files, and `components/`, a file per Component; the shared one, its components qualified by
    /// `ds`, or the one of a channel, qualified by the channel.
    fn design_system(&mut self, folder: &Path, channel: Option<&str>) {
        self.index(folder);
        let files: &[&str] = if channel.is_some() { &CHANNEL_DS_FILES } else { &DS_FILES };
        let container = Container::Design(channel.unwrap_or("ds").to_string());
        for entry in self.entries(folder) {
            if entry.name == "components" && entry.is_dir {
                self.item_folder(&entry.path, Kind::Component, false, container.clone());
            } else if entry.name != "README.md" && !(entry.is_file && files.contains(&entry.name.as_str())) {
                self.problem(&entry.path, "BR-12", "a design system holds its README.md, its styles, its scripts, the shared one its tokens, and `components/`");
            }
        }
    }

    /// `design/channels/`: its README.md, and a folder per channel.
    fn channel_designs(&mut self, folder: &Path) {
        self.index(folder);
        for entry in self.entries(folder) {
            if entry.is_dir {
                self.channel_design(&entry.path, &entry.name);
            } else if entry.name != "README.md" {
                self.problem(&entry.path, "BR-12", "`channels/` of the design holds its README.md and a folder per channel");
            }
        }
    }

    /// The folder of a channel: its README.md, its Shell, its design system, `ds/`, its interaction contexts, `ic/`, and the pages that
    /// `check.py --fix` writes, which are no part of the model.
    fn channel_design(&mut self, folder: &Path, channel: &str) {
        self.index(folder);
        let container = Container::Design(channel.to_string());
        for entry in self.entries(folder) {
            match (entry.name.as_str(), entry.is_dir) {
                ("README.md", _) => {}
                ("Shell.md", false) => self.push(entry.path, Role::Item { kind: Kind::Shell, container: container.clone() }),
                ("ds", true) => self.design_system(&entry.path, Some(channel)),
                ("ic", true) => self.interaction_contexts(&entry.path, channel),
                _ if entry.has_extension("html") => {}
                _ => self.problem(&entry.path, "BR-12", "the folder of a channel holds its README.md, its Shell.md, its navigation map, `ds/`, and `ic/`"),
            }
        }
    }

    /// `ic/` of a channel: a file per InteractionContext, with the page of each that `check.py --fix` writes, and a README.md that indexes them.
    fn interaction_contexts(&mut self, folder: &Path, channel: &str) {
        let container = Container::Design(channel.to_string());
        for entry in self.entries(folder) {
            if entry.name == "README.md" || entry.has_extension("html") {
                continue;
            }
            if entry.has_extension("md") {
                self.push(entry.path, Role::Item { kind: Kind::InteractionContext, container: container.clone() });
            } else {
                self.problem(&entry.path, "BR-12", "`ic/` of a channel holds its README.md, a file per interaction context, and their pages");
            }
        }
        self.index(folder);
    }

    fn features(&mut self, folder: &Path, context: &str) {
        for entry in self.entries(folder) {
            if entry.has_extension("feature") {
                self.push(entry.path, Role::Feature { product_level: false, context: Some(context.to_string()) });
            } else if entry.name != "README.md" {
                self.problem(&entry.path, "BR-12", "the `verification/` of a context holds its README.md and the `.feature` files of Scenarios");
            }
        }
        self.index(folder);
    }
}
