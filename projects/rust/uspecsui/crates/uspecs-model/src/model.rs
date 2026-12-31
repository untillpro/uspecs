//! The model of a specification: its items, the links between them both ways, the states of its entities, and its problems.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::design::Design;
use crate::md::{folder_of, joined, Block, Bullet};
use crate::question::Question;
use crate::progress::{GoalProgress, UseCaseProgress};
use crate::relations::Reference;

/// The kinds of item, as `uspecs.py` names them; a use case is `UseCase` here, `UC` there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Stakeholder,
    TargetGroup,
    ExternalSpec,
    Origin,
    ProductGoal,
    ProductNonGoal,
    Role,
    RoleGroup,
    ExternalSystem,
    Actor,
    Channel,
    Variation,
    ModelElement,
    BusinessRule,
    ProductRequirement,
    AccessRule,
    EntityGrant,
    ChannelGrant,
    Knowledge,
    UseCase,
    Path,
    ActionStep,
    ReferenceStep,
    UCRequirement,
    Context,
    Scenario,
    InteractionContext,
    Component,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Stakeholder => "Stakeholder",
            Kind::TargetGroup => "TargetGroup",
            Kind::ExternalSpec => "ExternalSpec",
            Kind::Origin => "Origin",
            Kind::ProductGoal => "ProductGoal",
            Kind::ProductNonGoal => "ProductNonGoal",
            Kind::Role => "Role",
            Kind::RoleGroup => "RoleGroup",
            Kind::ExternalSystem => "ExternalSystem",
            Kind::Actor => "Actor",
            Kind::Channel => "Channel",
            Kind::Variation => "Variation",
            Kind::ModelElement => "ModelElement",
            Kind::BusinessRule => "BusinessRule",
            Kind::ProductRequirement => "ProductRequirement",
            Kind::AccessRule => "AccessRule",
            Kind::EntityGrant => "EntityGrant",
            Kind::ChannelGrant => "ChannelGrant",
            Kind::Knowledge => "Knowledge",
            Kind::UseCase => "UseCase",
            Kind::Path => "Path",
            Kind::ActionStep => "ActionStep",
            Kind::ReferenceStep => "ReferenceStep",
            Kind::UCRequirement => "UCRequirement",
            Kind::Context => "Context",
            Kind::Scenario => "Scenario",
            Kind::InteractionContext => "HTMLInteractionContext",
            Kind::Component => "HTMLComponent",
        }
    }

    /// A LanguageItem, linked by its qualified ID in backticks, e.g. `` [`Bill`] ``.
    pub fn is_language(self) -> bool {
        matches!(self, Kind::Role | Kind::RoleGroup | Kind::ExternalSystem | Kind::Actor | Kind::ModelElement | Kind::Context | Kind::Channel | Kind::Variation)
    }

    /// A DesignItem: an interaction context or a component, of the class that the design system of its channel tells, today an
    /// HTMLInteractionContext or an HTMLComponent, linked as a LanguageItem is, but always by its qualified ID, its channel or the name of
    /// its design system, `/`, and its ID, e.g. `` [`TableQR/Bill`] `` or `` [`shop/PrimaryButton`] ``.
    pub fn is_design(self) -> bool {
        matches!(self, Kind::InteractionContext | Kind::Component)
    }

    /// A TraceableItem, linked by its ID, e.g. `[R-PAY-1]`.
    pub fn is_traceable(self) -> bool {
        matches!(
            self,
            Kind::UseCase
                | Kind::BusinessRule
                | Kind::ProductRequirement
                | Kind::AccessRule
                | Kind::EntityGrant
                | Kind::ChannelGrant
                | Kind::ProductGoal
                | Kind::ProductNonGoal
                | Kind::Knowledge
                | Kind::Scenario
                | Kind::Stakeholder
                | Kind::TargetGroup
                | Kind::ExternalSpec
                | Kind::Origin
                | Kind::UCRequirement
                | Kind::Path
                | Kind::ActionStep
                | Kind::ReferenceStep
        )
    }

    /// A part of a use case, an entity grant of an AccessRule, or a channel grant of a Channel: shown on the page of what holds it, not in the browser.
    pub fn is_part(self) -> bool {
        matches!(self, Kind::Path | Kind::ActionStep | Kind::ReferenceStep | Kind::UCRequirement | Kind::EntityGrant | Kind::ChannelGrant)
    }
}

