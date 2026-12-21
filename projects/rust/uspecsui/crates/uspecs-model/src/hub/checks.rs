//! The checks of a project as a whole: its files, its links, its subsystems, the names of its parts, its flows, what it uses, and its paths
//! and their coverage of its code.

use std::collections::{BTreeMap, BTreeSet};

use super::flows::{flowchart, foundations, label_items, Chart, FOUNDATION, MAX_LABEL_ITEMS};
use super::project::{Entry, Part, Project, RULE};
use super::scope::{is_glob, names_something, pattern_regex};
use super::*;

impl Project {
    pub(super) fn check(&self, report: &mut Report, projects: &HashSet<PathBuf>) {
        self.check_files(report);
        self.check_links(report);
        self.check_subsystems(report);
        self.check_names(report);
        for part in &self.parts {
            self.check_flows(report, part);
        }
        self.check_uses(report, projects);
    }

    /// Its file is `<ID>/<ID>.md` in kebab-case, titled by its ID, and every file of its folder is linked: a subsystem by its parent, an
    /// issue by `## Issues`.
    fn check_files(&self, report: &mut Report) {
        let id = &self.id;
        if !KEBAB.is_match(id) {
            report.error(&self.file, 1, RULE, format!("the ID of a project is in kebab-case, e.g. `order-backend`: {id}"));
        }
        if !self.main().title.is_empty() && self.main().title != *id {
            report.error(&self.file, 1, RULE, format!("its title is its ID, `# {id}`, the name of its folder and of its file"));
        }
        for path in entries(&self.folder) {
            let name = name_of(&path);
            let folder = path.is_dir();
            if name.starts_with('.') || (folder && (name == "spec-rules" || name == "code-rules")) {
                continue;
            }
            if folder && (name == "subsystems" || name == "issues") {
                for inner in entries(&path) {
                    if name == "issues" && !crate::issue::is_issue_file(&name_of(&inner)) {
                        report.error(&inner, 1, RULE, "`issues/` holds files `I-<n>.md`, an issue each, by its ID");
                    } else if name == "subsystems" && (!is_markdown(&inner) || !KEBAB.is_match(&stem_of(&inner))) {
                        report.error(&inner, 1, RULE, format!("`{name}/` holds files `<ID>.md`, the ID in kebab-case"));
                    } else if !self.pages().any(|page| page.path == inner) {
                        let whose = if name == "subsystems" { "the `## Subsystems` of its parent" } else { "`## Issues` of the project" };
                        report.error(&inner, 1, RULE, format!("no line of {whose} links it"));
                    }
                }
            } else if path != self.file {
                report.error(&path, 1, RULE, format!("the folder of a project holds `{id}.md`, `subsystems/`, `issues/`, and its own rules, `spec-rules/` and `code-rules/`, alone"));
            }
        }
    }

    fn check_links(&self, report: &mut Report) {
        for page in self.pages() {
            for (target, line) in page.doc.links.iter().filter(|(target, _)| !is_outside(target)) {
                if !target_of(&page.path, target).exists() {
                    report.error(&page.path, *line, RULE, format!("{target} names no file"));
                }
            }
        }
    }

    /// Every subsystem is a file of `subsystems/`, with two parts at least, and the line of its parent links it.
    fn check_subsystems(&self, report: &mut Report) {
        const RULE: &str = "Subsystem-BR-9";
        let folder = self.folder.join("subsystems");
        for part in &self.parts {
            for entry in part.subsystems.iter().filter(|entry| part.file_of(entry).is_none_or(|target| target.parent() != Some(folder.as_path()))) {
                report.error(&part.page.path, entry.line, RULE, format!("the subsystem {} is a file of `subsystems/`, with its components and its flows, linked by this line; or a component, in `## Components`, when it has no parts of its own", entry.name));
            }
        }
        for part in &self.parts[1..] {
            let count = part.entries().count();
            if count < 2 {
                report.error(&part.page.path, part.line(), RULE, format!("a subsystem has two parts at least, in `## Components` and `## Subsystems`, and it has {count}; with one part or none it is a component of its parent"));
            }
        }
    }

