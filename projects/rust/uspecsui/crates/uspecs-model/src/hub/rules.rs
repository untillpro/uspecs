//! The Library of a hub: its rule sets, which products and projects take by name, and the own rule sets of a product or a project.

use std::collections::BTreeMap;

use super::*;

/// The kinds of rule set: the folder of the Library that holds them, the prefix of their IDs, and the title of their index.
const KINDS: [(&str, &str, &str); 3] = [
    ("product-spec-rules", "PSR", "Product specification rule set"),
    ("project-spec-rules", "PJSR", "Project specification rule set"),
    ("code-rules", "CR", "Code rule set"),
];
/// The fields of a product or a project that name the rule sets of a kind it takes.
const REFERENCES: [(&str, &str); 3] = [("product_spec_rule_sets", "product-spec-rules"), ("project_spec_rule_sets", "project-spec-rules"), ("code_rule_sets", "code-rules")];
/// What the Library holds, the kinds of rule set, the design systems, and the origins, by their names.
const FOLDERS: [&str; 5] = ["code-rules", "design-systems", "origins", "product-spec-rules", "project-spec-rules"];
const BULLETS: [&str; 4] = ["status", "when", "violation", "fix"];
const STATUSES: [&str; 4] = ["proposed", "approved", "deferred", "rejected"];
/// A `when` that names no work, so that an agent could not pick the rule by it.
const VAGUE: [&str; 5] = ["always", "any change", "every change", "anything", "all"];
const HEADERS: [&str; 5] = ["ID", "Name", "Status", "When", "File"];
/// The rule set of a kind that holds for every product or project of its kind, with nothing named.
const DEFAULT: &str = "default";
const SECTION: &str = "Rules";
const SET_RULE: &str = "RuleSet-BR-1";
const LIBRARY_RULE: &str = "LibrarySpecification-BR-1";

pattern!(HEADING, r"^([A-Z]+)-([1-9][0-9]*): (\S.*)$");
pattern!(REFERENCE, r"^- ([a-z_]+): (.+)$");

struct Rule {
    id: String,
    number: u64,
    name: String,
    file: PathBuf,
    line: usize,
    fields: BTreeMap<String, String>,
}

impl Rule {
    fn field(&self, name: &str) -> &str {
        self.fields.get(name).map_or("", String::as_str)
    }
}

/// A folder of rules of one kind: a rule set of the Library, named by its folder, or the own one of a product or a project, named by it.
pub(super) struct RuleSet {
    kind: &'static str,
    prefix: &'static str,
    title: String,
    name: String,
    folder: PathBuf,
    rules: Vec<Rule>,
}

impl RuleSet {
    /// A rule set from its folder: its index, and a file per topic, each rule a `###` heading under its `## Rules`.
    fn read(report: &mut Report, folder: &Path, kind: &str, name: &str) -> RuleSet {
        let (kind, prefix, title) = KINDS.into_iter().find(|(folder, _, _)| *folder == kind).unwrap_or(KINDS[0]);
        let mut set = RuleSet { kind, prefix, title: format!("{title}: {name}"), name: name.to_string(), folder: folder.to_path_buf(), rules: Vec::new() };
        let index = report.index(folder);
        if !index.is_file() {
            report.error(folder, 1, SET_RULE, format!("a rule set has its index, `{}`, titled `# {}`", report.index, set.title));
        } else {
            let page = Page::read(&index);
            match page.title().filter(|title| title.title == set.title) {
                None => report.error(&index, 1, SET_RULE, format!("the index of a rule set is titled `# {}`", set.title)),
                Some(title) if md::first_paragraph(&page.doc.lines, title.start, title.end).0.is_empty() => {
                    report.error(&index, title.line, SET_RULE, "its description follows its title: what the rules of the rule set are about");
                }
                Some(_) => {}
            }
        }
        for path in entries(folder) {
            let file = name_of(&path);
            if file == report.index || file.starts_with('.') {
                continue;
            }
            if path.is_dir() || !is_markdown(&path) || !KEBAB.is_match(&stem_of(&path)) {
                report.error(&path, 1, SET_RULE, "a rule set holds its index and a file per topic, `<topic>.md` in kebab-case, alone");
                continue;
            }
            for rule in set.read_topic(report, &path) {
                match set.rules.iter().find(|known| known.id == rule.id) {
                    Some(known) => {
                        let first = format!("{}:{}", report.rel(&known.file), known.line);
                        let message = format!("{} twice in the rule set {name}, at {first}; reserve its number by `uspecs.py reserve <rule set> {prefix}`", rule.id);
                        report.error(&path, rule.line, "AgentRule-BR-1", message);
                    }
                    None => set.rules.push(rule),
                }
            }
        }
        set.rules.sort_by_key(|rule| rule.number);
        set
    }

