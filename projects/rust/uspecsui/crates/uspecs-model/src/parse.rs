//! One file of a specification read into its items, as the loader of `uspecs.py` reads it. Each file is read on its own, so
//! that the files are read in parallel; the indexes of `parent` and `path` of its items count within the file.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::md::{self, Bullet, Doc, Section, FIELD_LINE, FIELD_TEXT, INLINE_LINK, TRAILING_LINKS};
use crate::model::{version_key, Container, Drawing, Field, Item, Kind, Outcome, Part, Product, Term, SPECSHUB};

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

static STEP: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d+)\. (.*)$"));
static SUB_BULLET: LazyLock<Regex> = LazyLock::new(|| re(r"^\s+- (.*)$"));
static REFERENCE_STEP: LazyLock<Regex> = LazyLock::new(|| re(r"^\[(UC-[^\]]+)\] (.+)$"));
static EXTENSION: LazyLock<Regex> = LazyLock::new(|| re(r"^((?:\d+|\*)(?:[a-z]\d+)*[a-z])\. (.+)$"));
static OUTCOMES: LazyLock<Regex> = LazyLock::new(|| re(r"^outcomes:(?: (.*))?$"));
// One outcome: `new` or `deleted`, if it creates or deletes, a link to an Entity, then its field after a dot, or two or more in
// parentheses after a dot, then its state in backticks
const OUTCOME_PATTERN: &str =
    r"(?:(new|deleted) )?\[`([^`\]]+)`\](?:\.([a-z][a-z0-9_]*)|\.\(([a-z][a-z0-9_]*(?:, [a-z][a-z0-9_]*)+)\))?(?: `([A-Za-z][A-Za-z0-9]*)`)?";
static OUTCOME: LazyLock<Regex> = LazyLock::new(|| re(OUTCOME_PATTERN));
static OUTCOME_LIST: LazyLock<Regex> = LazyLock::new(|| re(&format!("^{OUTCOME_PATTERN}(?:, {OUTCOME_PATTERN})*$")));
static UPSTREAM_CHILD: LazyLock<Regex> = LazyLock::new(|| re(r"^\[([^\]]+)\]$"));
static ACTOR: LazyLock<Regex> = LazyLock::new(|| re(r"^\[`([^`]+)`\] "));
static SCENARIO: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:Scenario|Scenario Outline|Example):\s*(.*)"));
static EXTERNAL: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:[a-z]+:|#)"));
// A part of an interaction context: its component, then what it does, its steps, and what it shows
static PART: LazyLock<Regex> = LazyLock::new(|| re(r"^\[`([^`\]]+)`\]: (.+)$"));
static TRAILING_STEPS: LazyLock<Regex> = LazyLock::new(|| re(r"^(.*?), (\[[^\]`]+\](?:, \[[^\]`]+\])*)$"));
// The header of a group of a folder of items in its README.md, `Name: description` (Group-BR-2), and what its path leaves out of its name
static GROUP_HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"^(\S.*?): (\S.*)$"));
static NOT_KEBAB: LazyLock<Regex> = LazyLock::new(|| re(r"[^a-z0-9]+"));

const DECIDED: [&str; 4] = ["approved", "proposed", "deferred", "rejected"];
/// The deepest level of the header of a group (Group-BR-1)
const GROUP_LEVELS: usize = 4;
/// The sections of a README.md that the checker writes, `## Contents`, `## Items`, `## Ungrouped`, and a section per kind, as it wrote
/// them before 0.16, then as it wrote them before that, in lowercase; any other `##` of a folder of items is a group, `## Architecture`
/// and `## UI and UX` too since 0.17, which has no constraints.
const GENERATED: [&str; 31] = [
    "Contents", "Items", "Ungrouped", "Goals", "Non-goals", "Stakeholders", "Specs", "Roles", "Role groups", "Systems", "Rules", "Requirements", "Access rules",
    "Knowledge", "Reviews", "Shell", "Interaction contexts", "contents", "items", "goals", "nongoals", "stakeholders", "specs", "roles", "systems", "rules",
    "requirements", "knowledge", "architecture", "ui_ux", "reviews",
];

/// What a file is in the format, which tells how to read it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Role {
    /// The `README.md` at the root, which holds the Product.
    Product,
    /// The `README.md` of a folder, which indexes its items.
    Index,
    /// The `README.md` of a folder of items, a Grouped, which indexes its items and groups them, and whether the folder has subfolders.
    Grouped { subfolders: bool },
    /// `glossary.md`, beside the root `README.md`: the terms that the model does not define.
    Glossary,
    /// The file of an item of a known kind.
    Item { kind: Kind, container: Container },
    /// The file of an origin or an actor, whose `- type:` tells its kind (BR-24).
    Typed { kind: Kind, types: &'static [Kind] },
    UseCase { context: Option<String> },
    /// The `README.md` of a context, which holds the Context.
    Context { name: String },
    /// A `.feature` file of Scenarios.
    Feature { product_level: bool, context: Option<String> },
}

