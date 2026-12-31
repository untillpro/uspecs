//! The files read into one model: the items with their qualified IDs, the groups of the folders of items, the links between them both
//! ways, the states of the Entities, how far each use case and each goal is, and the problems.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, LazyLock};

use regex::Regex;

use crate::md::{self, folder_of, joined, Block};
use crate::model::{Container, Feature, Glossary, Group, Item, Kind, Link, Model, Problem, StateRow};
use crate::parse::{Parsed, Placed};

static TRANSITION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([A-Z][A-Za-z0-9]*) -> ([A-Z][A-Za-z0-9]*)(?:: (.+))?$").expect("a valid pattern"));
// A field of an element, `name: type`, its mark after its name, as `ATTRIBUTE` of `uspecs.py` reads it
static ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([a-z][a-z0-9_]*)([?+*]?):(?: (.*))?$").expect("a valid pattern"));
// The rule that computes a field, `computed by [Rule]` in the words after its type
static COMPUTED_BY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bcomputed by \[([^\]`]+)\]").expect("a valid pattern"));
// The links that a type starts with, e.g. ``[`Product`] | [`Item`]``
static LEADING_LABELS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[`[^`\]]+`\](?: \| \[`[^`\]]+`\])*").expect("a valid pattern"));
/// The start of the name of a lifecycle, the field that it moves after it, e.g. `transitions of status`.
const TRANSITIONS_OF: &str = "transitions of ";
static STATE_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`([A-Za-z][A-Za-z0-9]*)`").expect("a valid pattern"));
static EXTERNAL_LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z]+:").expect("a valid pattern"));

/// The title of the glossary, and its first section, of the terms of the whole product.
const GLOSSARY_TITLE: &str = "Glossary";
const GLOSSARY_PRODUCT: &str = "Product";

pub(crate) fn build(root: &Path, files: &[(String, Arc<Parsed>)], walk_problems: Vec<Problem>) -> Model {
    let mut model = Model { root: root.to_path_buf(), ..Model::default() };
    let mut offsets = Vec::with_capacity(files.len());
    for (file, (rel, parsed)) in files.iter().enumerate() {
        model.files.push(rel.clone());
        model.file_by_path.insert(rel.clone(), file);
        let offset = model.items.len();
        offsets.push(offset);
        if let Some(product) = &parsed.product {
            model.product = Some(crate::Product { file, ..product.clone() });
        }
        if let Some((title, text)) = &parsed.index {
            let path = folder_of(rel).to_string();
            model.index_by_path.insert(path.clone(), model.indexes.len());
            model.indexes.push(crate::Index { path, title: title.clone(), text: text.clone(), groups: Vec::new() });
        }
        if let Some(design) = &parsed.design {
            model.designs.push(crate::Design { folder: folder_of(rel).to_string(), file, ..design.clone() });
        }
        if let Some(name) = &parsed.feature {
            model.features.push(Feature { file, name: name.clone(), scenarios: (offset..offset + parsed.items.len()).collect() });
        }
        if let Some(terms) = &parsed.terms {
            // Its sections, each `##` by its name and the anchor of its heading, which a link into the glossary names; those of the glossary
            // that it takes whole, if it does
            let doc = parsed.taken.as_ref().map(|(_, external)| external).or(parsed.doc.as_ref());
            let sections = doc.iter().flat_map(|doc| &doc.sections).filter(|section| section.level == 2).map(|section| (section.title.clone(), section.anchor.clone())).collect();
            let taken = parsed.taken.as_ref().map(|(taken, _)| taken.clone());
            model.glossary = Some(Glossary { file, terms: terms.clone(), sections, taken });
        }
        for item in &parsed.items {
            let mut item = item.clone();
            item.file = file;
            item.parent = item.parent.map(|parent| parent + offset);
            item.path = item.path.map(|path| path + offset);
            model.items.push(item);
        }
        for (line, rule, message) in &parsed.problems {
            model.problems.push(Problem { file: rel.clone(), line: *line, rule: rule.to_string(), message: message.clone() });
        }
    }
    model.problems.extend(walk_problems);
    crate::products::set_version(root, &mut model);
    contexts(&mut model);
    qualify(&mut model);
    groups(&mut model, files);
    link(&mut model, files, &offsets);
    let identifiers = crate::identifiers::problems(&model, files);
    model.problems.extend(identifiers);
    let approved = crate::approved::problems(&model);
    model.problems.extend(approved);
    states(&mut model);
    model.relate();
    model.measure();
    glossary(&mut model, files);
    model.problems.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    model.problem_items = problem_items(&model);
    model
}