/// What holds a LanguageItem and qualifies its ID when the ID is not unique: the model of the product, or a context; or what holds a
/// DesignItem and always qualifies its ID: the design of a channel, by the ID of the channel, or a design system, by its name.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Container {
    #[default]
    None,
    ProductModel,
    Context(String),
    Design(String),
}

#[derive(Clone, Debug)]
pub struct Field {
    pub key: String,
    pub value: String,
    pub line: usize,
    pub children: Vec<Bullet>,
}

/// An outcome of a step: the label of the Entity it writes, the state it moves into, if any, the fields it writes, if the step names
/// them, and `new` or `deleted` when it creates or deletes the Entity.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub entity: String,
    pub state: Option<String>,
    pub line: usize,
    pub fields: Vec<String>,
    pub change: Option<String>,
}

/// A part of an interaction context: the component that its drawing uses, what it does there, the steps it does it for, and the fields it
/// shows, `[`BillLine`].(article, quantity)`, as written.
#[derive(Clone, Debug)]
pub struct Part {
    pub component: String,
    pub does: String,
    pub steps: Vec<String>,
    pub shows: Option<String>,
    pub line: usize,
}

/// A drawing of an interaction context: its `html` block, of the custom elements of the design systems, its name when it is one of the
/// named drawings, a `###` under `## Drawing`, and the line of its heading.
#[derive(Clone, Debug)]
pub struct Drawing {
    pub name: Option<String>,
    pub html: String,
    pub line: usize,
}

/// An item of the specification.
#[derive(Clone, Debug)]
pub struct Item {
    pub kind: Kind,
    pub id: String,
    pub qid: String,
    pub name: Option<String>,
    pub description: String,
    /// The index of its file in `Model::files`.
    pub file: usize,
    pub line: usize,
    /// The last line of what it holds: its file, its section, or its step.
    pub end: usize,
    pub anchor: Option<String>,
    pub container: Container,
    /// The context it belongs to: an element, a use case and its parts, a rule of an element, a Scenario of a context.
    pub context: Option<usize>,
    /// The use case of a path, a step, or a UCRequirement; the element of a rule.
    pub parent: Option<usize>,
    /// The path of a step.
    pub path: Option<usize>,
    pub fields: Vec<Field>,
    /// The labels it names as its upstreams, each with its line.
    pub upstreams: Vec<(String, usize)>,
    /// Its open questions and decisions, in its lines, and its `// TODO` marks of before 0.35, in the order of their lines.
    pub questions: Vec<Question>,
    pub outcomes: Vec<Outcome>,
    /// The labels of the channels that an ActionStep names, those it happens on; none for all those of its use case (ActionStep-BR-12).
    pub channels: Vec<String>,
    /// The label of a path, e.g. `main` or `3a`, or of a step, e.g. `3` or `3a1`.
    pub label: String,
    pub actor: Option<String>,
    pub target: Option<String>,
    pub journey: bool,
    pub product_level: bool,
    pub tagged_status: Option<String>,
    /// The flag of a Scenario, `implemented` as its engineers say it, or `verified` as quality assurance does (Scenario-BR-7).
    pub flag: Option<String>,
    /// The lines of a Scenario after its heading, as written: its steps, Given, When, Then, And, and But, and its examples, if any; and
    /// whether it is tagged `@nfr`, a Scenario of a non-functional requirement.
    pub steps: Vec<String>,
    pub nfr: bool,
    /// The drawings and the parts of an interaction context: the one of `## Drawing`, or each named one, in their order, the first the one
    /// its page opens at.
    pub drawings: Vec<Drawing>,
    pub parts: Vec<Part>,
    /// What its file says after its fields, up to the next item or `##` of the file, without its link definitions, as blocks: free text,
    /// lists, tables, code, and quotes; the rows of a Lookup are its table.
    pub body: Vec<Block>,
}

