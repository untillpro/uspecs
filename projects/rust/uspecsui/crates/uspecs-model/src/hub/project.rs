//! The specification of a software project: its files, its subsystems, its issues, and its scope, read with the checks of their form.

use std::collections::{BTreeMap, VecDeque};

use super::scope::Scope;
use super::*;

pub(super) const RULE: &str = "ProjectSpecification-BR-1";
/// The sections of a project, in their order, and those of a subsystem file.
const SECTIONS: [&str; 10] = ["Scope", "Requires", "Commands", "Checks", "Components", "Subsystems", "Flows", "Issues", "Exposes", "Uses"];
const SUBSYSTEM_SECTIONS: [&str; 3] = ["Components", "Subsystems", "Flows"];
const BULLETS: [&str; 8] = ["root", "read_at", "stack", "owner", "part_owners", "docs", "project_spec_rule_sets", "code_rule_sets"];
const REQUIRED: [&str; 3] = ["root", "stack", "owner"];
const ISSUE_BULLETS: [&str; 3] = ["path", "subsystem", "consequence"];
const ISSUE_REQUIRED: [&str; 2] = ["path", "consequence"];

pattern!(COMMIT, r"^[0-9a-f]{7,64}$");
// A line of components, subsystems, or uses: its name, linked or not, its paths in backticks, `(external)`, then what it is
pattern!(ENTRY, r"^(?P<head>\[[^\]]+\]\([^)\s]+\)|[^,:`\[\]]+?)(?P<paths>(?:, `[^`]+`)*)(?P<external> \(external\))?: (?P<what>.+)$");
pattern!(TODO_MARK, r"^// TODO\([^)]+\): \S.*$");
pattern!(TOOL, r"^(?P<name>[^,:`]+?)(?:, `(?P<command>[^`\s]+)`)?: (?P<what>.+)$");
pattern!(CHECK, r"^`(?P<command>[^`]+)`: (?P<what>.+?)(?:; config `(?P<config>[^`]+)`)?(?:; on (?P<on>`[^`]+`(?:, `[^`]+`)*))?$");
pattern!(LEADING_LINK, r"^\[([^\]]+)\]\(([^)\s]+)\)");

/// A line of `## Components`, `## Subsystems`, or `## Uses`: a name, linked or not, its paths, and whether it is marked `(external)`.
pub(super) struct Entry {
    pub(super) name: String,
    pub(super) link: Option<String>,
    pub(super) paths: Vec<String>,
    pub(super) external: bool,
    pub(super) line: usize,
}

/// A file of a project: the project itself, or a subsystem with a file of its own, with the place of the file that lists it.
pub(super) struct Part {
    pub(super) page: Page,
    pub(super) title: String,
    pub(super) bullets: BTreeMap<String, md::Bullet>,
    pub(super) sections: BTreeMap<String, md::Section>,
    pub(super) components: Vec<Entry>,
    pub(super) subsystems: Vec<Entry>,
    pub(super) parent: Option<usize>,
}

impl Part {
    pub(super) fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.components.iter().chain(&self.subsystems)
    }

    /// The file that the line of a part links, a subsystem.
    pub(super) fn file_of(&self, entry: &Entry) -> Option<PathBuf> {
        entry.link.as_ref().map(|link| target_of(&self.page.path, link))
    }

    /// The line of its title.
    pub(super) fn line(&self) -> usize {
        self.page.doc.sections.first().map_or(1, |section| section.line)
    }
}

pub(super) struct Issue {
    pub(super) page: Page,
    pub(super) path: Option<md::Bullet>,
}

pub(super) struct Project {
    pub(super) folder: PathBuf,
    pub(super) id: String,
    pub(super) file: PathBuf,
    /// Its own file first, then those of its subsystems.
    pub(super) parts: Vec<Part>,
    pub(super) issues: Vec<Issue>,
    pub(super) uses: Vec<Entry>,
    /// The config files of its checks, each with its line.
    pub(super) configs: Vec<(String, usize)>,
    pub(super) root_rel: Option<String>,
    pub(super) root_line: usize,
    pub(super) scope: Scope,
    /// The files of its scope, from its root, when its code is there.
    pub(super) files: Option<Vec<String>>,
}

