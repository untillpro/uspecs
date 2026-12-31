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
use crate::design::DesignOf;
use crate::model::{is_index, Container, Kind, Model, Problem, Stats, INDEX, LEGACY_INDEX};
use crate::parse::{parse, Parsed, Role};

static LOWER_KEBAB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$").expect("a valid pattern"));

/// The entries of the root, `glossary.md` among them since 0.15: the terms that the model does not define, which are no items; and
/// `knowledge/` since 0.17, in place of `constraints/`; `deliverables.md` and `spec-rules/`, the own rules of a product, since 0.20.
const ROOT_ENTRIES: [&str; 17] = [
    INDEX, LEGACY_INDEX, "glossary.md", "origins", "goals", "actors", "channels", "variations", "model", "knowledge", "normative", "journeys", "contexts",
    "verification", "design", "deliverables.md", "spec-rules",
];
/// The index of a folder: the one that the hub names, `first`, or the other one, `README.md` of before 0.21 or `_index.md` of a hub that
/// names `README.md`, when only it is there.
fn index_in(folder: &Path, first: &'static str) -> PathBuf {
    let index = folder.join(first);
    let other = if first == INDEX { LEGACY_INDEX } else { INDEX };
    if index.is_file() { index } else if folder.join(other).is_file() { folder.join(other) } else { index }
}

/// The first file of a hub, which makes a folder the root of one, `.specshub/hub.yml`; then that of a hub before 0.24, `.uspecs/specshub.yml`,
/// read until `uspecs.py fix` moves it, and never written, as `uspecs.py` reads them.
pub const HUB_CONFIG: [&str; 2] = [".specshub/hub.yml", ".uspecs/specshub.yml"];

/// The first file of the hub whose root is a folder, the first of [`HUB_CONFIG`] that is there; none when the folder is the root of no hub.
pub fn hub_config(root: &Path) -> Option<PathBuf> {
    HUB_CONFIG.iter().map(|config| root.join(config)).find(|config| config.is_file())
}

/// The name of the index of every folder, from `index:` of `.specshub/hub.yml` of the hub that holds a folder: `README.md` when it names
/// it, `_index.md` otherwise, as `uspecs.py` has it.
pub fn hub_index(folder: &Path) -> &'static str {
    let named = folder.ancestors().find_map(|hub| hub_config(hub).and_then(|config| fs::read_to_string(config).ok())).and_then(|config| {
        config.lines().find_map(|line| line.strip_prefix("index:").map(|value| value.trim().trim_matches(['"', '\'']).to_string()))
    });
    if named.as_deref() == Some(LEGACY_INDEX) { LEGACY_INDEX } else { INDEX }
}

/// The files of a design system, beside its index and `components/`; the extension of a channel has them but the tokens.
const DS_FILES: [&str; 5] = ["assets.css", "tokens.resolver.json", "tokens.css", "components.css", "components.js"];
const CHANNEL_DS_FILES: [&str; 3] = ["assets.css", "components.css", "components.js"];
/// The folders of the root whose items are told by the prefixes of their IDs, of several kinds, or of one, `knowledge/`; `verification/`
/// holds `.feature` files alone.
const PREFIXED: [(&str, &[(&str, Kind)]); 3] = [
    ("goals", &[("G", Kind::ProductGoal), ("NG", Kind::ProductNonGoal)]),
    ("knowledge", &[("KB", Kind::Knowledge)]),
    ("normative", &[("BR", Kind::BusinessRule), ("R", Kind::ProductRequirement), ("AR", Kind::AccessRule)]),
];
/// The folders of the root whose items say their kind in `- type:`.
const TYPED: [(&str, Kind, &[Kind]); 2] =
    [("origins", Kind::Origin, &[Kind::Stakeholder, Kind::TargetGroup, Kind::ExternalSpec]), ("actors", Kind::Actor, &[Kind::Role, Kind::RoleGroup, Kind::ExternalSystem])];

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

