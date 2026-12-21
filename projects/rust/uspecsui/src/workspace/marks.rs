//! The open questions of a specifications hub beside those of its products, in the files of its Library, of its deliverables, and of its
//! projects, alerts since 0.35, and `// TODO` marks before, but the decisions, each with what it is of and the page that shows it.

use uspecs_model::question::questions_in;
use uspecs_model::Question;

use super::*;

/// What a mark or a problem is of: `hub.yml` and its paths, the Library, one of its rule sets, by its path, e.g. `code-rules/python`, a
/// deliverable, or a project.
#[derive(Clone, Debug, PartialEq)]
pub enum Spec {
    Hub,
    Library,
    RuleSet(String),
    Deliverable(String),
    Project(String),
}

/// An open question of a specifications hub.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub spec: Spec,
    /// Where it is in its specification: its topic, or the section of its file.
    pub place: String,
    /// The rule, the origin, the subsystem, the issue, or the design system that has it; empty for the text of a file itself.
    pub item: String,
    /// The key of the page that shows it, `library/origins/<ID>` for an origin, which opens as an item of a product; and its place among
    /// the marks of that page.
    pub page: String,
    pub n: usize,
    /// Its file, from the root of the hub, and its line.
    pub file: String,
    pub line: usize,
    pub question: Question,
}

const MARK: &str = "// TODO";

/// The marks of a line: the text after each, up to the next; none in a code span, where one is quoted, not asked.
fn marks_of(line: &str) -> Vec<&str> {
    let starts: Vec<usize> = line.match_indices(MARK).map(|(at, _)| at).filter(|&at| line[..at].matches('`').count().is_multiple_of(2)).collect();
    let ends = starts.iter().skip(1).copied().chain(std::iter::once(line.len()));
    starts.iter().zip(ends).map(|(&at, end)| line[at + MARK.len()..end].trim_matches(|c| c == ' ' || c == ':')).collect()
}

/// A file whose marks are read: what it is of, its place, empty for the section that each is in, its item, and its page; `ruled`, a topic
/// of rules, whose marks are of them.
struct Source<'a> {
    spec: &'a Spec,
    place: &'a str,
    item: &'a str,
    page: &'a str,
    file: &'a str,
    ruled: bool,
}

/// Adds the open questions of a file, outside its fenced blocks, its alerts and its marks, in the order of their lines, but its decisions.
fn read_marks(root: &Path, source: &Source, found: &mut Vec<Mark>) {
    let Ok(text) = std::fs::read_to_string(root.join(source.file)) else { return };
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    let mut alerts: Vec<Question> = questions_in(&lines, 1).into_iter().filter(|question| !question.decided()).collect();
    alerts.reverse();
    let (mut fenced, mut rule, mut section) = (false, None::<String>, None::<String>);
    for (at, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if let Some(title) = line.strip_prefix("## ") {
            section = Some(title.trim().to_string());
            rule = None;
        } else if let Some(title) = line.strip_prefix("### ").filter(|_| source.ruled) {
            rule = Some(title.split(':').next().unwrap_or_default().trim().to_string());
        }
        let mut questions: Vec<Question> = marks_of(line).into_iter().map(|text| Question::mark(if text.is_empty() { "open" } else { text }, at + 1)).collect();
        if alerts.last().is_some_and(|alert| alert.line == at + 1) {
            questions.extend(alerts.pop());
        }
        for question in questions {
            let page = rule.as_ref().map_or_else(|| source.page.to_string(), |rule| format!("{}#{rule}", source.page));
            let n = found.iter().filter(|mark| mark.page == page).count();
            found.push(Mark {
                spec: source.spec.clone(),
                place: if source.place.is_empty() { section.clone().unwrap_or_else(|| "Overview".to_string()) } else { source.place.to_string() },
                item: rule.clone().unwrap_or_else(|| source.item.to_string()),
                page,
                n,
                file: source.file.to_string(),
                line: at + 1,
                question,
            });
        }
    }
}

/// The marks of the specifications hub, in the order of the tree: of its Library, its kinds, then its origins, of its deliverables, then
/// of its projects, each file in the order of its lines.
pub fn marks(workspace: &Workspace) -> Vec<Mark> {
    let mut found = Vec::new();
    let mut add = |source: Source| read_marks(&workspace.root, &source, &mut found);
    if let Some(library) = &workspace.library {
        let spec = &Spec::Library;
        if let Some(index) = &library.index {
            add(Source { spec, place: "", item: "", page: "library", file: &index.path, ruled: false });
        }
        for kind in &library.kinds {
            for set in kind.sets.iter().filter(|set| !set.empty) {
                let path = format!("{}/{}", kind.folder, set.name);
                let page = &format!("library/{path}");
                // A design system, which is no rule set, is of the Library itself
                let design = kind.folder == "design-systems";
                let (spec, item) = if design { (&Spec::Library, set.name.as_str()) } else { (&Spec::RuleSet(path), "") };
                if let Some(index) = &set.index {
                    add(Source { spec, place: if design { &kind.title } else { "" }, item, page, file: &index.path, ruled: false });
                }
                for topic in &set.topics {
                    add(Source { spec, place: if design { &kind.title } else { &topic.title }, item, page, file: &topic.path, ruled: !design });
                }
            }
        }
        for origin in &library.origins {
            let item = origin.title.split(':').next().unwrap_or_default().trim();
            add(Source { spec, place: "Origins", item, page: &format!("library/origins/{item}"), file: &origin.path, ruled: false });
        }
    }
    for doc in &workspace.deliverables {
        let name = doc_name(doc);
        add(Source { spec: &Spec::Deliverable(name.to_string()), place: "", item: "", page: &format!("deliverable/{name}"), file: &doc.path, ruled: false });
    }
    for project in &workspace.projects {
        let spec = &Spec::Project(project.name.clone());
        let page = &format!("project/{}", project.name);
        add(Source { spec, place: "", item: "", page, file: &project.doc.path, ruled: false });
        for part in project.all_components() {
            if let Some(doc) = &part.doc {
                add(Source { spec, place: "", item: &part.name, page: &format!("{page}/architecture/{}", part.name), file: &doc.path, ruled: false });
            }
        }
        for set in &project.own {
            if let Some(index) = &set.index {
                add(Source { spec, place: "", item: "", page, file: &index.path, ruled: false });
            }
            for topic in &set.topics {
                add(Source { spec, place: &topic.title, item: "", page, file: &topic.path, ruled: true });
            }
        }
    }
    found
}