    /// The rules of a file of the rule set: after its title and what its topic is, `## Rules`, then a `### <PREFIX>-n: <statement>` each.
    fn read_topic(&self, report: &mut Report, path: &Path) -> Vec<Rule> {
        let page = Page::read(path);
        if page.title().is_none_or(|title| title.title.is_empty()) {
            report.error(path, 1, SET_RULE, "a file of a rule set starts with its title, `# <topic>`");
        }
        let mut rules = Vec::new();
        let mut under = false;
        for section in page.doc.sections.iter().skip(1) {
            if section.level == 2 {
                if section.title == SECTION && !under {
                    under = true;
                } else {
                    report.error(path, section.line, SET_RULE, format!("a file of a rule set has one `##` section, `## {SECTION}`, which holds its rules: {}", section.title));
                }
            }
            if section.level != 3 {
                continue;
            }
            if !under {
                report.error(path, section.line, SET_RULE, format!("the rules of a file of a rule set are under `## {SECTION}`; run `{FIX_COMMAND}`: {}", section.title));
            }
            rules.extend(self.read_rule(report, &page, section));
        }
        if rules.is_empty() {
            report.error(path, 1, SET_RULE, format!("a file of a rule set holds one rule at least, under `## {SECTION}`, `### {}-1: <statement>`", self.prefix));
        }
        rules
    }

    fn read_rule(&self, report: &mut Report, page: &Page, section: &md::Section) -> Option<Rule> {
        const RULE: &str = "AgentRule-BR-1";
        let (path, lines) = (&page.path, &page.doc.lines);
        let Some(caps) = HEADING.captures(&section.title).filter(|caps| &caps[1] == self.prefix) else {
            report.error(path, section.line, RULE, format!("a rule of {} is `### {}-<n>: <statement>`: {}", self.title.to_lowercase(), self.prefix, section.title));
            return None;
        };
        let id = format!("{}-{}", &caps[1], &caps[2]);
        let mut rule = Rule { id: id.clone(), number: caps[2].parse().unwrap_or(u64::MAX), name: caps[3].to_string(), file: path.clone(), line: section.line, fields: BTreeMap::new() };
        let is_bullet = |line: &String| line.strip_prefix("- ").is_some_and(|text| FIELD.is_match(text));
        let Some(at) = (section.start..section.end).find(|&index| is_bullet(&lines[index])) else {
            report.error(path, section.line, RULE, format!("{id} has its bullets {}, in that order", list(BULLETS)));
            return Some(rule);
        };
        let (bullets, after) = md::parse_bullets(lines, at, section.end);
        let mut order: Vec<String> = Vec::new();
        for bullet in bullets {
            match FIELD.captures(&bullet.text).filter(|caps| BULLETS.contains(&&caps[1]) && !rule.fields.contains_key(&caps[1])) {
                Some(caps) => {
                    rule.fields.insert(caps[1].to_string(), caps[2].trim().to_string());
                    order.push(caps[1].to_string());
                }
                None => report.error(path, bullet.line, RULE, format!("a bullet of {id} is one of {}, each once: {}", list(BULLETS), bullet.text)),
            }
        }
        let missing: Vec<&str> = BULLETS.into_iter().filter(|name| rule.field(name).is_empty()).collect();
        if !missing.is_empty() {
            report.error(path, section.line, RULE, format!("{id} has no {}", list(missing)));
        } else if order != BULLETS {
            report.error(path, section.line, RULE, format!("the bullets of {id} are {}, in that order", list(BULLETS)));
        }
        let (status, when) = (rule.field("status"), rule.field("when"));
        if !status.is_empty() && !STATUSES.contains(&status) {
            report.error(path, section.line, RULE, format!("the status of {id} is one of {}: {status}", list(STATUSES)));
        }
        if VAGUE.contains(&when.to_lowercase().trim_end_matches('.')) {
            report.error(path, section.line, "AgentRule-BR-2", format!("the `when` of {id} names the work that makes it matter, e.g. `adding a call of the backend`: {when}"));
        }
        if lines[after..section.end].iter().any(|line| !line.trim().is_empty()) {
            report.error(path, section.line, RULE, format!("{id} ends with its bullets; its explanation goes before them"));
        }
        Some(rule)
    }