impl Item {
    pub fn new(kind: Kind, id: impl Into<String>, line: usize) -> Item {
        Item {
            kind,
            id: id.into(),
            qid: String::new(),
            name: None,
            description: String::new(),
            file: 0,
            line,
            end: line,
            anchor: None,
            container: Container::None,
            context: None,
            parent: None,
            path: None,
            fields: Vec::new(),
            upstreams: Vec::new(),
            questions: Vec::new(),
            outcomes: Vec::new(),
            channels: Vec::new(),
            label: String::new(),
            actor: None,
            target: None,
            journey: false,
            product_level: false,
            tagged_status: None,
            flag: None,
            steps: Vec::new(),
            nfr: false,
            drawings: Vec::new(),
            parts: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.key == key)
    }

    pub fn status(&self) -> Option<&str> {
        self.tagged_status.as_deref().or_else(|| self.field("status").map(|field| field.value.as_str()))
    }

    /// The type that a ModelElement, an actor, or an origin says in `- type:`, e.g. `Entity`.
    pub fn element_type(&self) -> Option<&str> {
        self.field("type").map(|field| field.value.as_str())
    }

    pub fn is_entity(&self) -> bool {
        self.kind == Kind::ModelElement && self.element_type() == Some("Entity")
    }

    /// A rule of a ModelElement, written in its file.
    pub fn is_element_rule(&self) -> bool {
        self.kind == Kind::BusinessRule && self.parent.is_some()
    }
}

/// The Product, the `README.md` at the root.
#[derive(Clone, Debug, Default)]
pub struct Product {
    pub title: String,
    pub description: String,
    pub fields: Vec<Field>,
    pub file: usize,
    /// The version of the format that it is written in, `specshub`: that of its hub, or, when no hub names it, that of the frontmatter of its index
    /// (BR-29).
    pub specshub: Option<String>,
    /// Whether the frontmatter of its index has the version at most, which `uspecs.py fix` takes out in a hub; none when it has no frontmatter.
    pub only_version: Option<bool>,
}

/// The version of the specification format that this parser reads, `specshub`, that of the uspecs-specshub skill, which `build.rs` reads.
pub const SPECSHUB: &str = env!("SPECSHUB");

/// The index of every folder of a specification since 0.21, and before it, which the checker renames; both are read.
pub const INDEX: &str = "_index.md";
pub const LEGACY_INDEX: &str = "README.md";

/// Whether a file name is the index of its folder, `_index.md`, or `README.md` of before 0.21.
pub fn is_index(name: &str) -> bool {
    name == INDEX || name == LEGACY_INDEX
}

/// A version of the specification format, `major.minor`, as numbers to compare; none when it is not one.
pub fn version_key(version: &str) -> Option<(u32, u32)> {
    let (major, minor) = version.split_once('.')?;
    let number = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit()).then(|| part.parse::<u32>().ok()).flatten();
    Some((number(major)?, number(minor)?))
}

/// The index of a folder, a collection or a subfolder, such as the actors or their subfolder `guests`: where it is, its title, its text
/// before its first `##`, which says what it holds, and the groups of its items.
#[derive(Clone, Debug)]
pub struct Index {
    /// The path of the folder, relative to the root, with `/`, e.g. `actors/guests` or `contexts/payment/uc`.
    pub path: String,
    pub title: String,
    pub text: Vec<String>,
    /// The groups of a folder of items, a Grouped: the `##` headers of its README.md, each with the `###` within it, and each `###` with
    /// the `####` within it.
    pub groups: Vec<Group>,
}

/// A group of the items of a folder, a header of its README.md, `## Name: description`, or a `###` within one: its name as written,
/// e.g. `POS`, and what it holds; its path, the path of what holds it and its name in lowercase kebab-case, e.g. `normative/pos`, or
/// `normative/pos/kitchen` for a `###` within it, and `normative/pos/kitchen/bar` for a `####` within that (Group-BR-3); the line of its header; the lines of its section that are no rows, such
/// as a paragraph before its table; the keys of its rows, the qualified IDs of its items and the names of its `.feature` files; and the
/// groups within it.
#[derive(Clone, Debug)]
pub struct Group {
    pub name: String,
    pub description: String,
    pub path: String,
    pub line: usize,
    pub text: Vec<String>,
    pub keys: Vec<String>,
    pub groups: Vec<Group>,
}