pub(crate) struct Parsed {
    /// Its Markdown, none for a `.feature` file.
    pub doc: Option<Doc>,
    pub items: Vec<Item>,
    pub product: Option<Product>,
    /// Its problems: the line, the rule, and the message.
    pub problems: Vec<(usize, &'static str, String)>,
    /// Whether its labels are links of its items; those of an index only list what is in its folder.
    pub links_count: bool,
    /// The index of a folder: its title, and its text before its first `##`.
    pub index: Option<(String, Vec<String>)>,
    /// The groups of the index of a folder of items, as it writes them.
    pub groups: Vec<Placed>,
    /// The name of the Feature of a `.feature` file, from its `Feature:` line, empty when it has none.
    pub feature: Option<String>,
    /// The terms of the glossary, for `glossary.md`.
    pub terms: Option<Vec<Term>>,
}

impl Parsed {
    fn empty(problems: Vec<(usize, &'static str, String)>) -> Parsed {
        Parsed { doc: None, items: Vec::new(), product: None, problems, links_count: false, index: None, groups: Vec::new(), feature: None, terms: None }
    }
}

/// A group of the index of a folder of items as its README.md writes it: its name, what it holds, its own path, its name in lowercase
/// kebab-case, the line of its header, the lines of its section that are no rows, its rows, and the groups within it; the build finds the
/// items its rows name, once it has them all.
#[derive(Clone, Debug)]
pub(crate) struct Placed {
    pub name: String,
    pub description: String,
    pub path: String,
    pub line: usize,
    pub text: Vec<String>,
    pub rows: Vec<Row>,
    pub groups: Vec<Placed>,
}

/// A row of the table of a group: its line, its first cell, and what the cell names, an ID, a qualified ID, or the name of a `.feature`
/// file, if anything.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub line: usize,
    pub cell: String,
    pub key: Option<String>,
}

pub(crate) fn parse(path: &Path, role: &Role) -> Parsed {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return Parsed::empty(vec![(0, "BR-12", format!("cannot be read: {error}"))]),
    };
    if let Role::Feature { product_level, context } = role {
        return feature(&text, *product_level, context);
    }
    let doc = md::parse_doc(&text);
    let stem = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
    let mut file = File { doc: &doc, stem, items: Vec::new(), product: None, problems: Vec::new() };
    // Only the root README.md has frontmatter, which names the version of the format (BR-29)
    let front = md::frontmatter(&doc.lines).filter(|front| !front.is_empty());
    if front.is_some() && *role != Role::Product {
        file.problem(1, "BR-29", "only the root README.md has frontmatter");
    }
    let mut groups = Vec::new();
    let mut terms = None;
    match role {
        Role::Product => file.product(front.as_deref()),
        Role::Index | Role::Feature { .. } => {}
        Role::Grouped { subfolders } => groups = file.groups(*subfolders),
        Role::Glossary => terms = Some(glossary_terms(&doc)),
        Role::Item { kind, container } => file.item_file(*kind, container.clone(), None),
        Role::Typed { kind, types } => file.item_file(*kind, Container::None, Some(*types)),
        Role::UseCase { context } => file.use_case(context.as_deref()),
        Role::Context { name } => file.context(name),
    }
    let folder = path.parent().unwrap_or(Path::new("."));
    for (target, line) in &doc.links {
        let target_file = target.split('#').next().unwrap_or_default();
        if !EXTERNAL.is_match(target) && !folder.join(target_file).exists() {
            file.problems.push((*line, "BR-9", format!("the link to {target} names no file")));
        }
    }
    let File { items, product, problems, .. } = file;
    let links_count = !matches!(role, Role::Index | Role::Grouped { .. } | Role::Glossary | Role::Product);
    let index = if matches!(role, Role::Index | Role::Grouped { .. }) { index_text(&doc) } else { None };
    Parsed { doc: Some(doc), items, product, problems, links_count, index, groups, feature: None, terms }
}