    /// The table of the rules that `uspecs.py fix` writes in the index, a row per rule.
    fn table(&self) -> Vec<String> {
        let mut rows: Vec<Vec<String>> = vec![HEADERS.map(str::to_string).to_vec()];
        rows.extend(self.rules.iter().map(|rule| {
            let file = name_of(&rule.file);
            [rule.id.clone(), rule.name.clone(), rule.field("status").to_string(), rule.field("when").to_string(), format!("[{file}]({file})")].map(|cell| cell.replace('|', "\\|")).to_vec()
        }));
        let widths: Vec<usize> = (0..HEADERS.len()).map(|column| rows.iter().map(|row| row[column].chars().count()).max().unwrap_or(0)).collect();
        let line = |cells: Vec<String>| format!("| {} |", cells.join(" | "));
        let padded = |row: &Vec<String>| line(row.iter().zip(&widths).map(|(cell, &width)| format!("{cell}{}", " ".repeat(width - cell.chars().count()))).collect());
        let mut found: Vec<String> = rows.iter().map(padded).collect();
        found.insert(1, line(widths.iter().map(|&width| "-".repeat(width)).collect()));
        found
    }

    pub(super) fn check_index(&self, report: &mut Report) {
        let index = report.index(&self.folder);
        let Ok(text) = fs::read_to_string(&index) else { return };
        let mut lines = text.lines();
        let there = lines.any(|line| line.trim() == format!("## {SECTION}"));
        if !there || !lines.filter(|line| !line.trim().is_empty()).eq(self.table()) {
            report.error(&index, 1, SET_RULE, format!("`## {SECTION}` of the index is not up to date, the last section, a row per rule; run `{FIX_COMMAND}`"));
        }
    }
}

/// The Library of a hub, from its folder.
pub(super) struct Library {
    pub(super) folder: PathBuf,
    pub(super) rule_sets: Vec<RuleSet>,
}