/// A Gherkin `.feature` file: the index of its file in `Model::files`, its name, from its `Feature:` line, empty when it has none, and
/// its Scenarios. It is no item.
#[derive(Clone, Debug)]
pub struct Feature {
    pub file: usize,
    pub name: String,
    pub scenarios: Vec<usize>,
}

/// A term of the glossary, which is no item: its `###` heading, the `##` section it is under, the line and the anchor of its heading,
/// the lines of its entry, and its open questions and decisions in them, a `// TODO` mark of before 0.35 among them.
#[derive(Clone, Debug)]
pub struct Term {
    pub name: String,
    pub section: Option<String>,
    pub line: usize,
    pub anchor: String,
    pub entry: Vec<String>,
    pub questions: Vec<Question>,
}

/// The glossary, `glossary.md` beside the root `README.md`: the index of its file in `Model::files`, its terms, and its sections, each
/// `##` by its name, `Product` or the ID of a context, and the anchor of its heading; or, when it takes the glossary of an ExternalSpec
/// whole, the terms and the sections of that one, and where they come from (Glossary-BR-3).
#[derive(Clone, Debug)]
pub struct Glossary {
    pub file: usize,
    pub terms: Vec<Term>,
    pub sections: Vec<(String, String)>,
    pub taken: Option<TakenGlossary>,
}

/// The glossary of an ExternalSpec that the glossary of the product takes whole, by its link alone (Glossary-BR-3): the line of the
/// link, its text and its target as written, relative to the glossary, the name of the folder that holds the file, e.g. `uspecs-specshub`,
/// and the description of the glossary that takes it, its lines before the link. Its terms are those of the product glossary, read from
/// the file, with no open question of their own, as `uspecs.py` counts none.
#[derive(Clone, Debug)]
pub struct TakenGlossary {
    pub line: usize,
    pub text: String,
    pub target: String,
    pub name: String,
    pub description: String,
}

/// What an inline link of a text opens, `[text](target)`, its target resolved from the file that holds the text, as `uspecs.py` resolves
/// the links of a file; such a link is no link of the model, and the item that holds it links nothing by it.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// A page outside the specification, by its URL, `http:` or `https:`, which opens in the browser of the system.
    Web(String),
    /// The Product page, by the root `README.md`.
    Product,
    /// An item: the one of its file whose heading the anchor names, else the first of its file.
    Item(usize),
    /// The glossary, at its top; at a term, by its place among its terms; or at a section, by its name.
    Glossary,
    Term(usize),
    Section(String),
    /// A Feature, by its place in `Model::features`.
    Feature(usize),
    /// A folder of items, a collection or a subfolder, by its path, linked by its `README.md` or by itself.
    Folder(String),
    /// What the model does not know, such as a stylesheet or a page that the checker writes, by its path from the root; or a URL of
    /// another scheme, such as `mailto:`.
    Unknown(String),
}

#[derive(Clone, Debug)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    pub file: usize,
    pub line: usize,
    /// In an `upstreams` field, or in the parentheses at the end of a step or of a path heading.
    pub upstream: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub file: String,
    pub line: usize,
    pub rule: String,
    pub message: String,
}