/// The terms of the glossary, a `###` each under the `##` of its section, with the lines of its entry; they are no items (Glossary-BR-1).
fn glossary_terms(doc: &Doc) -> Vec<Term> {
    let mut section: Option<String> = None;
    let mut terms = Vec::new();
    for heading in doc.sections.iter().skip(1) {
        if heading.level == 2 {
            section = Some(heading.title.clone());
        } else if heading.level == 3 {
            let entry = doc.lines[heading.start..heading.end].to_vec();
            let todos = md::todo_texts(&entry);
            terms.push(Term { name: heading.title.clone(), section: section.clone(), line: heading.line, anchor: heading.anchor.clone(), entry, todos });
        }
    }
    terms
}

/// The path of a group, its name in lowercase kebab-case, e.g. `pos` for `## POS: …`, as uspecsui addresses it (Group-BR-3).
fn group_path(title: &str) -> String {
    let name = GROUP_HEADING.captures(title).map_or(title, |caps| caps.get(1).expect("group 1").as_str());
    NOT_KEBAB.replace_all(&name.to_lowercase(), "-").trim_matches('-').to_string()
}

/// The first cell of a row of a Markdown table, with the escaped `|` in it unescaped.
fn first_cell(line: &str) -> String {
    let row = line.trim().trim_matches('|');
    let mut end = row.len();
    let mut previous = None;
    for (at, char) in row.char_indices() {
        if char == '|' && previous != Some('\\') {
            end = at;
            break;
        }
        previous = Some(char);
    }
    row[..end].trim().replace("\\|", "|")
}

/// What the first cell of a row names: the file name of the target of a link, e.g. `UC-TAB-2.feature`, or a label, e.g. `BR-3` for
/// `[BR-3]`, or `POS` for ``[`POS`]``.
fn row_key(cell: &str) -> Option<String> {
    if let Some(link) = INLINE_LINK.captures(cell) {
        return Some(link[2].rsplit('/').next().unwrap_or_default().to_string());
    }
    md::labels(cell).first().map(|label| label.trim_matches('`').to_string())
}

/// The title of an index, and its text before its first `##`: the sentence that says what it holds, and the body after it, if any.
fn index_text(doc: &Doc) -> Option<(String, Vec<String>)> {
    let title = doc.sections.first().filter(|section| section.level == 1)?;
    let end = doc.sections.get(1).map_or(doc.lines.len(), |next| next.line - 1);
    let mut text: Vec<String> = doc.lines[title.line.min(end)..end].to_vec();
    while text.first().is_some_and(|line| line.trim().is_empty()) {
        text.remove(0);
    }
    while text.last().is_some_and(|line| line.trim().is_empty()) {
        text.pop();
    }
    Some((title.title.clone(), text))
}

struct File<'a> {
    doc: &'a Doc,
    stem: String,
    items: Vec<Item>,
    product: Option<Product>,
    problems: Vec<(usize, &'static str, String)>,
}