impl Project {
    pub(super) fn load(report: &mut Report, folder: &Path) -> Project {
        let id = name_of(folder);
        let file = folder.join(format!("{id}.md"));
        let main = read_part(report, &file, &SECTIONS, &BULLETS, &REQUIRED, None);
        let mut project = Project {
            folder: folder.to_path_buf(),
            id,
            file: file.clone(),
            parts: Vec::new(),
            issues: Vec::new(),
            uses: read_entries(report, &main.page, main.sections.get("Uses"), "Uses", false),
            configs: Vec::new(),
            root_rel: None,
            root_line: 1,
            scope: Scope::default(),
            files: None,
        };
        if !main.sections.contains_key("Components") && !main.title.is_empty() {
            report.error(&file, 1, RULE, "no `## Components`, the components of its root");
        }
        let value = |bullet: &md::Bullet| FIELD.captures(&bullet.text).map(|caps| caps[2].to_string()).unwrap_or_default();
        if let Some(root) = main.bullets.get("root") {
            project.root_line = root.line;
            let text = value(root);
            match backticked(&text).as_slice() {
                [path] if path.ends_with('/') && !path.starts_with('/') && !path.split('/').any(|part| part == "..") => project.root_rel = Some(path.clone()),
                _ => report.error(&file, root.line, RULE, format!("`root` is a folder, a path from the root of the hub in backticks, ending in `/`: {text}")),
            }
        }
        if let Some(read_at) = main.bullets.get("read_at") {
            let commit = value(read_at);
            let commit = commit.trim();
            if !COMMIT.is_match(commit) {
                report.error(&file, read_at.line, RULE, format!("`read_at` is the commit of its repository that it was read at, 7 to 64 lowercase hex digits, unquoted: {commit}"));
            }
        }
        if let Some(section) = main.sections.get("Scope") {
            let mut inside = false;
            let mut fenced: Vec<&str> = Vec::new();
            for line in &main.page.doc.lines[section.start..section.end] {
                if line.trim_start().starts_with("```") {
                    inside = !inside;
                } else if inside {
                    fenced.push(line);
                }
            }
            project.scope = Scope::parse(fenced);
        }
        if let Some(section) = main.sections.get("Requires") {
            for (line, text) in main.page.bullets(section).into_iter().map(|(line, text)| (line, text.trim())).filter(|(_, text)| !TOOL.is_match(text)) {
                report.error(&file, line, RULE, format!("a line of `## Requires` is ``- Tool: what it is for, where its version is pinned``, or ``- Tool, `command`: ...`` for a tool that its checks run: {text}"));
            }
        }
        if let Some(section) = main.sections.get("Checks") {
            for (line, text) in main.page.bullets(section).into_iter().map(|(line, text)| (line, text.trim())) {
                match CHECK.captures(text) {
                    Some(caps) => project.configs.extend(caps.name("config").map(|config| (config.as_str().to_string(), line))),
                    None => report.error(&file, line, RULE, format!("a line of `## Checks` is ``- `command`: what it covers``, then optionally ``; config `file` `` and ``; on `pattern`, ...``: {text}")),
                }
            }
        }
        let issues = main.sections.get("Issues").map(|section| main.page.bullets(section).into_iter().map(|(line, text)| (line, text.to_string())).collect::<Vec<_>>());
        project.parts.push(main);
        // The subsystems with a file of their own, from the root down
        let subsystems = folder.join("subsystems");
        let mut queue = VecDeque::from([0]);
        while let Some(at) = queue.pop_front() {
            let targets: Vec<PathBuf> = project.parts[at].subsystems.iter().filter_map(|entry| project.parts[at].file_of(entry)).collect();
            for target in targets {
                let known = project.parts.iter().any(|part| part.page.path == target);
                if known || !target.is_file() || target.parent() != Some(subsystems.as_path()) {
                    continue;
                }
                let child = read_part(report, &target, &SUBSYSTEM_SECTIONS, &["path"], &["path"], Some(at));
                project.parts.push(child);
                queue.push_back(project.parts.len() - 1);
            }
        }
        for (line, text) in issues.into_iter().flatten() {
            let target = LEADING_LINK.captures(&text).map(|link| normal(&folder.join(&link[2])));
            match target.filter(|target| target.parent() == Some(folder.join("issues").as_path())) {
                None => report.error(&file, line, RULE, format!("a line of `## Issues` starts with the title of an issue, linked to its file in `issues/`: - {text}")),
                Some(target) if target.is_file() => project.issues.push(read_issue(report, &target)),
                Some(_) => {}
            }
        }
        project
    }

    pub(super) fn main(&self) -> &Part {
        &self.parts[0]
    }

    /// The folder of its code.
    pub(super) fn root(&self, hub: &Path) -> Option<PathBuf> {
        self.root_rel.as_ref().map(|rel| normal(&hub.join(rel)))
    }

    /// Its files: its own, those of its subsystems, then those of its issues.
    pub(super) fn pages(&self) -> impl Iterator<Item = &Page> {
        self.parts.iter().map(|part| &part.page).chain(self.issues.iter().map(|issue| &issue.page))
    }
}

