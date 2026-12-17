//! The problems of a specifications hub beside those of its products, as `uspecs.py` reports them: of its `hub.yml`, of its Library, of its
//! deliverables, and of its projects, each with what it is of and the page that shows it.

use uspecs_model::{HubChecker, Model, Problem};

use super::*;

/// A problem of a specifications hub.
#[derive(Clone, Debug, PartialEq)]
pub struct HubProblem {
    pub spec: Spec,
    /// Its file, from the folder of its specification, e.g. `scripts.md` of a rule set.
    pub place: String,
    /// The rule, the subsystem, or the origin that has it; empty for a file itself.
    pub item: String,
    /// The key of the page that shows it, as that of a mark; none for `hub.yml`, which has no page.
    pub page: Option<String>,
    /// Its file from the root of the hub.
    pub problem: Problem,
}

/// Checks a specifications hub: gives each product the problems of its files that its model does not find, and the hub the others.
pub fn check(checker: &mut HubChecker, products: &mut [Model], workspace: &mut Workspace) {
    let mut problems: Vec<Problem> = Vec::new();
    let mut of_products: Vec<Vec<Problem>> = products.iter().map(|_| Vec::new()).collect();
    let folders: Vec<String> = products.iter().map(|model| format!("{}/", slashed(model.root.strip_prefix(&workspace.root).unwrap_or(&model.root)))).collect();
    for problem in checker.check(products) {
        match folders.iter().position(|folder| problem.file.starts_with(folder.as_str())) {
            Some(at) => of_products[at].push(Problem { file: problem.file[folders[at].len()..].to_string(), ..problem }),
            None => problems.push(problem),
        }
    }
    for ((model, found), folder) in products.iter_mut().zip(of_products).zip(&folders) {
        // The origins of the Library, which the model of every product holds
        let shared = model.problems.iter().filter(|problem| of_library(problem));
        problems.extend(shared.map(|problem| Problem { file: above(folder, &problem.file), ..problem.clone() }));
        model.add_problems(found);
    }
    let mut found: Vec<(usize, HubProblem)> = problems.into_iter().map(|problem| placed(workspace, problem)).collect();
    found.sort_by(|(a, one), (b, other)| (a, &one.problem.file, one.problem.line, &one.problem.message).cmp(&(b, &other.problem.file, other.problem.line, &other.problem.message)));
    found.dedup();
    workspace.problems = found.into_iter().map(|(_, problem)| problem).collect();
}

/// Whether a problem of a product is of an origin of the Library, which the model of every product of a hub holds.
pub fn of_library(problem: &Problem) -> bool {
    problem.file.starts_with("../")
}

/// A path from a folder, which may climb out of it, from what the folder is from.
fn above(folder: &str, path: &str) -> String {
    let mut parts: Vec<&str> = folder.trim_end_matches('/').split('/').collect();
    for part in path.split('/') {
        if part == ".." {
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    parts.join("/")
}

/// The last rule of a topic at a line or above it, if its file has one there.
fn rule_at<'a>(set: &'a RuleSet, problem: &Problem) -> Option<&'a Rule> {
    set.rules().filter(|rule| rule.path == problem.file && rule.line <= problem.line).last()
}

/// A problem with what it is of, its page, and its place in the order of the tree: `hub.yml` and its paths, the Library, its rule sets, the
/// deliverables, then the projects.
fn placed(workspace: &Workspace, problem: Problem) -> (usize, HubProblem) {
    let file = problem.file.clone();
    let within = |folder: &str| file.strip_prefix(folder.trim_end_matches('/')).filter(|rest| rest.is_empty() || rest.starts_with('/')).map(|rest| rest.trim_start_matches('/').to_string());
    let of = |spec: Spec, place: String, item: &str, page: Option<String>| HubProblem { spec, place, item: item.to_string(), page, problem: problem.clone() };
    if let Some(at) = workspace.projects.iter().position(|project| within(&project.folder).is_some()) {
        let project = &workspace.projects[at];
        let page = format!("project/{}", project.name);
        let rule = project.own.iter().find_map(|set| rule_at(set, &problem));
        let part = project.all_components().into_iter().find(|part| part.doc.as_ref().is_some_and(|doc| doc.path == file));
        let (item, page) = match (rule, part) {
            (Some(rule), _) => (rule.id.as_str(), format!("{page}#{}", rule.id)),
            (_, Some(part)) => (part.name.as_str(), format!("{page}/architecture/{}", part.name)),
            _ => ("", page),
        };
        return (1000 + at, of(Spec::Project(project.name.clone()), within(&project.folder).unwrap_or_default(), item, Some(page)));
    }
    if let Some(doc) = workspace.deliverables.iter().find(|doc| doc.path == file) {
        let name = doc_name(doc);
        return (999, of(Spec::Deliverable(name.to_string()), file.rsplit('/').next().unwrap_or_default().to_string(), "", Some(format!("deliverable/{name}"))));
    }
    let Some((library, place)) = workspace.library.as_ref().and_then(|library| within(&library.folder).map(|place| (library, place))) else {
        // `.specshub/` is the folder of `hub.yml` itself
        let place = file.strip_prefix(".specshub/").unwrap_or(&file).to_string();
        return (0, of(Spec::Hub, place, "", None));
    };
    for (at, kind) in library.kinds.iter().enumerate().filter(|(_, kind)| kind.folder != "design-systems") {
        if let Some(set) = kind.sets.iter().find(|set| !set.empty && within(&set.folder).is_some()) {
            let path = format!("{}/{}", kind.folder, set.name);
            let rule = rule_at(set, &problem);
            let page = rule.map_or_else(|| format!("library/{path}"), |rule| format!("library/{path}#{}", rule.id));
            return (2 + at, of(Spec::RuleSet(path), within(&set.folder).unwrap_or_default(), rule.map_or("", |rule| rule.id.as_str()), Some(page)));
        }
    }
    let origin = library.origins.iter().find(|origin| origin.path == file).map(|origin| origin.title.split(':').next().unwrap_or_default().trim());
    let page = origin.map_or_else(|| "library".to_string(), |id| format!("library/origins/{id}"));
    (1, of(Spec::Library, place, origin.unwrap_or_default(), Some(page)))
}
