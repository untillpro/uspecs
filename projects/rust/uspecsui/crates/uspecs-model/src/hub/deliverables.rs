//! The deliverables of a hub, and what its products say of them, `deliverables.md`.

use std::collections::{BTreeMap, BTreeSet};

use super::flows::{flowchart, label_items, MAX_LABEL_ITEMS};
use super::*;

const BULLETS: [&str; 5] = ["kind", "delivered", "built_from", "built_by", "builds"];
const REQUIRED: [&str; 3] = ["kind", "delivered", "built_from"];
/// `DeliverableKind` of the format, by their names.
const KINDS: [&str; 8] = ["cli", "desktop_app", "library", "mobile_app", "other", "plugin", "server_app", "web_app"];
/// The classes of the nodes of a flow of a product, the layers of ArchiMate.
const CLASSES: [&str; 4] = ["application", "business", "external", "technology"];
const TITLE: &str = "Deliverables";
const OVERVIEW: &str = "Overview";
const LIBRARY: &str = "library";
const RULE: &str = "Deliverable-BR-1";

pattern!(LISTED, r"^- \[([^\]]+)\]\(([^)\s]+)\): \S");
pattern!(CHANNELS, r";\s*channels:\s*(.+)$");

pub(super) struct Deliverable {
    pub(super) file: PathBuf,
    pub(super) page: Page,
    id: String,
    kind: String,
    /// The projects of `built_from` and `built_by`, as they are linked, each with its line.
    projects: Vec<(String, usize)>,
}

pub(super) fn read(report: &mut Report, file: &Path) -> Deliverable {
    let mut found = Deliverable { file: file.to_path_buf(), page: Page::read(file), id: stem_of(file), kind: String::new(), projects: Vec::new() };
    let id = found.id.clone();
    if !KEBAB.is_match(&id) {
        report.error(file, 1, RULE, format!("the ID of a deliverable is in kebab-case, e.g. `order-server`: {id}"));
    }
    let title = found.page.title().cloned();
    if title.as_ref().is_none_or(|title| title.title != id) {
        report.error(file, 1, RULE, format!("its title is its ID, `# {id}`"));
    }
    let Some(title) = title else { return found };
    let lines = &found.page.doc.lines;
    let (description, mut index) = md::first_paragraph(lines, title.start, title.end);
    if description.is_empty() {
        report.error(file, title.line, RULE, "its description follows its title: what it is for");
    }
    while index < title.end && lines[index].trim().is_empty() {
        index += 1;
    }
    let mut bullets: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut after = index;
    if index < title.end && lines[index].starts_with("- ") {
        let (listed, end) = md::parse_bullets(lines, index, title.end);
        after = end;
        for bullet in listed {
            match FIELD.captures(&bullet.text).filter(|caps| BULLETS.contains(&&caps[1])) {
                Some(caps) => {
                    bullets.insert(caps[1].to_string(), (bullet.line, caps[2].trim().to_string()));
                }
                None => report.error(file, bullet.line, RULE, format!("a bullet of a deliverable is one of {}: {}", list(BULLETS), bullet.text)),
            }
        }
    }
    for name in REQUIRED.into_iter().filter(|name| !bullets.contains_key(*name)) {
        report.error(file, title.line, RULE, format!("no `- {name}:`"));
    }
    if lines[after..].iter().any(|line| !line.trim().is_empty()) || found.page.doc.sections.len() > 1 {
        report.error(file, after + 1, RULE, "a deliverable has its description and its bullets alone");
    }
    if let Some((line, kind)) = bullets.remove("kind") {
        if !KINDS.contains(&kind.as_str()) {
            report.error(file, line, RULE, format!("`kind` is one of {}: {kind}", list(KINDS)));
        }
        found.kind = kind;
    }
    if let Some((line, value)) = bullets.remove("built_from") {
        for part in value.split(',').map(str::trim) {
            match LINK.captures(part) {
                Some(link) => found.projects.push((link[2].to_string(), line)),
                None => report.error(file, line, RULE, format!("each project of `built_from` is linked to its file: {part}")),
            }
        }
    }
    if let Some((line, value)) = bullets.remove("built_by") {
        match LINK.captures(&value) {
            Some(link) => found.projects.push((link[2].to_string(), line)),
            None => report.error(file, line, RULE, format!("`built_by` is one project, linked to its file: {value}")),
        }
    }
    found
}

impl Deliverable {
    /// Each project of `built_from` and `built_by` is a project of the hub.
    pub(super) fn check(&self, report: &mut Report, projects: &HashSet<PathBuf>) {
        for (target, line) in &self.projects {
            if !projects.contains(&target_of(&self.file, target)) {
                report.error(&self.file, *line, RULE, format!("{target} names no project of the hub"));
            }
        }
    }
}

/// What the checks of a hub need of a product: its folder, its actors, external systems, and channels, by their IDs, and its files.
pub(super) struct Facts<'a> {
    folder: &'a Path,
    actors: BTreeSet<&'a str>,
    externals: BTreeSet<&'a str>,
    channels: BTreeSet<&'a str>,
    files: &'a [String],
}