/// A state of an Entity, with the use cases whose steps set it, and those whose precondition needs it.
#[derive(Clone, Debug)]
pub struct StateRow {
    pub state: String,
    pub declared: bool,
    pub set_by: Vec<usize>,
    pub needed_by: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub files: usize,
    pub parsed: usize,
    pub millis: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub root: PathBuf,
    /// The files read, relative to the root, with `/`, and each by its path.
    pub files: Vec<String>,
    pub file_by_path: HashMap<String, usize>,
    pub product: Option<Product>,
    /// The indexes of the collections and their subfolders, and of the collections of each context, by their path.
    pub indexes: Vec<Index>,
    pub index_by_path: HashMap<String, usize>,
    /// Per file of an item or of a Feature that the index of its folder places in a group, by its index in `files`, the path of that
    /// group, the innermost, e.g. `normative/pos`.
    pub grouped: HashMap<usize, String>,
    pub items: Vec<Item>,
    /// The `.feature` files, each a Feature of the Scenarios in `items`.
    pub features: Vec<Feature>,
    pub glossary: Option<Glossary>,
    /// The folders of the design: the design systems, the own ones of the product, then those of the Library that it takes, and each
    /// channel design, with its extension after it.
    pub designs: Vec<Design>,
    pub by_qid: HashMap<String, usize>,
    pub qualified: HashMap<String, usize>,
    pub links: Vec<Link>,
    /// Per item, the indexes in `links` of the links it makes, and of those made to it.
    pub links_out: Vec<Vec<usize>>,
    pub links_in: Vec<Vec<usize>>,
    /// Per Entity, its states.
    pub states: HashMap<usize, Vec<StateRow>>,
    /// Per element of a model that is a part of another one, that one, and per goal, or requirement, that refines others, the first
    /// that it names (Item-BR-3); and per Entity, the entities that its fields link.
    pub under: HashMap<usize, usize>,
    pub references: HashMap<usize, Vec<Reference>>,
    /// Per use case, and per goal, how far it is, worked out from the flags of its Scenarios.
    pub use_cases: HashMap<usize, UseCaseProgress>,
    pub goals: HashMap<usize, GoalProgress>,
    pub problems: Vec<Problem>,
    /// Per problem, the item whose lines hold it, if any.
    pub problem_items: Vec<Option<usize>>,
    pub stats: Stats,
}

impl Model {
    /// The item that a label names: a LanguageItem or a DesignItem by its qualified ID in backticks, or a TraceableItem by its ID.
    pub fn resolve(&self, label: &str) -> Option<usize> {
        if let Some(qid) = label.strip_prefix('`').and_then(|rest| rest.strip_suffix('`')) {
            let item = self.by_qid.get(qid).or_else(|| self.qualified.get(qid)).copied()?;
            let kind = self.items[item].kind;
            return (kind.is_language() || kind.is_design()).then_some(item);
        }
        let item = *self.by_qid.get(label)?;
        self.items[item].kind.is_traceable().then_some(item)
    }

    /// What an inline link opens, `[text](target)`, in a text of a file, by its index in `files`. A target with a scheme, `[a-z]+:`, is a
    /// URL, as `uspecs.py` takes it, which names no file; any other is a path relative to the folder of the file, or an anchor in the file
    /// itself, `#…`, resolved as `uspecs.py` resolves the links of a file, a folder by its index, `_index.md` or `README.md`: the glossary, at the term or the
    /// section that its anchor names; a Feature; an item of the file; the Product; or a folder of items.
    pub fn target(&self, from: usize, link: &str) -> Target {
        if link.split_once(':').is_some_and(|(scheme, _)| !scheme.is_empty() && scheme.bytes().all(|byte| byte.is_ascii_lowercase())) {
            let web = link.starts_with("https://") || link.starts_with("http://");
            return if web { Target::Web(link.to_string()) } else { Target::Unknown(link.to_string()) };
        }
        let (path, anchor) = link.split_once('#').unwrap_or((link, ""));
        let here = self.files.get(from).map_or("", String::as_str);
        let rel = if path.is_empty() { here.to_string() } else { joined(folder_of(here), path) };
        let index_of = |name: &str| if rel.is_empty() { name.to_string() } else { format!("{rel}/{name}") };
        let Some(&file) = self.file_by_path.get(&rel).or_else(|| self.file_by_path.get(&index_of(INDEX))).or_else(|| self.file_by_path.get(&index_of(LEGACY_INDEX))) else {
            return Target::Unknown(rel);
        };
        if let Some(glossary) = self.glossary.as_ref().filter(|glossary| glossary.file == file) {
            if let Some(term) = glossary.terms.iter().position(|term| term.anchor == anchor) {
                return Target::Term(term);
            }
            return match glossary.sections.iter().find(|(_, heading)| heading == anchor) {
                Some((name, _)) => Target::Section(name.clone()),
                None => Target::Glossary,
            };
        }
        if let Some(feature) = self.features.iter().position(|feature| feature.file == file) {
            return Target::Feature(feature);
        }
        // The item whose heading the anchor names, else the first of the file, such as the use case of its requirements
        let in_file: Vec<usize> = (0..self.items.len()).filter(|&index| self.items[index].file == file).collect();
        let named = in_file.iter().copied().find(|&index| !anchor.is_empty() && self.items[index].anchor.as_deref() == Some(anchor));
        if let Some(item) = named.or_else(|| in_file.iter().copied().find(|&index| self.items[index].parent.is_none())) {
            return Target::Item(item);
        }
        if self.product.as_ref().is_some_and(|product| product.file == file) {
            return Target::Product;
        }
        let folder = self.files[file].strip_suffix(INDEX).or_else(|| self.files[file].strip_suffix(LEGACY_INDEX)).map(|folder| folder.trim_end_matches('/'));
        match folder.filter(|folder| self.index_by_path.contains_key(*folder)) {
            Some(folder) => Target::Folder(folder.to_string()),
            None => Target::Unknown(self.files[file].clone()),
        }
    }