/// What the rows of the groups of one index name: the keys that a first cell may name, by its text without its brackets, each with the
/// key of its row and its file; the keys that rows named so far; the file of each row, with the path of its group; and the problems of
/// the rows, by their lines.
struct Rows<'a> {
    known: HashMap<&'a str, (String, usize)>,
    seen: HashSet<String>,
    placed: Vec<(usize, String)>,
    problems: Vec<(usize, String)>,
}

/// The groups of the index of each folder of items, a Grouped, with what their rows name: an item of the folder, by its qualified ID or
/// its ID, or a `.feature` file of it, by its name; a row that names nothing of the folder, or what a row before it named, is a problem
/// (Grouped-BR-1).
fn groups(model: &mut Model, files: &[(String, Arc<Parsed>)]) {
    for (rel, parsed) in files.iter().filter(|(_, parsed)| !parsed.groups.is_empty()) {
        let folder = folder_of(rel);
        if parsed.channel_groups {
            channel_groups(model, folder, &parsed.groups);
            continue;
        }
        let mut rows = Rows { known: HashMap::new(), seen: HashSet::new(), placed: Vec::new(), problems: Vec::new() };
        for item in model.items.iter().filter(|item| item.parent.is_none() && item.kind != Kind::Scenario && folder_of(&model.files[item.file]) == folder) {
            rows.known.insert(&item.id, (item.qid.clone(), item.file));
            rows.known.insert(&item.qid, (item.qid.clone(), item.file));
        }
        for feature in &model.features {
            let (path, name) = model.files[feature.file].rsplit_once('/').unwrap_or(("", &model.files[feature.file]));
            if path == folder {
                rows.known.insert(name, (name.to_string(), feature.file));
            }
        }
        let groups: Vec<Group> = parsed.groups.iter().map(|group| place(group, folder, &mut rows)).collect();
        let Rows { placed, problems, .. } = rows;
        model.grouped.extend(placed);
        for (line, message) in problems {
            model.problems.push(Problem { file: rel.clone(), line, rule: "Grouped-BR-1".to_string(), message });
        }
        if let Some(&index) = model.index_by_path.get(folder) {
            model.indexes[index].groups = groups;
        }
    }
}

/// The groups of `design/channels/_index.md`, which the checker writes: their keys the channel designs that their rows name, each a folder
/// of `design/channels/`; a row that names none is the checker's to write again, and places nothing.
fn channel_groups(model: &mut Model, folder: &str, placed: &[Placed]) {
    fn place(model: &Model, placed: &Placed, folder: &str, within: &str) -> Group {
        let path = format!("{within}/{}", placed.path);
        let keys = placed.rows.iter().filter_map(|row| row.key.clone()).filter(|key| model.index_by_path.contains_key(&format!("{folder}/{key}"))).collect();
        let groups = placed.groups.iter().map(|inner| place(model, inner, folder, &path)).collect();
        Group { name: placed.name.clone(), description: placed.description.clone(), path, line: placed.line, text: placed.text.clone(), keys, groups }
    }
    let groups: Vec<Group> = placed.iter().map(|group| place(model, group, folder, folder)).collect();
    if let Some(&index) = model.index_by_path.get(folder) {
        model.indexes[index].groups = groups;
    }
}

/// A group as its rows place what they name, its path that of what holds it, `within`, and its own, and the groups within it.
fn place(placed: &Placed, within: &str, rows: &mut Rows) -> Group {
    let path = format!("{within}/{}", placed.path);
    let mut keys = Vec::new();
    for row in &placed.rows {
        match row.key.as_deref().and_then(|key| rows.known.get(key)).cloned() {
            None => rows.problems.push((row.line, format!("the row names no item of this folder: {}", row.cell))),
            Some((key, _)) if rows.seen.contains(&key) => rows.problems.push((row.line, format!("{key} is a row of the README.md once, in no group or in one group"))),
            Some((key, file)) => {
                rows.seen.insert(key.clone());
                rows.placed.push((file, path.clone()));
                keys.push(key);
            }
        }
    }
    let groups = placed.groups.iter().map(|inner| place(inner, &path, rows)).collect();
    Group { name: placed.name.clone(), description: placed.description.clone(), path, line: placed.line, text: placed.text.clone(), keys, groups }
}