impl<'a> Facts<'a> {
    pub(super) fn of(folder: &'a Path, model: &'a Model) -> Facts<'a> {
        let ids = |kinds: &[Kind]| model.items.iter().filter(|item| kinds.contains(&item.kind)).map(|item| item.id.as_str()).collect();
        Facts { folder, actors: ids(&[Kind::Role, Kind::RoleGroup]), externals: ids(&[Kind::ExternalSystem]), channels: ids(&[Kind::Channel]), files: &model.files }
    }

    /// `deliverables.md`: its sections, its deliverables, and the nodes of its flows.
    pub(super) fn check_deliverables(&self, report: &mut Report, deliverables: &[Deliverable]) {
        const RULE: &str = "ProductDeliverables-BR-1";
        let file = &self.folder.join("deliverables.md");
        if !file.is_file() {
            return;
        }
        let page = Page::read(file);
        if page.title().is_none_or(|title| title.title != TITLE) {
            report.error(file, 1, RULE, format!("`deliverables.md` is titled `# {TITLE}`"));
        }
        let sections: Vec<&md::Section> = page.doc.sections.iter().filter(|section| section.level == 2).collect();
        let last = sections.last().filter(|section| section.title == TITLE);
        if last.is_none() || sections[0].title != OVERVIEW {
            report.error(file, 1, RULE, format!("its sections are `## {OVERVIEW}`, then a section per concern with its flows, then `## {TITLE}`"));
        }
        let mut listed: BTreeMap<&str, &Deliverable> = BTreeMap::new();
        if let Some(section) = last {
            let mut provided: BTreeSet<String> = BTreeSet::new();
            for (number, text) in page.bullets(section) {
                let line = format!("- {text}");
                let link = LISTED.captures(&line).map(|link| target_of(file, &link[2]));
                match link.and_then(|target| deliverables.iter().find(|one| one.file == target)) {
                    Some(one) => {
                        listed.insert(&one.id, one);
                    }
                    None => report.error(file, number, RULE, format!("a line of `## {TITLE}` is a deliverable of the hub, its ID linked to its file, then a colon and what it does for the product: {line}")),
                }
                // The channels of the product that it provides, after `; channels:`, by their IDs
                let names = CHANNELS.captures(&line).map(|caps| caps[1].to_string()).unwrap_or_default();
                for channel in names.split(',').filter(|name| !name.trim().is_empty()).map(|name| name.trim().trim_matches('`').to_string()) {
                    if !self.channels.contains(channel.as_str()) {
                        report.error(file, number, "ProductDeliverables-BR-3", format!("`{channel}` is no channel of the product"));
                    }
                    provided.insert(channel);
                }
            }
            for channel in self.channels.iter().filter(|channel| !provided.contains(**channel)) {
                report.error(file, section.line, "ProductDeliverables-BR-3", format!("the channel {channel} is provided by no deliverable: name it in `; channels:` of the line of the deliverable that provides it"));
            }
        }
        let mut named: BTreeSet<String> = BTreeSet::new();
        for section in sections.iter().skip(1).take(sections.len().saturating_sub(2)) {
            let chart = flowchart(&page.doc.lines, section.start, section.end);
            for (line, label) in chart.labels.iter().filter(|(_, label)| label_items(label) > MAX_LABEL_ITEMS) {
                report.error(file, *line, RULE, format!("a label of an edge names {MAX_LABEL_ITEMS} items at most, then `...`: {label}"));
            }
            for (id, node) in &chart.nodes {
                let (label, class) = (node.label.as_str(), node.class.as_deref());
                if let Some(class) = class.filter(|class| !CLASSES.contains(class)) {
                    report.error(file, section.line, RULE, format!("the node {id} has the class {class}; the classes: {}", list(CLASSES)));
                }
                if class == Some("technology") {
                    continue;
                }
                named.insert(label.to_string());
                let one = listed.get(label);
                if one.is_none() && !self.actors.contains(label) && !self.externals.contains(label) {
                    report.error(file, section.line, RULE, format!("the node {id}, `{label}`, is no deliverable of `## {TITLE}`, and no actor or external system of the product; or mark it `:::technology`"));
                } else if one.is_some_and(|one| one.kind == LIBRARY) {
                    report.error(file, section.line, RULE, format!("{label} is a library, which no flow reaches at run time"));
                }
            }
        }
        for (name, _) in listed.iter().filter(|(name, one)| one.kind != LIBRARY && !named.contains(**name)) {
            report.error(file, 1, RULE, format!("{name} is a deliverable of the product, and a node of no diagram"));
        }
    }

    /// No file of a product but `deliverables.md` links it, a deliverable, or a project.
    pub(super) fn check_links(&self, report: &mut Report, levels: &[PathBuf]) {
        let own = self.folder.join("deliverables.md");
        let files: Vec<PathBuf> = self.files.iter().filter(|file| file.ends_with(".md") && !file.starts_with("../")).map(|file| self.folder.join(file)).collect();
        let found: Vec<(PathBuf, usize, String)> = files
            .par_iter()
            .flat_map_iter(|file| {
                let doc = Page::read(file).doc;
                // The quote of an open question may link any item of the hub, as it goes once the question is decided
                let quoting = crate::question::quote_lines(&doc.lines);
                let own = &own;
                doc.links.into_iter().filter(move |(_, line)| !quoting.contains(line)).filter_map(move |(target, line)| {
                    let resolved = target_of(file, &target);
                    let higher = !is_outside(&target) && (resolved == *own || levels.iter().any(|level| resolved.starts_with(level)));
                    higher.then(|| (file.clone(), line, target))
                })
            })
            .collect();
        for (file, line, target) in found {
            report.error(&file, line, "ProductDeliverables-BR-2", format!("{target}: the PRD links no deliverable, no project, and not `deliverables.md`"));
        }
    }
}