/// How a folder of items, a Grouped, or one of its subfolders, is read.
#[derive(Clone)]
enum Load {
    Kinds(&'static str),
    Items(Kind, Container),
    UseCases(Option<String>),
    Features(String),
    InteractionContexts(String),
}

/// The folder of the Library of the hub that holds a folder, which `library:` of its `.specshub/hub.yml` names.
fn library_of(folder: &Path) -> Option<PathBuf> {
    let (workspace, config) = folder.ancestors().find_map(|folder| hub_config(folder).map(|config| (folder, config)))?;
    let config = fs::read_to_string(config).unwrap_or_default();
    let library = config.lines().find_map(|line| line.strip_prefix("library:").map(|value| value.trim().trim_matches(['"', '\'']).to_string()))?;
    Some(workspace.join(library))
}

/// The files of a specification in the order the loader of `uspecs.py` reads them, each with its role, and what is not in the format.
struct Walk {
    root: PathBuf,
    /// The name of the index of every folder, see `hub_index`
    index: &'static str,
    files: Vec<WalkFile>,
    problems: Vec<Problem>,
}

impl Walk {
    fn run(root: &Path) -> Walk {
        let mut walk = Walk { root: root.to_path_buf(), index: hub_index(root), files: Vec::new(), problems: Vec::new() };
        let readme = index_in(root, walk.index);
        if !readme.is_file() {
            walk.problem(root, "BR-19", "a specification has a README.md that holds its Product");
            return walk;
        }
        walk.push(readme, Role::Product);
        for entry in walk.entries(root) {
            if !ROOT_ENTRIES.contains(&entry.name.as_str()) {
                walk.problem(&entry.path, "BR-12", "not part of the format of a SpecsHub specification");
            }
        }
        for name in ["goals", "knowledge", "normative", "verification", "origins", "actors"] {
            let folder = root.join(name);
            if folder.is_dir() {
                walk.subfolders(&folder, &Load::Kinds(name));
            }
        }
        for (name, kind) in [("channels", Kind::Channel), ("variations", Kind::Variation)] {
            let folder = root.join(name);
            if folder.is_dir() {
                walk.subfolders(&folder, &Load::Items(kind, Container::None));
            }
        }
        let model = root.join("model");
        if model.is_dir() {
            walk.subfolders(&model, &Load::Items(Kind::ModelElement, Container::ProductModel));
        }
        let journeys = root.join("journeys");
        if journeys.is_dir() {
            walk.subfolders(&journeys, &Load::UseCases(None));
        }
        let contexts = root.join("contexts");
        if contexts.is_dir() {
            walk.contexts(&contexts);
        }
        let design = root.join("design");
        if design.is_dir() {
            walk.design(&design);
        }
        // The origins of the Library, which the components of its design systems link as their upstreams, `library/<ID>`, and the projects of
        // the hub as their owners
        if let Some(origins) = library_of(root).map(|library| library.join("origins")).filter(|origins| origins.is_dir()) {
            walk.subfolders(&origins, &Load::Kinds("origins"));
        }
        let glossary = root.join("glossary.md");
        if glossary.is_file() {
            walk.push(glossary, Role::Glossary);
        }
        walk
    }