/// A term or the name of an item as the glossary compares them: lowercase, with no spaces, hyphens, or underscores.
fn glossary_key(name: &str) -> String {
    name.chars().filter(|char| !char.is_whitespace() && *char != '-' && *char != '_').collect::<String>().to_lowercase()
}

/// The glossary: its title, `# Glossary`; a `##` per section, `Product` first, then contexts by their IDs, each once; a `###` per term
/// within a section (Glossary-BR-1); a link into it names one of its headings (Glossary-BR-2); each term once in its section, with an
/// entry (Term-BR-1), and none the name of a LanguageItem, which the model defines (Term-BR-2).
fn glossary(model: &mut Model, files: &[(String, Arc<Parsed>)]) {
    let Some(glossary) = &model.glossary else { return };
    let Some(doc) = files[glossary.file].1.doc.as_ref() else { return };
    let rel = model.files[glossary.file].clone();
    let mut problems: Vec<(String, usize, &str, String)> = Vec::new();
    if doc.sections.first().is_none_or(|title| title.level != 1 || title.title != GLOSSARY_TITLE) {
        problems.push((rel.clone(), 1, "Glossary-BR-1", format!("the glossary starts with its title, `# {GLOSSARY_TITLE}`")));
    }
    let contexts: HashSet<&str> = model.items.iter().filter(|item| item.kind == Kind::Context).map(|item| item.id.as_str()).collect();
    let mut sections: Vec<&str> = Vec::new();
    // A glossary taken whole: no section or term of its own (Glossary-BR-3); the terms of the one taken are not checked here
    let taken = files[glossary.file].1.taken.as_ref();
    for heading in doc.sections.iter().skip(1).filter(|_| taken.is_some()) {
        let message = format!("a glossary that takes {} whole has no section or term of its own; `{}` is one", taken.map_or("", |(taken, _)| &taken.target), heading.title);
        problems.push((rel.clone(), heading.line, "Glossary-BR-3", message));
    }
    for heading in doc.sections.iter().skip(1).filter(|_| taken.is_none()) {
        if heading.level == 2 {
            let title = heading.title.as_str();
            if title != GLOSSARY_PRODUCT && !contexts.contains(title) {
                let message = format!("a section of the glossary is `## {GLOSSARY_PRODUCT}`, or the ID of a context; `{title}` is neither");
                problems.push((rel.clone(), heading.line, "Glossary-BR-1", message));
            } else if sections.contains(&title) {
                problems.push((rel.clone(), heading.line, "Glossary-BR-1", format!("the section `{title}` is in the glossary twice")));
            } else if title == GLOSSARY_PRODUCT && !sections.is_empty() {
                problems.push((rel.clone(), heading.line, "Glossary-BR-1", format!("`## {GLOSSARY_PRODUCT}` is the first section of the glossary")));
            }
            sections.push(title);
        } else if heading.level > 3 || (heading.level == 3 && sections.is_empty()) {
            let message = "a term of the glossary is a `###` under the `##` of its section, and its entry has no heading of its own".to_string();
            problems.push((rel.clone(), heading.line, "Glossary-BR-1", message));
        }
    }
    // A link of any file to a heading of the glossary, which it may not have
    let anchors: HashSet<&str> = doc.sections.iter().chain(taken.iter().flat_map(|(_, external)| &external.sections)).map(|section| section.anchor.as_str()).collect();
    for (file, (from, parsed)) in files.iter().enumerate() {
        for (target, line) in parsed.doc.iter().flat_map(|doc| &doc.links) {
            let Some((path, anchor)) = target.split_once('#').filter(|_| !EXTERNAL_LINK.is_match(target)) else { continue };
            let into = if path.is_empty() { file == glossary.file } else { joined(folder_of(from), path) == rel };
            if into && !anchors.contains(anchor) {
                problems.push((from.clone(), *line, "Glossary-BR-2", format!("the link to {target} names no heading of the glossary")));
            }
        }
    }
    // The names of the LanguageItems, as the glossary compares them, each with the first item that has it
    let mut defined: HashMap<String, usize> = HashMap::new();
    for (index, item) in model.items.iter().enumerate().filter(|(_, item)| item.kind.is_language()) {
        for name in [Some(item.id.as_str()), item.name.as_deref()].into_iter().flatten().filter(|name| !name.is_empty()) {
            defined.entry(glossary_key(name)).or_insert(index);
        }
    }
    let mut seen: HashSet<(Option<&str>, String)> = HashSet::new();
    for term in glossary.terms.iter().filter(|_| taken.is_none()) {
        let key = glossary_key(&term.name);
        if !seen.insert((term.section.as_deref(), key.clone())) {
            let message = format!("the term {} is in the section `{}` twice", term.name, term.section.as_deref().unwrap_or_default());
            problems.push((rel.clone(), term.line, "Term-BR-1", message));
        }
        if term.entry.iter().all(|line| line.trim().is_empty()) {
            let message = format!("the term {} has an entry: its definition, the link of the item it names otherwise, or a `// TODO`", term.name);
            problems.push((rel.clone(), term.line, "Term-BR-1", message));
        }
        if let Some(&item) = defined.get(&key).or_else(|| key.strip_suffix('s').and_then(|single| defined.get(single))) {
            let qid = &model.items[item].qid;
            let message = format!("the term {} names [`{qid}`], which the model defines; the glossary holds the terms that the model does not define", term.name);
            problems.push((rel.clone(), term.line, "Term-BR-2", message));
        }
    }
    let problems: Vec<Problem> =
        problems.into_iter().map(|(file, line, rule, message)| Problem { file, line, rule: rule.to_string(), message }).collect();
    model.problems.extend(problems);
}