impl Library {
    pub(super) fn load(report: &mut Report, folder: &Path) -> Library {
        let mut library = Library { folder: folder.to_path_buf(), rule_sets: Vec::new() };
        let index = report.index(folder);
        if !index.is_file() {
            report.error(folder, 1, LIBRARY_RULE, format!("the Library has its index, `{}`, titled `# Library`", report.index));
        } else {
            let page = Page::read(&index);
            match page.title().filter(|title| title.title == "Library") {
                None => report.error(&index, 1, LIBRARY_RULE, "the index of the Library is titled `# Library`"),
                Some(title) if md::first_paragraph(&page.doc.lines, title.start, title.end).0.is_empty() => {
                    report.error(&index, title.line, LIBRARY_RULE, "its description follows its title: what the products and the projects of the hub share");
                }
                Some(_) => {}
            }
        }
        for path in entries(folder) {
            let name = name_of(&path);
            if name.starts_with('.') || name == report.index {
                continue;
            }
            if !FOLDERS.contains(&name.as_str()) || !path.is_dir() {
                report.error(&path, 1, LIBRARY_RULE, format!("the Library holds `{}` and the folders {} alone", report.index, list(FOLDERS.map(|name| format!("`{name}/`")))));
                continue;
            }
            if !KINDS.iter().any(|(kind, _, _)| *kind == name) {
                continue;
            }
            for inner in entries(&path) {
                let set = name_of(&inner);
                if inner.is_dir() && KEBAB.is_match(&set) {
                    library.rule_sets.push(RuleSet::read(report, &inner, &name, &set));
                } else {
                    report.error(&inner, 1, LIBRARY_RULE, format!("`{name}/` holds a folder per rule set, named in kebab-case"));
                }
            }
        }
        library
    }
}

/// A product or a project that takes rule sets of the Library, with its own rule sets.
pub(super) struct Taker {
    file: PathBuf,
    of_product: bool,
    /// The rule sets that it names, each with its kind and its line.
    references: Vec<(&'static str, String, usize)>,
    pub(super) own: Vec<RuleSet>,
}

impl Taker {
    pub(super) fn read(report: &mut Report, name: &str, file: &Path, folder: &Path, of_product: bool) -> Taker {
        const RULE: &str = "LibrarySpecification-BR-2";
        let mut taker = Taker { file: file.to_path_buf(), of_product, references: Vec::new(), own: Vec::new() };
        for (at, line) in Page::read(file).doc.lines.iter().enumerate() {
            let Some(caps) = REFERENCE.captures(line) else { continue };
            let Some((field, kind)) = REFERENCES.into_iter().find(|(field, _)| *field == &caps[1]) else { continue };
            if (kind == "product-spec-rules") != of_product {
                report.error(file, at + 1, RULE, format!("`{field}` is a field of a {}", if of_product { "project" } else { "product" }));
                continue;
            }
            let names: Vec<&str> = caps[2].split(',').map(str::trim).collect();
            if !names.iter().all(|name| KEBAB.is_match(name)) {
                report.error(file, at + 1, RULE, format!("`{field}` names the rule sets it takes, separated by commas, e.g. `security, go`: {}", &caps[2]));
                continue;
            }
            taker.references.extend(names.into_iter().map(|name| (kind, name.to_string(), at + 1)));
        }
        let own: &[(&str, &str)] = if of_product { &[("spec-rules", "product-spec-rules")] } else { &[("spec-rules", "project-spec-rules"), ("code-rules", "code-rules")] };
        for (sub, kind) in own {
            let path = folder.join(sub);
            if path.is_dir() {
                taker.own.push(RuleSet::read(report, &path, kind, name));
            }
        }
        taker
    }

    /// Each reference names a rule set of its kind in the Library, never `default`.
    pub(super) fn check(&self, report: &mut Report, library: Option<&Library>) {
        for (kind, name, line) in &self.references {
            if name == DEFAULT {
                let every = if self.of_product { "product" } else { "project" };
                report.error(&self.file, *line, "LibrarySpecification-BR-4", format!("`{DEFAULT}` of `{kind}/` holds for every {every} without being named; remove it from this list"));
            } else if !library.is_some_and(|library| library.rule_sets.iter().any(|set| set.kind == *kind && set.name == *name)) {
                let of = if library.is_some() { format!("`{kind}/` of the Library") } else { "the Library, and the hub has none; add `library:` to hub.yml".to_string() };
                report.error(&self.file, *line, "LibrarySpecification-BR-2", format!("`{name}` names no rule set of {of}"));
            }
        }
    }
}
