//! The owners of a project: its `owner`, the `part_owners` of some of its components and subsystems, its open questions and its `// TODO`
//! marks of before 0.35, which name one of them, and the link definitions of its files.

use super::project::Project;
use crate::question::questions_in;
use super::*;

const ORIGINS: &str = "origins";
const RULE: &str = "ProjectSpecification-BR-10";

pattern!(OWNER_LINK, r"^\[library/([^\]/]+)\]$");
pattern!(PARTS, r"^\[[^\]\[`]+\](?:, \[[^\]\[`]+\])*$");
pattern!(MARK, r"// TODO(?:\(([^)]*)\))?");
pattern!(CODE_SPAN, r"`[^`]*`");

/// The Stakeholders of the Library, the files of its `origins/` with `- type: Stakeholder`, by their IDs, in the order of their paths.
pub(super) type People = Vec<(String, PathBuf)>;

pub(super) fn stakeholders(library: Option<&Path>, index: &str) -> People {
    fn walk(folder: &Path, index: &str, found: &mut People) {
        for path in entries(folder) {
            if path.is_dir() {
                walk(&path, index, found);
            } else if is_markdown(&path) && name_of(&path) != index {
                let page = Page::read(&path);
                let typed = page.doc.sections.first().is_some_and(|section| md::item_head(&page.doc.lines, section).1.iter().any(|bullet| bullet.text == "type: Stakeholder"));
                if typed {
                    found.push((stem_of(&path), path));
                }
            }
        }
    }
    let mut found = People::new();
    if let Some(library) = library {
        walk(&library.join(ORIGINS), index, &mut found);
    }
    let key = |path: &Path| path.components().map(|part| part.as_os_str().to_string_lossy().to_lowercase()).collect::<Vec<_>>();
    found.sort_by_key(|(_, path)| key(path));
    found
}

/// A path from the folder of a file.
fn relative(target: &Path, source: &Path) -> String {
    let from = source.parent().unwrap_or(source);
    let common = from.components().zip(target.components()).take_while(|(a, b)| a == b).count();
    let up = from.components().count() - common;
    let down = target.components().skip(common).map(|part| part.as_os_str().to_string_lossy().into_owned());
    std::iter::repeat_n("..".to_string(), up).chain(down).collect::<Vec<_>>().join("/")
}

/// The parts of a project by the label that links each, with the targets it has from the file of the project: a part that the file of the
/// project lists by its name, one that a subsystem lists by `<ID of the subsystem>/<name>`; a label of two targets is of two parts.
fn part_targets(project: &Project) -> Vec<(String, Vec<String>)> {
    let mut found: Vec<(String, Vec<String>)> = Vec::new();
    for (at, part) in project.parts.iter().enumerate() {
        let (qualifier, file) = if at == 0 { (String::new(), String::new()) } else { (format!("{}/", stem_of(&part.page.path)), relative(&part.page.path, &project.file)) };
        let components = part.components.iter().map(|entry| (entry, format!("{file}#components")));
        let subsystems = part.subsystems.iter().map(|entry| (entry, part.file_of(entry).map_or_else(|| format!("{file}#subsystems"), |target| relative(&target, &project.file))));
        for (entry, target) in components.chain(subsystems) {
            let label = format!("{qualifier}{}", entry.name);
            match found.iter_mut().find(|(known, _)| *known == label) {
                Some((_, targets)) => targets.push(target),
                None => found.push((label, vec![target])),
            }
        }
    }
    found
}

struct PartOwner {
    id: Option<String>,
    line: usize,
    parts: Vec<(String, usize)>,
}

struct Owners<'a> {
    project: &'a Project,
    people: &'a People,
    parts: Vec<(String, Vec<String>)>,
    owner: Option<String>,
    part_owners: Vec<PartOwner>,
}

/// Checks the owners of a project, its marks, and its link definitions.
pub(super) fn check(report: &mut Report, project: &Project, people: &People) {
    let mut owners = Owners { project, people, parts: part_targets(project), owner: None, part_owners: Vec::new() };
    owners.read(report);
    owners.check_people(report);
    owners.check_parts(report);
    owners.check_marks(report);
    owners.check_definitions(report);
}