impl Model {
    /// Adds problems found outside its own reading, as the checks of its hub find them, each by its file from the root of the product.
    pub fn add_problems(&mut self, problems: impl IntoIterator<Item = Problem>) {
        let count = self.problems.len();
        for problem in problems {
            if !self.problems.contains(&problem) {
                self.problems.push(problem);
            }
        }
        if self.problems.len() > count {
            self.problems.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
            self.problem_items = problem_items(self);
        }
    }
}

/// The item whose lines hold each problem: the one with the fewest lines, as a step is within its path, and a path within its use case.
fn problem_items(model: &Model) -> Vec<Option<usize>> {
    let mut by_file: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, item) in model.items.iter().enumerate() {
        by_file.entry(model.files[item.file].as_str()).or_default().push(index);
    }
    model
        .problems
        .iter()
        .map(|problem| {
            by_file
                .get(problem.file.as_str())?
                .iter()
                .copied()
                .filter(|&index| model.items[index].line <= problem.line && problem.line <= model.items[index].end)
                .min_by_key(|&index| model.items[index].end - model.items[index].line)
        })
        .collect()
}

/// The context of each item that belongs to one, from its container, or from the item that holds it.
fn contexts(model: &mut Model) {
    let by_name: HashMap<String, usize> =
        model.items.iter().enumerate().filter(|(_, item)| item.kind == Kind::Context).map(|(index, item)| (item.id.clone(), index)).collect();
    for index in 0..model.items.len() {
        let context = match (&model.items[index].container, model.items[index].parent) {
            (Container::Context(name), _) => by_name.get(name).copied(),
            (_, Some(parent)) => model.items[parent].context,
            _ => None,
        };
        model.items[index].context = context;
    }
}

fn container_qid(container: &Container) -> Option<String> {
    match container {
        Container::None => None,
        Container::ProductModel => Some("model".to_string()),
        Container::Context(name) | Container::Design(name) => Some(name.clone()),
    }
}

/// The qualified ID of each item: a LanguageItem whose ID is not unique gets the ID of its container, e.g. `payment/Payment`, and a
/// rule of such an element gets it too, e.g. `ordering/Order-BR-1`; a DesignItem always gets it, e.g. `TableQR/Bill`, and makes no other
/// item take its own.
fn qualify(model: &mut Model) {
    // An origin of the Library, a file outside the root, is qualified as `library/<ID>`, so that it never takes the ID of one of the product
    let of_library = |model: &Model, item: &Item| matches!(item.kind, Kind::Origin | Kind::Stakeholder | Kind::TargetGroup | Kind::ExternalSpec) && model.files[item.file].starts_with("../");
    let mut counts: HashMap<String, usize> = HashMap::new();
    for item in model.items.iter().filter(|item| !item.kind.is_design() && !of_library(model, item)) {
        *counts.entry(item.id.clone()).or_insert(0) += 1;
    }
    for index in 0..model.items.len() {
        let item = &model.items[index];
        let container = container_qid(&item.container);
        let qid = match (&container, item.parent) {
            _ if of_library(model, item) => format!("library/{}", item.id),
            (Some(container), _) if item.kind.is_design() => format!("{container}/{}", item.id),
            (Some(container), _) if item.kind.is_language() && counts[&item.id] > 1 => format!("{container}/{}", item.id),
            (_, Some(element)) if item.is_element_rule() => {
                let element = &model.items[element];
                if element.qid != element.id && item.id.starts_with(&format!("{}-", element.id)) {
                    format!("{}{}", element.qid, &item.id[element.id.len()..])
                } else {
                    item.id.clone()
                }
            }
            _ => item.id.clone(),
        };
        model.items[index].qid = qid.clone();
        if let Some(&other) = model.by_qid.get(&qid) {
            let other = &model.items[other];
            let message = format!("qualified ID {qid} is not unique; also at {}:{}", model.files[other.file], other.line);
            let item = &model.items[index];
            model.problems.push(Problem { file: model.files[item.file].clone(), line: item.line, rule: "SpecificationItem-BR-2".to_string(), message });
        } else {
            model.by_qid.insert(qid, index);
        }
    }
    for (index, item) in model.items.iter().enumerate() {
        if let (true, Some(container)) = (item.kind.is_language() || item.kind.is_design(), container_qid(&item.container)) {
            model.qualified.entry(format!("{container}/{}", item.id)).or_insert(index);
        }
    }
}