    /// The path of the folder that holds an item, e.g. `actors/guests` for a Role of the subfolder `guests`, or `contexts/payment` for
    /// the Context `payment`.
    pub fn collection_of(&self, item: usize) -> &str {
        let file = &self.files[self.items[item].file];
        file.rsplit_once('/').map_or("", |(path, _)| path)
    }

    /// The path of the group or the folder that holds the file of an item or of a Feature: the group that the index of its folder places
    /// it in, e.g. `normative/pos`, else its folder.
    pub fn place_of_file(&self, file: usize) -> &str {
        match self.grouped.get(&file) {
            Some(group) => group,
            None => self.files[file].rsplit_once('/').map_or("", |(path, _)| path),
        }
    }

    /// The path of the group or the folder that holds an item, e.g. `normative/pos` for a rule under `## POS: …` of `normative/README.md`.
    pub fn place_of(&self, item: usize) -> &str {
        self.place_of_file(self.items[item].file)
    }

    /// A group by its path, e.g. `normative/pos`, with the index of its folder.
    pub fn group(&self, path: &str) -> Option<(&Index, &Group)> {
        fn find<'a>(groups: &'a [Group], path: &str) -> Option<&'a Group> {
            groups.iter().find_map(|group| if group.path == path { Some(group) } else { find(&group.groups, path) })
        }
        self.indexes.iter().filter(|index| path.starts_with(&format!("{}/", index.path))).find_map(|index| find(&index.groups, path).map(|group| (index, group)))
    }

    /// The Feature of a Scenario, the `.feature` file that holds it.
    pub fn feature_of(&self, item: usize) -> Option<usize> {
        self.features.iter().position(|feature| feature.file == self.items[item].file)
    }

    /// The item that holds a part: the use case of a path or a step, the element of a rule; the item itself otherwise.
    pub fn top(&self, item: usize) -> usize {
        let mut current = item;
        while let Some(parent) = self.items[current].parent {
            current = parent;
        }
        current
    }

    /// The items that a part holds: the paths, steps, and requirements of a use case, the rules of an element.
    pub fn parts(&self, item: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.items.len()).filter(move |&other| other != item && self.top(other) == item)
    }

    /// The problems in the lines of an item.
    pub fn problems_of(&self, item: usize) -> impl Iterator<Item = &Problem> + '_ {
        let it = &self.items[item];
        let file = &self.files[it.file];
        self.problems.iter().filter(move |problem| &problem.file == file && problem.line >= it.line && problem.line <= it.end)
    }

    /// The open questions of the items and of the terms of the glossary, but the decisions, as `uspecs.py` counts them.
    pub fn open_questions(&self) -> usize {
        let open = |questions: &[Question]| questions.iter().filter(|question| !question.decided()).count();
        let terms: usize = self.glossary.as_ref().map_or(0, |glossary| glossary.terms.iter().map(|term| open(&term.questions)).sum());
        self.items.iter().map(|item| open(&item.questions)).sum::<usize>() + terms
    }
}