impl File<'_> {
    fn lines(&self) -> &[String] {
        &self.doc.lines
    }

    fn problem(&mut self, line: usize, rule: &'static str, message: impl Into<String>) {
        self.problems.push((line, rule, message.into()));
    }

    fn check_title(&mut self) -> Option<Section> {
        let sections = &self.doc.sections;
        if sections.first().is_none_or(|first| first.level != 1) {
            self.problem(1, "BR-14", "a file starts with its `#` title");
            return None;
        }
        let extra: Vec<usize> = sections[1..].iter().filter(|section| section.level == 1).map(|section| section.line).collect();
        for line in extra {
            self.problem(line, "BR-14", "a file has one `#` title");
        }
        Some(self.doc.sections[0].clone())
    }

    /// The ID and the name of the title of an item: `<ID>: <name>`, or the ID alone.
    fn split_title(&mut self, section: &Section) -> (String, Option<String>) {
        let (id, name) = match section.title.split_once(": ") {
            Some((id, name)) => (id.to_string(), Some(name.trim().to_string()).filter(|name| !name.is_empty())),
            None => (section.title.clone(), None),
        };
        if id.contains(' ') {
            self.problem(section.line, "SpecificationItem-BR-4", "the title of an item is `<ID>: <name>`, or its ID alone");
        }
        (id, name)
    }

    fn make_item(&mut self, section: &Section, kind: Kind) -> usize {
        let (id, name) = self.split_title(section);
        let mut item = Item::new(kind, id, section.line);
        item.name = name;
        item.anchor = Some(section.anchor.clone());
        item.end = section.end;
        self.read_fields(section, &mut item);
        item.todos = md::todo_texts(&self.lines()[section.line - 1..section.end]);
        self.items.push(item);
        self.items.len() - 1
    }

    /// The description and the fields of an item, and its body, the lines after them up to the end of its section, as `item_head` of
    /// `uspecs.py` ends them.
    fn read_fields(&mut self, section: &Section, item: &mut Item) {
        let (description, bullets, after) = md::item_head(self.lines(), section);
        item.description = description;
        item.body = md::blocks(&self.lines()[after.min(section.end)..section.end]);
        for bullet in bullets {
            let Some(caps) = FIELD_TEXT.captures(&bullet.text) else {
                self.problem(bullet.line, "SpecificationItem-BR-7", "a field is written `- field: value`");
                continue;
            };
            let key = caps[1].to_string();
            let value = caps.get(2).map_or("", |value| value.as_str()).trim().to_string();
            if item.field(&key).is_some() {
                self.problem(bullet.line, "SpecificationItem-BR-7", format!("`{key}` is written twice"));
                continue;
            }
            if key == "upstreams" {
                item.upstreams = upstreams(&value, &bullet);
            }
            item.fields.push(Field { key, value, line: bullet.line, children: bullet.children });
        }
    }

    fn product(&mut self, front: Option<&[(String, String)]>) {
        let Some(title) = self.check_title() else { return };
        let mut item = Item::new(Kind::Context, "", title.line);
        self.read_fields(&title, &mut item);
        // The version of the format that the frontmatter names, against the one this parser reads (BR-29); a newer one is read as far as
        // this parser can
        let specshub = front.and_then(|front| front.iter().rev().find(|(key, _)| key == "specshub")).map(|(_, version)| version.clone());
        match specshub.as_deref().map(|version| (version, version_key(version))) {
            None | Some((_, None)) => self.problem(
                1,
                "BR-29",
                format!("the root README.md starts with frontmatter that names the version of the format it is written in, `specshub: {SPECSHUB}`, between two `---` lines"),
            ),
            Some((version, Some(key))) if Some(key) > version_key(SPECSHUB) => {
                self.problem(2, "BR-29", format!("SpecsHub {version}, and uspecsui reads {SPECSHUB}; update uspecsui to read it"));
            }
            Some(_) => {}
        }
        self.product = Some(Product { title: title.title.clone(), description: item.description, fields: item.fields, file: 0, specshub });
        let extra: Vec<usize> = self.doc.sections[1..].iter().filter(|section| !(section.level == 2 && section.title.eq_ignore_ascii_case("Contents"))).map(|section| section.line).collect();
        for line in extra {
            self.problem(line, "BR-19", "the root README.md holds the Product and its `## Contents`");
        }
    }

    /// The groups of the README.md of a folder of items, a Grouped: every `##` section but those the checker writes, the `###` within
    /// one, and the `####` within a `###`, with the rows placed in them. A group is `Name: description` (Group-BR-2), three levels at most
    /// (Group-BR-1), its path unique among the groups beside it (Group-BR-3); and a folder has groups or subfolders, not both (Grouped-BR-3).
    fn groups(&mut self, subfolders: bool) -> Vec<Placed> {
        let mut groups: Vec<Placed> = Vec::new();
        // The open group of each level, `##` first, by its place among the groups beside it; a section the checker writes closes them all
        let mut open: Vec<usize> = Vec::new();
        for section in self.doc.sections.iter().skip(1).cloned() {
            if section.level == 2 && GENERATED.contains(&section.title.as_str()) {
                open.clear();
                continue;
            }
            if section.level > GROUP_LEVELS {
                let message = "a group is a `##` header of the README.md, a `###` within one, or a `####` within a `###`; no group is deeper";
                self.problem(section.line, "Group-BR-1", message);
                continue;
            }
            let depth = section.level.saturating_sub(2);
            if depth > open.len() {
                let (inner, outer) = ("#".repeat(section.level), "#".repeat(section.level - 1));
                self.problem(section.line, "Group-BR-1", format!("a `{inner}` group is within a `{outer}` group; a section the checker writes holds none"));
                continue;
            }
            let (name, description) = match GROUP_HEADING.captures(&section.title) {
                Some(caps) => (caps[1].to_string(), caps[2].to_string()),
                None => {
                    self.problem(section.line, "Group-BR-2", "the header of a group is its name, `: `, and what it holds, e.g. `## POS: what the product takes from the POS`");
                    (section.title.clone(), String::new())
                }
            };
            let (rows, text) = self.rows(&section);
            let group = Placed { name, description, path: group_path(&section.title), line: section.line, text, rows, groups: Vec::new() };
            open.truncate(depth);
            let siblings: &mut Vec<Placed> = open.iter().fold(&mut groups, |siblings, &at| &mut siblings[at].groups);
            if siblings.iter().any(|other| other.path == group.path) {
                let message = format!("another group within the same group or folder has the path `{}`, its name in kebab-case", group.path);
                self.problem(section.line, "Group-BR-3", message);
            }
            siblings.push(group);
            open.push(siblings.len() - 1);
        }
        if let (true, Some(first)) = (subfolders, groups.first()) {
            let line = first.line;
            self.problem(line, "Grouped-BR-3", "a folder holds groups or subfolders, not both; make the groups subfolders, or the subfolders groups");
        }
        groups
    }

    /// The rows of the table of a group, but its header and the line under it, each with what its first cell names; and the other lines
    /// of its section, such as a paragraph before its table, with no blank line at either end.
    fn rows(&self, section: &Section) -> (Vec<Row>, Vec<String>) {
        let mut rows = Vec::new();
        let mut text: Vec<String> = Vec::new();
        for index in section.start..section.end {
            let line = &self.lines()[index];
            if !line.trim_start().starts_with('|') {
                text.push(line.clone());
                continue;
            }
            let cell = first_cell(line);
            if cell.chars().all(|char| matches!(char, '-' | ':' | ' ')) || cell == "ID" || cell == "Feature" {
                continue;
            }
            let key = row_key(&cell);
            rows.push(Row { line: index + 1, cell, key });
        }
        while text.first().is_some_and(|line| line.trim().is_empty()) {
            text.remove(0);
        }
        while text.last().is_some_and(|line| line.trim().is_empty()) {
            text.pop();
        }
        (rows, text)
    }

    fn item_file(&mut self, kind: Kind, container: Container, types: Option<&[Kind]>) {
        let Some(title) = self.check_title() else { return };
        let index = self.make_item(&title, kind);
        let lines = self.lines().len();
        let item = &mut self.items[index];
        item.anchor = None;
        item.end = lines;
        item.container = container;
        if self.stem != self.items[index].id {
            self.problem(title.line, "BR-13", "the file of an item is named by its ID");
        }
        if let Some(types) = types {
            let said = self.items[index].element_type().map(str::to_string);
            match types.iter().find(|kind| Some(kind.name()) == said.as_deref()) {
                Some(kind) => self.items[index].kind = *kind,
                None => {
                    let names: Vec<&str> = types.iter().map(|kind| kind.name()).collect();
                    let id = self.items[index].id.clone();
                    self.problem(title.line, "BR-24", format!("the file of {id} says its type in `- type:`, one of: {}", names.join(", ")));
                }
            }
        }
        if kind == Kind::Channel && self.items[index].field("kind").is_none() {
            self.problem(title.line, "SpecificationItem-BR-8", "a Channel needs `kind`");
        }
        // The own rules of a ModelElement, under `## Rules`, the entity grants of an AccessRule, under `## Entity grants`, and the channel
        // grants of a Channel, under `## Channel grants`, a `###` item each; the
        // drawing and the parts of an InteractionContext, and its named drawings, a `###` each under `## Drawing`
        let mut in_rules = false;
        let mut in_grants = false;
        let mut in_drawing = false;
        for section in self.doc.sections[1..].iter().cloned() {
            if section.level == 2 {
                in_drawing = kind == Kind::InteractionContext && section.title == "Drawing";
            }
            if kind == Kind::InteractionContext && section.level == 2 && (section.title == "Drawing" || section.title == "Parts") || in_drawing && section.level == 3 {
                self.design_section(&section, index);
            } else if kind == Kind::ModelElement && !in_rules && section.level == 2 && section.title == "Rules" {
                in_rules = true;
            } else if in_rules && section.level == 3 {
                let rule = self.make_item(&section, Kind::BusinessRule);
                self.items[rule].parent = Some(index);
            } else if kind == Kind::AccessRule && !in_grants && section.level == 2 && section.title == "Grants" {
                self.problem(section.line, "AccessRule-BR-1", "the grants of an AccessRule are under `## Entity grants`, since 0.19");
                in_grants = true;
            } else if (kind == Kind::AccessRule && section.title == "Entity grants" || kind == Kind::Channel && section.title == "Channel grants") && !in_grants && section.level == 2 {
                in_grants = true;
            } else if in_grants && section.level == 3 {
                let grant = self.make_item(&section, if kind == Kind::AccessRule { Kind::EntityGrant } else { Kind::ChannelGrant });
                self.items[grant].parent = Some(index);
            } else {
                self.problem(
                    section.line,
                    "BR-16",
                    "the file of an item holds its title, its description, its fields, and its body; a ModelElement adds `## Rules`, a `###` rule each, an AccessRule `## Entity grants`, a `###` entity grant each, a Channel `## Channel grants`, a `###` channel grant each, and an InteractionContext `## Drawing`, with a `###` per named drawing when it has them, and `## Parts`",
                );
            }
        }
        if kind == Kind::AccessRule && !in_grants {
            self.problem(title.line, "AccessRule-BR-1", "an AccessRule holds `## Entity grants`, with a `###` entity grant each");
        }
    }

    /// `## Drawing` of an InteractionContext, or a named drawing, a `###` under it, each with its first `html` block, or its `## Parts`, a
    /// bullet each.
    fn design_section(&mut self, section: &Section, item: usize) {
        let lines = &self.lines()[section.start..section.end];
        if section.title == "Drawing" || section.level == 3 {
            let opening = lines.iter().position(|line| line.trim() == "```html");
            let closing = opening.and_then(|opening| lines.iter().skip(opening + 1).position(|line| line.trim() == "```").map(|at| opening + 1 + at));
            if let (Some(opening), Some(closing)) = (opening, closing) {
                let html = lines[opening + 1..closing].join("\n");
                let name = (section.level == 3).then(|| section.title.clone());
                self.items[item].drawings.push(Drawing { name, html, line: section.line });
            }
            return;
        }
        let Some(first) = lines.iter().position(|line| line.starts_with("- ")) else { return };
        let (bullets, _) = md::parse_bullets(self.lines(), section.start + first, section.end);
        let parts: Vec<Part> = bullets.iter().filter_map(part).collect();
        self.items[item].parts.extend(parts);
    }

    fn context(&mut self, name: &str) {
        let Some(title) = self.check_title() else { return };
        if title.title != name {
            self.problem(title.line, "Context-BR-1", "the title of a context is its ID, the name of its folder");
        }
        let mut context = Item::new(Kind::Context, name, title.line);
        self.read_fields(&title, &mut context);
        context.todos = md::todo_texts(&self.lines()[..title.end]);
        context.end = self.lines().len();
        self.items.push(context);
        let extra: Vec<usize> = self.doc.sections[1..].iter().filter(|section| !(section.level == 2 && section.title.eq_ignore_ascii_case("Contents"))).map(|section| section.line).collect();
        for line in extra {
            self.problem(line, "BR-15", "the README.md of a Context holds it and its `## Contents`; its ModelElements are files in `model/`");
        }
    }

    fn use_case(&mut self, context: Option<&str>) {
        let Some(title) = self.check_title() else { return };
        let (id, name) = self.split_title(&title);
        let mut use_case = Item::new(Kind::UseCase, id, title.line);
        use_case.name = name;
        use_case.container = context.map_or(Container::None, |name| Container::Context(name.to_string()));
        use_case.journey = context.is_none();
        self.read_fields(&title, &mut use_case);
        use_case.todos = md::todo_texts(&self.lines()[..title.end]);
        use_case.end = title.end;
        if self.stem != use_case.id {
            self.problem(title.line, "BR-13", "a use case file is named by the ID of its use case");
        }
        self.items.push(use_case);
        let index = self.items.len() - 1;
        let mut in_requirements = false;
        for section in self.doc.sections[1..].iter().cloned() {
            if section.level == 2 && section.title == "Requirements" {
                in_requirements = true;
            } else if section.level == 2 {
                in_requirements = false;
                self.path(&section, index);
            } else if section.level == 3 && in_requirements {
                let requirement = self.make_item(&section, Kind::UCRequirement);
                self.items[requirement].parent = Some(index);
            } else {
                self.problem(section.line, "UseCase-BR-8", "a use case has `##` paths and `## Requirements` with `###` UCRequirements");
            }
        }
    }

    fn path(&mut self, section: &Section, use_case: usize) {
        let mut core = section.title.clone();
        let mut labels: Vec<String> = Vec::new();
        if let Some(trailing) = TRAILING_LINKS.captures(&section.title) {
            core = trailing[1].to_string();
            labels = md::labels(&trailing[2]).into_iter().map(str::to_string).collect();
        }
        let (label, condition) = if core == "main" {
            ("main".to_string(), None)
        } else if let Some(extension) = EXTENSION.captures(&core) {
            (extension[1].to_string(), Some(extension[2].to_string()))
        } else {
            self.problem(section.line, "Path-BR-1", "a path heading is `main`, or `<label>. <condition>`");
            return;
        };
        let use_case_id = self.items[use_case].id.clone();
        let mut path = Item::new(Kind::Path, format!("{use_case_id}-{label}"), section.line);
        path.name = condition;
        path.anchor = Some(section.anchor.clone());
        path.parent = Some(use_case);
        path.end = section.end;
        path.upstreams = labels.into_iter().map(|label| (label, section.line)).collect();
        path.todos = md::todo_texts(&self.lines()[section.line - 1..section.end]);
        path.label = label.clone();
        self.items.push(path);
        let path_index = self.items.len() - 1;

        let mut expected = 1;
        let mut current: Option<usize> = None;
        for index in section.start..section.end {
            let line = self.lines()[index].clone();
            if let Some(step) = STEP.captures(&line) {
                let number: usize = step[1].parse().unwrap_or(0);
                if number != expected {
                    self.problem(index + 1, "Path-BR-3", format!("the steps of a path are numbered from 1; expected {expected}"));
                }
                expected = number + 1;
                let step_label = if label == "main" { number.to_string() } else { format!("{label}{number}") };
                current = Some(self.step(index + 1, &step[2], path_index, use_case, step_label));
            } else if let (Some(step), Some(sub)) = (current, SUB_BULLET.captures(&line)) {
                self.outcomes(index + 1, &sub[1], step);
            } else if FIELD_LINE.is_match(&line)
                && let Some(text) = FIELD_TEXT.captures(&line[2..])
            {
                let value = text.get(2).map_or("", |value| value.as_str()).trim().to_string();
                let field = Field { key: text[1].to_string(), value, line: index + 1, children: Vec::new() };
                let fields = &mut self.items[path_index].fields;
                match fields.iter_mut().find(|existing| existing.key == field.key) {
                    Some(existing) => *existing = field,
                    None => fields.push(field),
                }
            }
        }
    }

    fn step(&mut self, line: usize, text: &str, path: usize, use_case: usize, label: String) -> usize {
        let id = format!("{}-{label}", self.items[use_case].id);
        let mut step;
        if let Some(reference) = REFERENCE_STEP.captures(text) {
            step = Item::new(Kind::ReferenceStep, id, line);
            step.name = Some(reference[2].to_string());
            step.target = Some(reference[1].to_string());
            if TRAILING_LINKS.is_match(text) {
                self.problem(line, "ReferenceStep-BR-3", "a ReferenceStep has no upstreams");
            }
        } else {
            let mut body = text.to_string();
            let mut upstreams = Vec::new();
            if let Some(trailing) = TRAILING_LINKS.captures(text) {
                body = trailing[1].to_string();
                upstreams = md::labels(&trailing[2]).into_iter().map(|label| (label.to_string(), line)).collect();
            }
            step = Item::new(Kind::ActionStep, id, line);
            step.upstreams = upstreams;
            if let Some(actor) = ACTOR.captures(&body) {
                step.actor = Some(actor[1].to_string());
            } else if body.starts_with("System ") {
                step.actor = Some("System".to_string());
            } else {
                self.problem(line, "ActionStep-BR-2", "an ActionStep starts with its actor: a linked Actor, or `System`");
            }
            step.name = Some(body);
        }
        step.parent = Some(use_case);
        step.path = Some(path);
        step.label = label;
        self.items.push(step);
        self.items.len() - 1
    }

    /// The `- outcomes:` sub-bullet of an ActionStep: links to Entities, each with `new` or `deleted`, its fields, and its state in
    /// backticks, if any.
    fn outcomes(&mut self, line: usize, text: &str, step: usize) {
        let Some(caps) = OUTCOMES.captures(text).filter(|_| self.items[step].kind == Kind::ActionStep) else {
            self.problem(line, "Outcome-BR-1", "the only sub-bullet of a step is `- outcomes:`, under an ActionStep");
            return;
        };
        if !self.items[step].outcomes.is_empty() {
            self.problem(line, "Outcome-BR-1", "a step has one `- outcomes:`");
            return;
        }
        let value = caps.get(1).map_or("", |value| value.as_str()).trim().to_string();
        if !OUTCOME_LIST.is_match(&value) {
            self.problem(
                line,
                "Outcome-BR-1",
                "`- outcomes:` is links to Entities separated by commas, each with `new` or `deleted` before it when it creates or deletes, its field after a dot, or two or more in parentheses after a dot, and its state in backticks, if any",
            );
            return;
        }
        let item = &mut self.items[step];
        item.outcomes = OUTCOME
            .captures_iter(&value)
            .map(|outcome| {
                let fields = match (outcome.get(3), outcome.get(4)) {
                    (Some(field), _) => vec![field.as_str().to_string()],
                    (None, Some(fields)) => fields.as_str().split(", ").map(str::to_string).collect(),
                    (None, None) => Vec::new(),
                };
                Outcome {
                    entity: format!("`{}`", &outcome[2]),
                    state: outcome.get(5).map(|state| state.as_str().to_string()),
                    line,
                    fields,
                    change: outcome.get(1).map(|change| change.as_str().to_string()),
                }
            })
            .collect();
        item.end = line;
    }
}