    /// The path of a file from the root; one outside it, of the Library, with `..` up to the folder that holds both, as `uspecs.py` writes it.
    fn rel(&self, path: &Path) -> String {
        if let Ok(inside) = path.strip_prefix(&self.root) {
            return inside.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
        }
        let Some(common) = self.root.ancestors().find(|folder| path.starts_with(folder)) else {
            return path.to_string_lossy().replace('\\', "/");
        };
        let up = self.root.strip_prefix(common).map_or(0, |rest| rest.components().count());
        let down = path.strip_prefix(common).unwrap_or(path).components().map(|part| part.as_os_str().to_string_lossy().into_owned());
        std::iter::repeat_n("..".to_string(), up).chain(down).collect::<Vec<_>>().join("/")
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

    /// A folder of items, a Grouped, and each of its subfolders, a Grouped of its own, named in lowercase kebab-case (BR-25).
    fn subfolders(&mut self, folder: &Path, load: &Load) {
        let name = folder.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let parent = folder.parent();
        let collection = parent == Some(self.root.as_path()) || parent.and_then(Path::parent) == Some(self.root.join("contexts").as_path());
        if !collection && !LOWER_KEBAB.is_match(&name) {
            self.problem(folder, "BR-25", "a subfolder is named in lowercase kebab-case");
        }
        match load {
            Load::Kinds(kinds) => self.kinds_folder(folder, kinds),
            Load::Items(kind, container) => self.item_folder(folder, *kind, container.clone()),
            Load::UseCases(context) => self.use_cases(folder, context.as_deref()),
            Load::Features(context) => self.features(folder, context),
            Load::InteractionContexts(channel) => self.interaction_contexts(folder, channel),
        }
        for entry in self.entries(folder) {
            if entry.is_dir {
                self.subfolders(&entry.path, load);
            }
        }
    }

    /// A folder of one kind, a Grouped: a file per item, named by its ID, and a README.md that indexes them; its subfolders are read on
    /// their own, see `subfolders`. In `components/` of a design system, the parts of the components, `.css` and `.js`, which `uspecs.py`
    /// checks and bundles, are no items.
    fn item_folder(&mut self, folder: &Path, kind: Kind, container: Container) {
        for entry in self.entries(folder) {
            if is_index(&entry.name) || entry.is_dir {
                continue;
            }
            if entry.has_extension("md") {
                self.push(entry.path, Role::Item { kind, container: container.clone() });
            } else if kind == Kind::Component && (entry.has_extension("css") || entry.has_extension("js")) {
                continue;
            } else {
                self.problem(&entry.path, "BR-12", "a folder of items holds its README.md and a file per item");
            }
        }
        self.grouped_index(folder);
    }

    /// A folder of several kinds, a Grouped: a file per item, whose kind the prefix of its ID tells, or its `type`, or in `verification/`
    /// the `.feature` files of Scenarios alone.
    fn kinds_folder(&mut self, folder: &Path, name: &str) {
        let prefixes: &[(&str, Kind)] = PREFIXED.iter().find(|(folder, _)| *folder == name).map_or(&[], |(_, prefixes)| prefixes);
        let typed = TYPED.iter().find(|(folder, _, _)| *folder == name);
        for entry in self.entries(folder) {
            if is_index(&entry.name) || entry.is_dir {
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
        self.grouped_index(folder);
    }

    fn index(&mut self, folder: &Path) {
        self.index_as(folder, Role::Index);
    }

    /// The README.md of a folder of items, a Grouped, which groups its items, and whether the folder has subfolders too (Grouped-BR-3).
    fn grouped_index(&mut self, folder: &Path) {
        let subfolders = self.entries(folder).iter().any(|entry| entry.is_dir);
        self.index_as(folder, Role::Grouped { subfolders });
    }

    fn index_as(&mut self, folder: &Path, role: Role) {
        let readme = index_in(folder, self.index);
        if readme.is_file() {
            self.push(readme, role);
        } else {
            self.problem(folder, "BR-11", "every folder has an `_index.md`; the checker renames a `README.md` of before 0.21");
        }
    }

    fn use_cases(&mut self, folder: &Path, context: Option<&str>) {
        for entry in self.entries(folder) {
            if is_index(&entry.name) || entry.is_dir {
                continue;
            }
            if entry.has_extension("md") {
                self.push(entry.path, Role::UseCase { context: context.map(str::to_string) });
            } else {
                self.problem(&entry.path, "BR-12", "a folder of use cases holds its README.md and a file per use case");
            }
        }
        self.grouped_index(folder);
    }

    fn contexts(&mut self, folder: &Path) {
        for entry in self.entries(folder) {
            if is_index(&entry.name) {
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
        let readme = index_in(folder, self.index);
        if !readme.is_file() {
            self.problem(folder, "BR-11", "every folder has an `_index.md`; the checker renames a `README.md` of before 0.21");
            return;
        }
        self.push(readme, Role::Context { name: name.to_string() });
        for entry in self.entries(folder) {
            match (entry.name.as_str(), entry.is_dir) {
                (INDEX | LEGACY_INDEX, _) => {}
                ("model", true) => self.subfolders(&entry.path, &Load::Items(Kind::ModelElement, Container::Context(name.to_string()))),
                ("uc", true) => self.subfolders(&entry.path, &Load::UseCases(Some(name.to_string()))),
                ("verification", true) => self.subfolders(&entry.path, &Load::Features(name.to_string())),
                _ => self.problem(&entry.path, "BR-12", "a context folder holds its README.md, `model/`, `uc/`, and `verification/`"),
            }
        }
    }

    /// `design/`: its `_index.md`, the design systems of the product, `ds/<name>/`, then those of the Library that it takes, and
    /// `channels/`, a folder per channel design, as `uspecs.py` loads them.
    fn design(&mut self, folder: &Path) {
        self.index(folder);
        let mut own: Vec<String> = Vec::new();
        let mut channels: Option<PathBuf> = None;
        for entry in self.entries(folder) {
            match (entry.name.as_str(), entry.is_dir) {
                (INDEX | LEGACY_INDEX, _) => {}
                ("ds", true) => own = self.own_systems(&entry.path),
                ("channels", true) => channels = Some(entry.path),
                _ => self.problem(&entry.path, "BR-12", "`design/` holds its index, `ds/`, and `channels/`"),
            }
        }
        for (name, library) in self.library_systems(folder) {
            if !own.contains(&name) {
                self.design_system(&library, &name, true);
            }
        }
        if let Some(channels) = channels {
            self.channel_designs(&channels);
        }
    }

    /// `design/ds/`: a folder per design system of the product, named in kebab-case, and nothing else (ProductDesign-BR-3); their names.
    fn own_systems(&mut self, folder: &Path) -> Vec<String> {
        let mut names = Vec::new();
        for entry in self.entries(folder) {
            if !entry.is_dir {
                self.problem(&entry.path, "ProductDesign-BR-3", "`design/ds/` holds a folder per design system, `ds/<name>/`, and nothing else");
            } else if !LOWER_KEBAB.is_match(&entry.name) {
                self.problem(&entry.path, "ProductDesign-BR-3", "a design system is named in lowercase kebab-case, `ds/<name>/`");
            } else {
                self.design_system(&entry.path, &entry.name, false);
                names.push(entry.name);
            }
        }
        names
    }

    /// The design systems of the Library that the product takes, `- ds: <name>, <name>` in the body of `design/_index.md`, before
    /// `## Contents`, each `design-systems/<name>` of the folder that `library:` of `.specshub/hub.yml` names, by its name; none that
    /// is not there, which `uspecs.py` tells (ProductDesign-BR-2).
    fn library_systems(&self, design: &Path) -> Vec<(String, PathBuf)> {
        let Ok(text) = fs::read_to_string(design.join(INDEX)).or_else(|_| fs::read_to_string(design.join(LEGACY_INDEX))) else { return Vec::new() };
        let Some(names) = text.lines().take_while(|line| !line.starts_with("## ")).find_map(|line| line.strip_prefix("- ds:").map(str::to_string)) else {
            return Vec::new();
        };
        let Some(library) = library_of(design) else { return Vec::new() };
        let mut found: Vec<(String, PathBuf)> = Vec::new();
        for name in names.split(',').map(str::trim).filter(|name| !name.is_empty()) {
            let folder = library.join("design-systems").join(name);
            if index_in(&folder, self.index).is_file() && !found.iter().any(|(known, _)| known == name) {
                found.push((name.to_string(), folder));
            }
        }
        found
    }

    /// A design system, of the product or of the Library: its `_index.md`, with its class, its files, and `components/`, a file per
    /// component, qualified by its name.
    fn design_system(&mut self, folder: &Path, name: &str, library: bool) {
        self.index_as(folder, Role::Design { of: DesignOf::System { library }, name: name.to_string() });
        self.system_files(folder, name, false);
    }

    /// The files of a design system or of the extension of a channel, and `components/`, its components, qualified by the name of the
    /// design system or by the channel.
    fn system_files(&mut self, folder: &Path, name: &str, extension: bool) {
        let container = Container::Design(name.to_string());
        let files: &[&str] = if extension { &CHANNEL_DS_FILES } else { &DS_FILES };
        for entry in self.entries(folder) {
            if entry.name == "components" && entry.is_dir {
                self.subfolders(&entry.path, &Load::Items(Kind::Component, container.clone()));
            } else if extension && entry.is_file && (entry.name == "tokens.resolver.json" || entry.name == "tokens.css") {
                self.problem(&entry.path, "ChannelDesign-BR-4", "the extension of a channel has no tokens of its own: they are in the design system it extends");
            } else if !is_index(&entry.name) && !(entry.is_file && files.contains(&entry.name.as_str())) {
                self.problem(&entry.path, "BR-12", "a design system holds its index, its styles, its scripts, its tokens, and `components/`");
            }
        }
    }

    /// `design/channels/`: its `_index.md`, whose sections the checker writes, and a folder per channel design, flat.
    fn channel_designs(&mut self, folder: &Path) {
        self.index_as(folder, Role::ChannelDesigns);
        for entry in self.entries(folder) {
            if entry.is_dir {
                self.channel_design(&entry.path, &entry.name);
            } else if !is_index(&entry.name) {
                self.problem(&entry.path, "BR-12", "`channels/` of the design holds its README.md and a folder per channel");
            }
        }
    }

    /// The folder of a channel design: its `_index.md`, with its class, its design system, and where it starts; the extension of its
    /// design system, `ds/`, with its frame, if any; its interaction contexts, `ic/`; and the pages that the checker writes, which are no
    /// part of the model.
    fn channel_design(&mut self, folder: &Path, channel: &str) {
        self.index_as(folder, Role::Design { of: DesignOf::Channel, name: channel.to_string() });
        for entry in self.entries(folder) {
            match (entry.name.as_str(), entry.is_dir) {
                (INDEX | LEGACY_INDEX, _) => {}
                ("ds", true) => {
                    self.index_as(&entry.path, Role::Design { of: DesignOf::Extension, name: channel.to_string() });
                    self.system_files(&entry.path, channel, true);
                }
                ("ic", true) => self.subfolders(&entry.path, &Load::InteractionContexts(channel.to_string())),
                _ if entry.has_extension("html") => {}
                _ => self.problem(
                    &entry.path,
                    "BR-12",
                    "the folder of a channel holds its index, its navigation map, the extension of its design system, `ds/`, and its interaction contexts, `ic/`; `uspecs.py fix` moves a `Shell.md` of 0.21 into the index",
                ),
            }
        }
    }

    /// `ic/` of a channel: a file per InteractionContext, with the page of each that the checker writes, and a README.md that indexes them.
    fn interaction_contexts(&mut self, folder: &Path, channel: &str) {
        let container = Container::Design(channel.to_string());
        for entry in self.entries(folder) {
            if is_index(&entry.name) || entry.is_dir || entry.has_extension("html") {
                continue;
            }
            if entry.has_extension("md") {
                self.push(entry.path, Role::Item { kind: Kind::InteractionContext, container: container.clone() });
            } else {
                self.problem(&entry.path, "BR-12", "`ic/` of a channel holds its README.md, a file per interaction context, their pages, and its subfolders");
            }
        }
        self.grouped_index(folder);
    }

    fn features(&mut self, folder: &Path, context: &str) {
        for entry in self.entries(folder) {
            if entry.has_extension("feature") {
                self.push(entry.path, Role::Feature { product_level: false, context: Some(context.to_string()) });
            } else if !is_index(&entry.name) && !entry.is_dir {
                self.problem(&entry.path, "BR-12", "the `verification/` of a context holds its README.md, the `.feature` files of Scenarios, and its subfolders");
            }
        }
        self.grouped_index(folder);
    }
}
