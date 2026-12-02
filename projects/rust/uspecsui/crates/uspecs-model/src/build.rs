//! The files read into one model: the items with their qualified IDs, the links between them both ways, the states of the
//! Entities, and the problems.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use regex::Regex;

use crate::md;
use crate::model::{Container, Kind, Link, Model, Problem, StateRow};
use crate::parse::Parsed;

static TRANSITION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([A-Z][A-Za-z0-9]*) -> ([A-Z][A-Za-z0-9]*)(?:: (.+))?$").expect("a valid pattern"));
static STATE_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`([A-Za-z][A-Za-z0-9]*)`").expect("a valid pattern"));

pub(crate) fn build(root: &Path, files: &[(String, Arc<Parsed>)], walk_problems: Vec<Problem>) -> Model {
    let mut model = Model { root: root.to_path_buf(), ..Model::default() };
    let mut offsets = Vec::with_capacity(files.len());
    for (file, (rel, parsed)) in files.iter().enumerate() {
        model.files.push(rel.clone());
        let offset = model.items.len();
        offsets.push(offset);
        if let Some(product) = &parsed.product {
            model.product = Some(crate::Product { file, ..product.clone() });
        }
        if let Some((title, text)) = &parsed.index {
            let path = rel.rsplit_once('/').map_or("", |(path, _)| path).to_string();
            model.index_by_path.insert(path.clone(), model.indexes.len());
            model.indexes.push(crate::Index { path, title: title.clone(), text: text.clone() });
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
    contexts(&mut model);
    qualify(&mut model);
    link(&mut model, files, &offsets);
    states(&mut model);
    model.problems.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    model.problem_items = problem_items(&model);
    model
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
    let mut counts: HashMap<String, usize> = HashMap::new();
    for item in model.items.iter().filter(|item| !item.kind.is_design()) {
        *counts.entry(item.id.clone()).or_insert(0) += 1;
    }
    for index in 0..model.items.len() {
        let item = &model.items[index];
        let container = container_qid(&item.container);
        let qid = match (&container, item.parent) {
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

/// The states of each Entity, from its `states`, with the use cases whose steps set them, and those whose precondition needs them.
fn states(model: &mut Model) {
    let mut states: HashMap<usize, Vec<StateRow>> = HashMap::new();
    for (index, item) in model.items.iter().enumerate().filter(|(_, item)| item.is_entity()) {
        let rows = states.entry(index).or_default();
        for child in item.field("states").map(|field| field.children.as_slice()).unwrap_or_default() {
            if let Some(transition) = TRANSITION.captures(&child.text) {
                for state in [&transition[1], &transition[2]] {
                    if !rows.iter().any(|row| row.state == state) {
                        rows.push(StateRow { state: state.to_string(), declared: true, set_by: Vec::new(), needed_by: Vec::new() });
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