    /// The name of a component or a subsystem is unique in the project, case aside, and that of a subsystem is the title of its file.
    fn check_names(&self, report: &mut Report) {
        const RULE: &str = "Subsystem-BR-10";
        let mut seen: HashMap<String, (&Part, &Entry)> = HashMap::new();
        for part in &self.parts {
            let mut entries: Vec<&Entry> = part.entries().collect();
            entries.sort_by_key(|entry| entry.line);
            for entry in entries {
                let file = part.file_of(entry);
                let own = self.parts[1..].iter().find(|other| Some(&other.page.path) == file.as_ref());
                if let Some(own) = own.filter(|own| !own.title.is_empty() && own.title != entry.name) {
                    report.error(&own.page.path, own.line(), RULE, format!("its title is its name on the line of its parent, {}: {}", entry.name, own.title));
                }
                let Some((first_part, first)) = seen.get(&entry.name.to_lowercase()) else {
                    seen.insert(entry.name.to_lowercase(), (part, entry));
                    continue;
                };
                let whose = format!("{}:{}", report.rel(&first_part.page.path), first.line);
                let message = if file.is_some() && file == first_part.file_of(first) {
                    format!("the subsystem {} is listed twice, first in {whose}: remove one of the lines", entry.name)
                } else {
                    format!("{} names another part of the project too, {whose}: name each by what it does; their folders stay as they are", entry.name)
                };
                report.error(&part.page.path, entry.line, RULE, message);
            }
        }
    }

    /// A file with two parts or more has flows; the nodes of each diagram are defined above it, each has an edge, and the labels of its
    /// edges name three items at most.
    fn check_flows(&self, report: &mut Report, part: &Part) {
        const RULE: &str = "Subsystem-BR-2";
        let (file, doc) = (&part.page.path, &part.page.doc);
        let Some(section) = part.sections.get("Flows") else {
            let count = part.entries().count();
            if count >= 2 {
                report.error(file, part.line(), "Subsystem-BR-4", format!("it has {count} parts, components and subsystems, and no `## Flows`: its principle, then a `flowchart TD` of how they interact"));
            }
            return;
        };
        let own: BTreeSet<&str> = part.entries().map(|entry| entry.name.as_str()).collect();
        let mut known: BTreeSet<&str> = own.iter().copied().chain(self.uses.iter().map(|entry| entry.name.as_str())).collect();
        // The parts of each subsystem above it, up to the file of the project, which a flow that crosses its border reaches
        let mut above = part.parent;
        while let Some(at) = above {
            known.extend(self.parts[at].entries().map(|entry| entry.name.as_str()));
            above = self.parts[at].parent;
        }
        // `## Flows` with its subsections, a `### <Part>` per foundation part, up to the next `##`
        let end = doc.sections.iter().find(|other| other.line > section.line && other.level <= 2).map_or(doc.lines.len(), |other| other.line - 1);
        let subsections: Vec<&md::Section> = doc.sections.iter().filter(|other| section.line < other.line && other.line <= end && other.level == 3).collect();
        let chart = flowchart(&doc.lines, section.start, end);
        for (line, label) in chart.labels.iter().filter(|(_, label)| label_items(label) > MAX_LABEL_ITEMS) {
            report.error(file, *line, RULE, format!("a label of an edge names {MAX_LABEL_ITEMS} items at most, then `...`: {label}"));
        }
        let mut named: BTreeSet<&str> = BTreeSet::new();
        for (id, node) in &chart.nodes {
            let names: Vec<&str> = node.label.split(',').map(str::trim).collect();
            named.extend(&names);
            if node.class.as_deref() == Some("technology") || node.shape.starts_with("([") {
                continue;
            }
            let unknown: Vec<&str> = names.into_iter().filter(|name| !known.contains(name)).collect();
            if !unknown.is_empty() {
                report.error(file, section.line, RULE, format!("the node {id} names {}, which is no component or subsystem of the file or of a subsystem above it, and no project or system of `## Uses`; or mark it `:::technology`, or draw an actor `([...])`", list(unknown)));
            }
        }
        if !chart.nodes.is_empty() {
            for name in own.iter().filter(|name| !named.contains(**name)) {
                report.error(file, section.line, RULE, format!("{name} is a component or a subsystem of the file, and no node of its diagram"));
            }
            for id in chart.nodes.keys().filter(|id| !chart.linked.contains(*id)) {
                report.error(file, section.line, RULE, format!("the node {id} has no edge: draw what it sends or receives, or remove it"));
            }
        }
        check_foundations(report, file, section, &subsections, &chart, &own);
    }