/// The links of the labels in each file, from the item whose lines hold the label, and the labels that name no item.
fn link(model: &mut Model, files: &[(String, Arc<Parsed>)], offsets: &[usize]) {
    let mut links = Vec::new();
    let mut problems = Vec::new();
    for (file, (rel, parsed)) in files.iter().enumerate() {
        let items = offsets[file]..offsets[file] + parsed.items.len();
        match &parsed.doc {
            Some(doc) => {
                for (label, line) in &doc.labels {
                    let Some(to) = model.resolve(label) else {
                        problems.push(Problem { file: rel.clone(), line: *line, rule: "BR-9".to_string(), message: format!("[{label}] names no item") });
                        continue;
                    };
                    if !parsed.links_count {
                        continue;
                    }
                    let owner = items.clone().filter(|&index| model.items[index].line <= *line && *line <= model.items[index].end).min_by_key(|&index| model.items[index].end - model.items[index].line);
                    if let Some(from) = owner {
                        let upstream = model.items[from].upstreams.iter().any(|(upstream, at)| upstream == label && at == line);
                        links.push(Link { from, to, file, line: *line, upstream });
                    }
                }
            }
            None => {
                for from in items {
                    for (tag, line) in &model.items[from].upstreams {
                        if let Some(to) = model.resolve(tag) {
                            links.push(Link { from, to, file, line: *line, upstream: true });
                        }
                    }
                }
            }
        }
    }
    model.links_out = vec![Vec::new(); model.items.len()];
    model.links_in = vec![Vec::new(); model.items.len()];
    for (index, link) in links.iter().enumerate() {
        model.links_out[link.from].push(index);
        model.links_in[link.to].push(index);
    }
    model.links = links;
    model.problems.extend(problems);
}