impl Owners<'_> {
    fn read(&mut self, report: &mut Report) {
        let file = &self.project.file;
        let bullets = &self.project.main().bullets;
        if let Some(owner) = bullets.get("owner") {
            let value = FIELD.captures(&owner.text).map(|caps| caps[2].trim().to_string()).unwrap_or_default();
            let form = "`owner` is one link to a Stakeholder of the Library, `- owner: [library/JaneDoe]`, and the owners of some parts are in `part_owners`";
            self.owner = self.person(report, &value, owner.line, "ProjectSpecification-BR-8", form);
            for child in &owner.children {
                report.error(file, child.line, "ProjectSpecification-BR-8", format!("`owner` has no bullets under it; the owners of some parts are in `part_owners`: {}", child.text));
            }
        }
        if let Some(listed) = bullets.get("part_owners") {
            if listed.text != "part_owners:" || listed.children.is_empty() {
                report.error(file, listed.line, RULE, "`part_owners` has a bullet per owner under it, `- [library/JohnRoe]`, and nothing on its line; with none, it is left out");
            }
            for bullet in &listed.children {
                let owner = self.read_part_owner(report, bullet);
                self.part_owners.push(owner);
            }
        }
    }

    /// The ID of a Stakeholder of the Library from its link.
    fn person(&self, report: &mut Report, value: &str, line: usize, rule: &str, form: &str) -> Option<String> {
        let file = &self.project.file;
        let Some(id) = OWNER_LINK.captures(value).map(|caps| caps[1].to_string()) else {
            report.error(file, line, rule, format!("{form}: {}", if value.is_empty() { "nothing" } else { value }));
            return None;
        };
        if !self.people.iter().any(|(known, _)| *known == id) {
            let known = if self.people.is_empty() { String::new() } else { format!("; its Stakeholders: {}", list(self.people.iter().map(|(id, _)| id))) };
            report.error(file, line, rule, format!("{value} is no Stakeholder of the Library, `{ORIGINS}/{id}.md` with `- type: Stakeholder`{known}"));
            return None;
        }
        Some(id)
    }

    fn read_part_owner(&self, report: &mut Report, bullet: &md::Bullet) -> PartOwner {
        let file = &self.project.file;
        let form = "an owner of `part_owners` is a link to a Stakeholder of the Library, `- [library/JohnRoe]`, its `responsibility` and its `parts` under it";
        let mut owner = PartOwner { id: self.person(report, &bullet.text, bullet.line, RULE, form), line: bullet.line, parts: Vec::new() };
        let (mut responsibility, mut parts) = (None, false);
        for child in &bullet.children {
            let (name, value) = FIELD.captures(&child.text).map(|caps| (caps[1].to_string(), caps[2].trim().to_string())).unwrap_or_default();
            let known = match name.as_str() {
                "responsibility" => responsibility.is_some(),
                "parts" => parts,
                _ => true,
            };
            if known || !child.children.is_empty() {
                report.error(file, child.line, RULE, format!("an owner of `part_owners` has `responsibility` and `parts`, once each, on a line each: {}", child.text));
            } else if name == "responsibility" {
                responsibility = Some(value);
            } else {
                parts = true;
                if PARTS.is_match(&value) {
                    owner.parts = md::labels(&value).into_iter().map(|label| (label.to_string(), child.line)).collect();
                } else {
                    let value = if value.is_empty() { "nothing" } else { &value };
                    report.error(file, child.line, RULE, format!("`parts` is links to components and subsystems, separated by commas, `[Payments], [payments/Bill]`: {value}"));
                }
            }
        }
        if responsibility.unwrap_or_default().is_empty() {
            report.error(file, bullet.line, RULE, "an owner of `part_owners` has a `responsibility`, what they answer for, in words");
        }
        if !parts {
            report.error(file, bullet.line, RULE, "an owner of `part_owners` has `parts`, one at least");
        }
        owner
    }

    /// Each owner of `part_owners` once, and not the owner of the project.
    fn check_people(&self, report: &mut Report) {
        let mut seen: HashSet<&str> = HashSet::new();
        for entry in &self.part_owners {
            let Some(id) = &entry.id else { continue };
            if self.owner.as_ref() == Some(id) {
                report.error(&self.project.file, entry.line, RULE, format!("{id} is the owner of the project, who answers for every part that `part_owners` does not name"));
            } else if seen.contains(id.as_str()) {
                report.error(&self.project.file, entry.line, RULE, format!("{id} twice in `part_owners`; one bullet with all their parts"));
            }
            seen.insert(id);
        }
    }

    /// Each link of `parts` a component or a subsystem of the project, with one owner.
    fn check_parts(&self, report: &mut Report) {
        let (file, id) = (&self.project.file, &self.project.id);
        let mut taken: HashMap<&str, usize> = HashMap::new();
        for (label, line) in self.part_owners.iter().flat_map(|entry| &entry.parts) {
            let count = self.parts.iter().find(|(known, _)| known == label).map_or(0, |(_, targets)| targets.len());
            if count == 0 {
                let inside: Vec<String> = self.parts.iter().filter(|(other, _)| other.ends_with(&format!("/{label}"))).map(|(other, _)| format!("[{other}]")).collect();
                let inside = if inside.is_empty() { String::new() } else { format!("; {}", list(inside)) };
                report.error(file, *line, RULE, format!("[{label}] is no component or subsystem of {id}, by its name in the file of the project, or `<subsystem>/<name>` in the file of a subsystem{inside}"));
            } else if count > 1 {
                report.error(file, *line, RULE, format!("[{label}] names {count} parts of {id}; rename one"));
            }
            if let Some(first) = taken.get(label.as_str()) {
                report.error(file, *line, "ProjectSpecification-BR-9", format!("[{label}] has an owner already, at line {first}; a component or a subsystem has exactly one"));
            }
            taken.entry(label).or_insert(*line);
        }
    }

    /// Each open question of the file of the project and of those of its subsystems names an owner of it, and has its kind and severity; the
    /// sources of a decision are links to files at a commit, to parts of the project, or to what its file defines; a `// TODO` of before
    /// 0.35 is an error; the owner of an issue, who fixes it, is a Stakeholder of the Library.
    fn check_marks(&self, report: &mut Report) {
        let mut owners: Vec<&str> = self.part_owners.iter().filter_map(|entry| entry.id.as_deref()).chain(self.owner.as_deref()).collect();
        owners.sort_unstable();
        owners.dedup();
        let written = self.project.main().bullets.get("owner").map(|owner| owner.line);
        for (at, part) in self.project.parts.iter().enumerate() {
            for (index, line) in md::prose(&part.page.doc.lines) {
                if at == 0 && Some(index + 1) == written {
                    continue;
                }
                if MARK.is_match(&CODE_SPAN.replace_all(line, "…")) {
                    report.error(&part.page.path, index + 1, "BR-23", "since 0.35 an open question of a project is a GitHub alert, `> [!WARNING]`, then `> **Q-<n>**: question?` and its fields, `- owner: [library/<ID>]` first; `uspecs.py fix` migrates a `// TODO` of before");
                }
            }
            // The open questions of the project, since 0.35, name an owner of it, and have their kind and severity
            for question in &questions_in(&part.page.doc.lines, 1) {
                let id = question.id_or_empty();
                if question.decided() {
                    let known = |label: &str| self.parts.iter().any(|(part, _)| part == label) || part.page.defs.iter().any(|(defined, _)| defined == label);
                    for fault in question.source_faults(known) {
                        report.error(&part.page.path, question.line, "BR-3", format!("the decision {id} of the project {fault}"));
                    }
                    continue;
                }
                if !question.owner().and_then(|owner| OWNER_LINK.captures(&format!("[{owner}]")).map(|caps| caps[1].to_string())).is_some_and(|owner| owners.contains(&owner.as_str())) {
                    let whom = if owners.is_empty() { "none yet".to_string() } else { list(owners.iter().map(|owner| format!("[library/{owner}]"))) };
                    let named = question.field("owner").unwrap_or("nobody");
                    report.error(&part.page.path, question.line, "ProjectSpecification-BR-11", format!("an open question of a project names an owner of it, `- owner: [library/<ID>]`, and {id} names {named}; its owners are {whom}"));
                }
                for name in ["kind", "severity"] {
                    if question.field(name).is_none() {
                        report.error(&part.page.path, question.line, "BR-23", format!("{id} of the project has no `{name}`"));
                    }
                }
            }
        }
        for issue in &self.project.issues {
            let (Some(named), Some(line)) = (issue.head.field("owner"), issue.head.line_of("owner")) else {
                continue;
            };
            let known = OWNER_LINK.captures(named).is_some_and(|caps| self.people.iter().any(|(id, _)| id == &caps[1]));
            if !known {
                let named = if named.is_empty() { "nobody" } else { named };
                report.error(&issue.page.path, line, "Issue-BR-1", format!("the owner of an issue, who fixes it, is a Stakeholder of the Library by their link, `[library/<ID>]`, and {named} is none"));
            }
        }
    }

    /// The definitions of the links of each file, as `uspecs.py fix` writes them, in the order of the labels.
    fn check_definitions(&self, report: &mut Report) {
        let in_parts: HashSet<&str> = self.part_owners.iter().flat_map(|entry| &entry.parts).map(|(label, _)| label.as_str()).collect();
        for (at, page) in self.project.pages().enumerate() {
            let mut wanted: Vec<(String, String)> = Vec::new();
            for (label, _) in &page.doc.labels {
                let person = label.strip_prefix("library/").and_then(|id| self.people.iter().rev().find(|(known, _)| known == id));
                let part = self.parts.iter().find(|(known, _)| at == 0 && known == label && in_parts.contains(label.as_str()));
                let target = match (person, part) {
                    (Some((_, file)), _) => Some(relative(file, &page.path)),
                    (None, Some((_, targets))) => targets.first().cloned(),
                    (None, None) => page.defs.iter().find(|(known, _)| known == label).map(|(_, target)| target.clone()),
                };
                if let Some(target) = target.filter(|_| !wanted.iter().any(|(known, _)| known == label)) {
                    wanted.push((label.clone(), target));
                }
            }
            if wanted != page.defs {
                report.error(&page.path, page.doc.lines.len(), "BR-10", format!("the link definitions at the end are not up to date; run `{FIX_COMMAND}`"));
            }
        }
    }
}