fn read_part(report: &mut Report, file: &Path, sections: &[&str], bullets: &[&str], required: &[&str], parent: Option<usize>) -> Part {
    let page = Page::read(file);
    let mut part = Part { page, title: String::new(), bullets: BTreeMap::new(), sections: BTreeMap::new(), components: Vec::new(), subsystems: Vec::new(), parent };
    let Some(title) = part.page.title().cloned() else {
        report.error(file, 1, RULE, "a file of a project starts with its title, `# <name>`");
        return part;
    };
    part.title = title.title.clone();
    let lines = &part.page.doc.lines;
    let (description, mut index) = md::first_paragraph(lines, title.start, title.end);
    if description.is_empty() {
        report.error(file, title.line, RULE, "its description follows its title: what it is for, or what it does, in a sentence or two");
    }
    while index < title.end && lines[index].trim().is_empty() {
        index += 1;
    }
    if index < title.end && lines[index].starts_with("- ") {
        for bullet in md::parse_bullets(lines, index, title.end).0 {
            let Some(name) = FIELD.captures(&bullet.text).map(|caps| caps[1].to_string()).filter(|name| bullets.contains(&name.as_str())) else {
                report.error(file, bullet.line, RULE, format!("a bullet of its head is one of {}: {}", list(bullets), bullet.text));
                continue;
            };
            if part.bullets.contains_key(&name) {
                report.error(file, bullet.line, RULE, format!("`{name}` twice"));
            }
            part.bullets.insert(name, bullet);
        }
    }
    for name in required.iter().filter(|name| !part.bullets.contains_key(**name)) {
        report.error(file, title.line, RULE, format!("no `- {name}:`"));
    }
    let mut last: Option<usize> = None;
    for section in part.page.doc.sections.iter().skip(1).filter(|section| section.level == 2) {
        let Some(position) = sections.iter().position(|name| *name == section.title) else {
            report.error(file, section.line, RULE, format!("`## {}` is no section of it; its sections: {}", section.title, list(sections)));
            continue;
        };
        if last.is_some_and(|last| position <= last) {
            report.error(file, section.line, RULE, format!("`## {}` is out of the order {}", section.title, list(sections)));
        }
        last = last.max(Some(position));
        part.sections.insert(section.title.clone(), section.clone());
    }
    part.components = read_entries(report, &part.page, part.sections.get("Components"), "Components", true);
    part.subsystems = read_entries(report, &part.page, part.sections.get("Subsystems"), "Subsystems", true);
    part
}

/// The lines of a section of components, subsystems, or uses.
fn read_entries(report: &mut Report, page: &Page, section: Option<&md::Section>, title: &str, with_paths: bool) -> Vec<Entry> {
    let mut found = Vec::new();
    for (line, text) in section.map(|section| page.bullets(section)).unwrap_or_default() {
        let caps = ENTRY.captures(text.trim());
        let paths = caps.as_ref().map(|caps| backticked(&caps["paths"])).unwrap_or_default();
        let Some(caps) = caps.filter(|_| with_paths != paths.is_empty()) else {
            let form = if with_paths { "``- Name, `path`: what it does``" } else { "`- [project](../project/project.md): what it uses`, or `- Name (external): what it uses`" };
            report.error(&page.path, line, RULE, format!("a line of `## {title}` is {form}: - {text}"));
            continue;
        };
        let head = caps["head"].trim();
        let link = LINK.captures(head);
        let name = link.as_ref().map_or_else(|| head.to_string(), |link| link[1].to_string());
        found.push(Entry { name, link: link.map(|link| link[2].to_string()), paths, external: caps.name("external").is_some(), line });
    }
    found
}

fn read_issue(report: &mut Report, file: &Path) -> Issue {
    const RULE: &str = "Issue-BR-1";
    let page = Page::read(file);
    let Some(title) = page.title().cloned() else {
        report.error(file, 1, self::RULE, "an issue starts with its title, `# <what is wrong>`");
        return Issue { page, path: None };
    };
    let lines = &page.doc.lines;
    let next = |from: usize| (from..title.end).find(|&index| !lines[index].trim().is_empty()).unwrap_or(title.end);
    let mut index = next(title.start);
    if index < title.end && TODO_MARK.is_match(lines[index].trim()) {
        index += 1;
    } else {
        let line = if index < title.end { index + 1 } else { title.line };
        report.error(file, line, RULE, "the body of an issue starts with `// TODO(<who>): <what would fix it>`");
    }
    let marks: usize = md::prose(lines).iter().map(|(_, line)| line.matches(md::TODO).count()).sum();
    if marks > 1 {
        report.error(file, title.line, RULE, format!("an issue carries one `// TODO`, and this one {marks}"));
    }
    index = next(index);
    let mut found: BTreeMap<String, md::Bullet> = BTreeMap::new();
    if index < title.end && lines[index].starts_with("- ") {
        for bullet in md::parse_bullets(lines, index, title.end).0 {
            match FIELD.captures(&bullet.text).map(|caps| caps[1].to_string()).filter(|name| ISSUE_BULLETS.contains(&name.as_str())) {
                Some(name) => {
                    found.insert(name, bullet);
                }
                None => report.error(file, bullet.line, RULE, format!("a bullet of an issue is one of {}: {}", list(ISSUE_BULLETS), bullet.text)),
            }
        }
    }
    for name in ISSUE_REQUIRED.into_iter().filter(|name| !found.contains_key(*name)) {
        report.error(file, title.line, RULE, format!("no `- {name}:`"));
    }
    Issue { path: found.remove("path"), page }
}