/// The states of each Entity, with the use cases whose steps set them, or the rule that gives them, and those whose precondition needs
/// them: of each lifecycle, a field that `transitions of` moves, the values of its Enum, in their order, and the states of its
/// transitions; of an Entity written before 0.18, the states of the transitions of its `states`.
fn states(model: &mut Model) {
    let mut states: HashMap<usize, Vec<StateRow>> = HashMap::new();
    for (index, item) in model.items.iter().enumerate().filter(|(_, item)| item.is_entity()) {
        let rows = states.entry(index).or_default();
        for field in &item.fields {
            let lifecycle = field.key.strip_prefix(TRANSITIONS_OF);
            if lifecycle.is_none() && field.key != "states" {
                continue;
            }
            let type_text = lifecycle.and_then(|name| attribute_type(item, name));
            let mut names = type_text.map(|text| type_values(model, text)).unwrap_or_default();
            for transition in field.children.iter().filter_map(|child| TRANSITION.captures(&child.text)) {
                names.extend([transition[1].to_string(), transition[2].to_string()]);
            }
            for name in names {
                if !rows.iter().any(|row| row.state == name) {
                    rows.push(StateRow { state: name, declared: true, set_by: Vec::new(), needed_by: Vec::new() });
                }
            }
            // The rule that computes the lifecycle sets the states that the rows of its decision table give
            let rule = type_text.and_then(|text| COMPUTED_BY.captures(text)).and_then(|found| model.resolve(&found[1]));
            if let (Some(name), Some(rule)) = (lifecycle, rule) {
                for state in table_outcomes(&model.items[rule], name) {
                    if let Some(row) = rows.iter_mut().find(|row| row.state == state)
                        && !row.set_by.contains(&rule)
                    {
                        row.set_by.push(rule);
                    }
                }
            }
        }
    }
    for step in model.items.iter().filter(|item| item.kind == Kind::ActionStep) {
        let Some(use_case) = step.parent else { continue };
        for outcome in &step.outcomes {
            let (Some(entity), Some(state)) = (model.resolve(&outcome.entity), &outcome.state) else { continue };
            if !model.items[entity].is_entity() {
                continue;
            }
            let rows = states.entry(entity).or_default();
            if !rows.iter().any(|row| &row.state == state) {
                rows.push(StateRow { state: state.clone(), declared: false, set_by: Vec::new(), needed_by: Vec::new() });
            }
            let row = rows.iter_mut().find(|row| &row.state == state).expect("the row is there");
            if !row.set_by.contains(&use_case) {
                row.set_by.push(use_case);
            }
        }
    }
    for (use_case, item) in model.items.iter().enumerate().filter(|(_, item)| item.kind == Kind::UseCase) {
        let Some(precondition) = item.field("precondition") else { continue };
        let entities: Vec<usize> = md::labels(&precondition.value).into_iter().filter_map(|label| model.resolve(label)).filter(|&entity| model.items[entity].is_entity()).collect();
        for word in state_words(&precondition.value) {
            for entity in &entities {
                if let Some(row) = states.get_mut(entity).and_then(|rows| rows.iter_mut().find(|row| row.state == word))
                    && !row.needed_by.contains(&use_case)
                {
                    row.needed_by.push(use_case);
                }
            }
        }
    }
    model.states = states;
}

/// The type of a field of an element, the words after its name, as `- fields:` lists it, e.g. ``[`OrderStatus`]``.
fn attribute_type<'a>(element: &'a Item, name: &str) -> Option<&'a str> {
    let fields = element.field("fields")?;
    let entry = fields.children.iter().filter_map(|child| ATTRIBUTE.captures(&child.text)).find(|entry| &entry[1] == name)?;
    Some(entry.get(3).map_or("", |value| value.as_str()))
}

/// The values of a field, from its type, as `type_values` of `uspecs.py` reads them: `true` and `false` of a `bool`, those it lists after
/// `one of`, and those of the Enum that it links.
fn type_values(model: &Model, text: &str) -> Vec<String> {
    if text.starts_with("bool") {
        return vec!["true".to_string(), "false".to_string()];
    }
    if text.starts_with("one of ") {
        return state_words(text).into_iter().map(str::to_string).collect();
    }
    let Some(leading) = LEADING_LABELS.find(text) else { return Vec::new() };
    let mut names: Vec<String> = Vec::new();
    for target in md::labels(leading.as_str()).into_iter().filter_map(|label| model.resolve(label)).map(|target| &model.items[target]) {
        if target.kind == Kind::ModelElement && target.element_type() == Some("Enum") {
            let values = target.field("values").map_or("", |field| field.value.as_str());
            names.extend(values.split(',').map(str::trim).filter(|value| !value.is_empty() && !names.iter().any(|name| name == value)).map(str::to_string).collect::<Vec<_>>());
        }
    }
    names
}

/// The values that the rows of the decision table of a rule give a field, in the column `→` of the field, e.g.
/// `` → `status` of the [`Bill`] ``; none for a rule in words or a formula.
fn table_outcomes(rule: &Item, name: &str) -> Vec<String> {
    let field = format!("`{name}`");
    for block in &rule.body {
        let Block::Table { head, rows } = block else { continue };
        let Some(column) = head.iter().position(|cell| cell.starts_with('→') && cell.contains(&field)) else { continue };
        return rows.iter().filter_map(|row| row.get(column)).flat_map(|cell| state_words(cell)).map(str::to_string).collect();
    }
    Vec::new()
}

/// The words in backticks that are not links, such as the state in "The [`Bill`] is `Paid`".
fn state_words(text: &str) -> Vec<&str> {
    STATE_WORD
        .captures_iter(text)
        .filter(|caps| {
            let whole = caps.get(0).expect("group 0");
            !text[..whole.start()].ends_with('[') && !text[whole.end()..].starts_with(']')
        })
        .map(|caps| caps.get(1).expect("group 1").as_str())
        .collect()
}