/// A part of an interaction context: `` [`TableQR/BillLines`]: what it does, [UC-TAB-2-2]; shows [`BillLine`].(article, price) ``.
fn part(bullet: &Bullet) -> Option<Part> {
    let caps = PART.captures(&bullet.text)?;
    let (head, shows) = match caps[2].split_once("; shows ") {
        Some((head, shows)) => (head, Some(shows.to_string())),
        None => (&caps[2], None),
    };
    let (does, steps) = match TRAILING_STEPS.captures(head) {
        Some(trailing) => (trailing[1].to_string(), md::labels(&trailing[2]).into_iter().map(str::to_string).collect()),
        None => (head.to_string(), Vec::new()),
    };
    Some(Part { component: caps[1].to_string(), does, steps, shows, line: bullet.line })
}

/// The labels that the `upstreams` field names, in its value or as sub-bullets, each with its line.
fn upstreams(value: &str, bullet: &Bullet) -> Vec<(String, usize)> {
    let mut result: Vec<(String, usize)> = md::labels(value).into_iter().map(|label| (label.to_string(), bullet.line)).collect();
    for child in &bullet.children {
        if let Some(caps) = UPSTREAM_CHILD.captures(&child.text) {
            result.push((caps[1].to_string(), child.line));
        }
    }
    result
}