    /// Each linked use is a project of the hub; an unlinked one is marked `(external)`.
    fn check_uses(&self, report: &mut Report, projects: &HashSet<PathBuf>) {
        const RULE: &str = "ProjectSpecification-BR-4";
        for entry in &self.uses {
            match &entry.link {
                None if !entry.external => report.error(&self.file, entry.line, RULE, format!("{} is no project of the hub: link it, or mark it `(external)`", entry.name)),
                Some(link) if !projects.contains(&target_of(&self.file, link)) => report.error(&self.file, entry.line, RULE, format!("{link} names no project of the hub")),
                _ => {}
            }
        }
    }

    /// The paths that its files give, from its root, with where each is written: of components and subsystems, of checks, and of issues.
    fn code_paths(&self) -> Vec<(&Path, usize, String)> {
        let mut found: Vec<(&Path, usize, String)> = Vec::new();
        for part in &self.parts {
            let file = part.page.path.as_path();
            found.extend(part.entries().flat_map(|entry| entry.paths.iter().map(move |path| (file, entry.line, path.clone()))));
            found.extend(part.bullets.get("path").into_iter().flat_map(|bullet| backticked(&bullet.text).into_iter().map(move |path| (file, bullet.line, path))));
        }
        found.extend(self.configs.iter().map(|(config, line)| (self.file.as_path(), *line, config.clone())));
        for issue in &self.issues {
            let file = issue.page.path.as_path();
            found.extend(issue.path.iter().flat_map(|bullet| backticked(&bullet.text).into_iter().map(move |path| (file, bullet.line, path))));
        }
        found
    }

    /// Each path exists and is in its scope.
    pub(super) fn check_paths(&self, report: &mut Report) {
        const RULE: &str = "ProjectSpecification-BR-3";
        let (Some(root), Some(root_rel)) = (self.root(&report.root), &self.root_rel) else { return };
        for (file, line, path) in self.code_paths() {
            let rel = path.trim_matches('/');
            let there = if is_glob(rel) { names_something(&root, rel) } else { root.join(rel).exists() };
            if !there {
                report.error(file, line, RULE, format!("`{path}` names nothing under the root of {}, `{root_rel}`", self.id));
            } else if !is_glob(rel) && !self.scope.holds(rel, root.join(rel).is_dir()) {
                report.error(file, line, RULE, format!("`{path}` is out of the scope of {}", self.id));
            }
        }
    }