/// A `.feature` file: the name of its Feature, from its `Feature:` line, and its Scenarios, each tagged with its ID, its status, and its
/// upstreams, with its steps.
fn feature(text: &str, product_level: bool, context: &Option<String>) -> Parsed {
    let mut items: Vec<Item> = Vec::new();
    let mut problems = Vec::new();
    let mut tags: Vec<(String, usize)> = Vec::new();
    let mut name: Option<String> = None;
    // The Scenario whose steps the lines are, until a tag, or a heading of Gherkin, ends it
    let mut current: Option<usize> = None;
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.starts_with('@') {
            tags.extend(line.split_whitespace().map(|tag| (tag.to_string(), index + 1)));
            current = None;
            continue;
        }
        let Some(scenario) = SCENARIO.captures(line) else {
            if !line.is_empty() && !line.starts_with('#') {
                tags.clear();
                if let Some(title) = line.strip_prefix("Feature:").map(str::trim).filter(|title| !title.is_empty()) {
                    name.get_or_insert_with(|| title.to_string());
                }
                if ["Feature:", "Background:", "Rule:"].iter().any(|heading| line.starts_with(heading)) {
                    current = None;
                } else if let Some(at) = current {
                    items[at].steps.push(line.to_string());
                    items[at].end = index + 1;
                }
            }
            continue;
        };
        current = None;
        let ids: Vec<&str> = tags.iter().filter(|(tag, _)| tag.starts_with("@SC-")).map(|(tag, _)| &tag[1..]).collect();
        if ids.len() != 1 {
            problems.push((index + 1, "Scenario-BR-1", "a Scenario carries exactly one `@SC-` tag, its ID".to_string()));
        } else {
            let mut item = Item::new(Kind::Scenario, ids[0], index + 1);
            item.name = Some(scenario[1].to_string()).filter(|name| !name.is_empty());
            item.tagged_status = tags.iter().map(|(tag, _)| &tag[1..]).find(|tag| DECIDED.contains(tag)).map(str::to_string);
            if item.tagged_status.is_none() {
                problems.push((index + 1, "SpecificationItem-BR-11", "a Scenario writes its status as a tag, e.g. `@proposed`".to_string()));
            }
            item.upstreams = tags
                .iter()
                .filter(|(tag, _)| !tag.starts_with("@SC-") && tag != "@nfr" && !DECIDED.contains(&&tag[1..]))
                .map(|(tag, line)| (tag[1..].to_string(), *line))
                .collect();
            item.nfr = tags.iter().any(|(tag, _)| tag == "@nfr");
            item.product_level = product_level;
            item.container = context.clone().map_or(Container::None, Container::Context);
            items.push(item);
            current = Some(items.len() - 1);
        }
        tags.clear();
    }
    Parsed { feature: Some(name.unwrap_or_default()), items, ..Parsed::empty(problems) }
}