    /// Every file of the scope in a folder is in a component or a subsystem, by a path that names it, its folder, or a pattern; the files
    /// right at the root are the project's own; each gap named once, by the highest folder that no component covers any of.
    pub(super) fn check_coverage(&self, report: &mut Report) {
        let Some(files) = &self.files else { return };
        let paths: Vec<String> = self.parts.iter().flat_map(Part::entries).flat_map(|entry| &entry.paths).map(|path| {
            let path = path.trim();
            path.strip_prefix("./").unwrap_or(path).trim_end_matches('/').to_string()
        }).collect();
        let patterns: Vec<Regex> = paths.iter().filter(|path| is_glob(path)).map(|path| pattern_regex(path).0).collect();
        // A leading `/` anchors a pattern at the root, as in the scope; a plain path is from the root either way
        let plain: HashSet<&str> = paths.iter().filter(|path| !is_glob(path)).map(|path| path.trim_start_matches('/')).filter(|path| !path.is_empty()).collect();
        let prefixes = |file: &'_ str| -> Vec<String> { file.match_indices('/').map(|(at, _)| file[..at].to_string()).collect() };
        let mut held: HashSet<String> = HashSet::new();
        let mut gaps: Vec<&String> = Vec::new();
        for file in files.iter().filter(|file| file.contains('/')) {
            let over = prefixes(file);
            let covered = std::iter::once(file).chain(&over).any(|prefix| plain.contains(prefix.as_str()) || patterns.iter().any(|pattern| pattern.is_match(prefix)));
            if covered { held.extend(over) } else { gaps.push(file) }
        }
        let line = self.main().sections.get("Components").map_or(1, |section| section.line);
        let mut named: BTreeSet<String> = BTreeSet::new();
        for gap in gaps {
            // The highest folder over it of which no file is covered, or the file itself
            let name = prefixes(gap).into_iter().find(|folder| !held.contains(folder)).map_or_else(|| gap.clone(), |folder| format!("{folder}/"));
            if named.insert(name.clone()) {
                report.error(&self.file, line, "ProjectSpecification-BR-6", format!("`{name}`, in the scope of {}, is in no component or subsystem: a component for it, a path added to one, or `!{name}` in the scope when it is no part of the project", self.id));
            }
        }
    }
}

/// One arrow per direction between two nodes, Subsystem-BR-2; each foundation part, Subsystem-BR-8, with a diagram of its own,
/// `### <name>`, which holds its arrows, and every arrow of a subsection one of its part.
fn check_foundations(report: &mut Report, file: &Path, section: &md::Section, subsections: &[&md::Section], chart: &Chart, own: &BTreeSet<&str>) {
    const RULE: &str = "Subsystem-BR-8";
    let mut seen: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for (line, sender, receiver) in &chart.arrows {
        match seen.get(&(sender.as_str(), receiver.as_str())) {
            Some(first) => report.error(file, *line, "Subsystem-BR-2", format!("a second arrow from {sender} to {receiver}, after line {first}: one arrow per direction, its label what is sent")),
            None => {
                seen.insert((sender, receiver), *line);
            }
        }
    }
    let parts: BTreeSet<&str> = chart.nodes.iter().filter(|(_, node)| node.label.split(',').all(|name| own.contains(name.trim()))).map(|(id, _)| id.as_str()).collect();
    let found = foundations(&chart.arrows, &parts);
    let label = |id: &str| chart.nodes.get(id).map_or("", |node| node.label.as_str());
    let under = |line: usize| subsections.iter().rev().find(|sub| sub.line < line);
    for (id, with) in &found {
        let name = label(id);
        let Some(own_section) = subsections.iter().find(|sub| sub.title == name) else {
            report.error(file, section.line, RULE, format!("{name} has arrows with {with} of the {} other parts, more than {FOUNDATION} and a third of them: a foundation part, its arrows in a diagram of its own, `### {name}` under `## Flows`", parts.len() - 1));
            continue;
        };
        for (line, sender, receiver) in chart.arrows.iter().filter(|(_, sender, receiver)| id == sender || id == receiver) {
            let place = under(*line);
            let other = label(if receiver == id { sender } else { receiver });
            let right = place.is_some_and(|place| place.line == own_section.line || other == place.title);
            if !right {
                report.error(file, *line, RULE, format!("the arrow {sender} to {receiver} is of the foundation part {name}: in its diagram, `### {name}`, alone"));
            }
        }
    }
    for sub in subsections {
        let Some(id) = found.keys().find(|id| label(id) == sub.title) else {
            report.error(file, sub.line, RULE, format!("`### {}` is no foundation part: only a part with arrows to more than {FOUNDATION} other parts, and to more than a third of them, has a diagram of its own", sub.title));
            continue;
        };
        for (line, sender, receiver) in chart.arrows.iter().filter(|(_, sender, receiver)| id != sender && id != receiver) {
            if under(*line).is_some_and(|place| place.line == sub.line) {
                report.error(file, *line, RULE, format!("the arrow {sender} to {receiver} is not of {}: in the main diagram", sub.title));
            }
        }
    }
}
