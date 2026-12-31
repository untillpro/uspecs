//! One file of a specification read into its items, as the loader of `uspecs.py` reads it. Each file is read on its own, so
//! that the files are read in parallel; the indexes of `parent` and `path` of its items count within the file.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::md::{self, Bullet, Doc, Section, FIELD_LINE, FIELD_TEXT, INLINE_LINK, TRAILING_LINKS};
use crate::design::{Design, DesignOf};
use crate::question::questions_of;
use crate::model::{version_key, Container, Drawing, Field, Item, Kind, Outcome, Part, Product, TakenGlossary, Term, SPECSHUB};

mod file;

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

static STEP: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d+)\. (.*)$"));
static SUB_BULLET: LazyLock<Regex> = LazyLock::new(|| re(r"^\s+- (.*)$"));
static REFERENCE_STEP: LazyLock<Regex> = LazyLock::new(|| re(r"^\[(UC-[^\]]+)\] (.+)$"));
static EXTENSION: LazyLock<Regex> = LazyLock::new(|| re(r"^((?:\d+|\*)(?:[a-z]\d+)*[a-z])\. (.+)$"));
static OUTCOMES: LazyLock<Regex> = LazyLock::new(|| re(r"^outcomes:(?: (.*))?$"));
static STEP_CHANNELS: LazyLock<Regex> = LazyLock::new(|| re(r"^channels:(?: (.*))?$"));
static CHANNEL_LIST: LazyLock<Regex> = LazyLock::new(|| re(r"^\[`[^`\]]+`\](?:, \[`[^`\]]+`\])*$"));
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
/// The flags of a Scenario, its `progress`, each a tag after its status (Scenario-BR-7).
const FLAGS: [&str; 2] = ["implemented", "verified"];
/// The tag of a Scenario that only a person can check, which names no upstream (Scenario-BR-9).
const MANUAL: &str = "@manual";
/// The deepest level of the header of a group (Group-BR-1)
const GROUP_LEVELS: usize = 4;
/// The sections of a README.md that the checker writes, `## Contents`, `## Items`, `## Ungrouped`, and a section per kind, as it wrote
/// them before 0.16, then as it wrote them before that, in lowercase; any other `##` of a folder of items is a group, `## Architecture`
/// and `## UI and UX` too since 0.17, which has no constraints.
pub const GENERATED: [&str; 32] = [
    "Contents", "Items", "Ungrouped", "Goals", "Non-goals", "Stakeholders", "Target groups", "Specs", "Roles", "Role groups", "Systems", "Rules", "Requirements", "Access rules",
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
    /// The `_index.md` of a folder of the design, which says what it is in its fields: a design system, by its name, a channel design or
    /// the extension of its design system, by the ID of its channel.
    Design { of: DesignOf, name: String },
    /// `design/channels/_index.md`, whose sections the checker writes: the channel designs in the groups of `channels/_index.md`, a table
    /// each, its rows inline links to their folders, which link nothing of the model.
    ChannelDesigns,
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
    /// The glossary of an ExternalSpec that `glossary.md` takes whole, with its Markdown, whose terms are then `terms` (Glossary-BR-3).
    pub taken: Option<(TakenGlossary, Doc)>,
    /// What a folder of the design is, from its `_index.md`, its folder and its file set by the build.
    pub design: Option<Design>,
    /// Whether the rows of its groups name channel designs, those of `design/channels/_index.md`, not items.
    pub channel_groups: bool,
}

impl Parsed {
    fn empty(problems: Vec<(usize, &'static str, String)>) -> Parsed {
        Parsed {
            doc: None,
            items: Vec::new(),
            product: None,
            problems,
            links_count: false,
            index: None,
            groups: Vec::new(),
            feature: None,
            terms: None,
            taken: None,
            design: None,
            channel_groups: false,
        }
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
    let mut taken = None;
    let mut design = None;
    match role {
        Role::Product => file.product(front.as_deref()),
        Role::Index | Role::Feature { .. } => {}
        Role::Grouped { subfolders } => groups = file.groups(*subfolders),
        Role::Design { of, name } => design = file.design_index(of, name),
        Role::ChannelDesigns => groups = channel_rows(file.groups(false)),
        Role::Glossary => {
            taken = taken_glossary(&doc, path);
            terms = Some(match &taken {
                // The terms of the glossary taken, which hold no open question of this specification
                Some((_, external)) => glossary_terms(external).into_iter().map(|term| Term { questions: Vec::new(), ..term }).collect(),
                None => glossary_terms(&doc),
            });
        }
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
    let indexes = matches!(role, Role::Index | Role::Grouped { .. } | Role::Design { .. } | Role::ChannelDesigns);
    let links_count = !indexes && !matches!(role, Role::Glossary | Role::Product);
    let index = if indexes { index_text(&doc) } else { None };
    let channel_groups = *role == Role::ChannelDesigns;
    Parsed { doc: Some(doc), items, product, problems, links_count, index, groups, feature: None, terms, taken, design, channel_groups }
}

/// The groups of `design/channels/_index.md`, each row keyed by the channel that the text of its inline link names, e.g. `TableQR` for
/// ``[`TableQR`](TableQR/_index.md)``.
fn channel_rows(groups: Vec<Placed>) -> Vec<Placed> {
    groups
        .into_iter()
        .map(|mut group| {
            for row in &mut group.rows {
                row.key = INLINE_LINK.captures(&row.cell).map(|link| link[1].trim_matches('`').to_string()).filter(|key| !key.is_empty());
            }
            group.groups = channel_rows(group.groups);
            group
        })
        .collect()
}

/// The glossary of an ExternalSpec that a glossary takes whole (Glossary-BR-3): a line of its text before its first `##` that is the link of
/// a `glossary.md` alone, a relative path whose file is read; none for a URL, or a file that cannot be read.
fn taken_glossary(doc: &Doc, path: &Path) -> Option<(TakenGlossary, Doc)> {
    let first = doc.sections.first().filter(|title| title.level == 1).map_or(0, |title| title.start);
    let last = doc.sections.iter().find(|section| section.level > 1).map_or(doc.lines.len(), |section| section.line - 1);
    let top = doc.lines.get(first..last)?;
    let (index, link) = top.iter().enumerate().find_map(|(index, line)| {
        let trimmed = line.trim();
        INLINE_LINK.captures(trimmed).filter(|link| link[0].len() == trimmed.len()).map(|link| (index, (link[1].to_string(), link[2].to_string())))
    })?;
    let (text, target) = link;
    let file = target.split('#').next().unwrap_or_default();
    if EXTERNAL.is_match(&target) || Path::new(file).file_name().is_none_or(|name| name != "glossary.md") {
        return None;
    }
    let external = path.parent()?.join(file);
    let read = std::fs::read_to_string(&external).ok()?;
    let name = external.parent()?.file_name()?.to_string_lossy().into_owned();
    let description = top[..index].iter().map(|line| line.trim()).filter(|line| !line.is_empty()).collect::<Vec<&str>>().join(" ");
    Some((TakenGlossary { line: first + index + 1, text, target, name, description }, md::parse_doc(&read)))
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
            let questions = questions_of(&entry, heading.start + 1);
            terms.push(Term { name: heading.title.clone(), section: section.clone(), line: heading.line, anchor: heading.anchor.clone(), entry, questions });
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

/// A `.feature` file: the name of its Feature, from its `Feature:` line, and its Scenarios, each tagged with its ID, its status, its
/// flag, if any, and its upstreams, with its steps.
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
            let flags: Vec<&str> = tags.iter().map(|(tag, _)| &tag[1..]).filter(|tag| FLAGS.contains(tag)).collect();
            if flags.len() > 1 {
                problems.push((index + 1, "Scenario-BR-7", "a Scenario has one flag at most, `@verified` in place of `@implemented`".to_string()));
            }
            if let (Some(flag), false) = (flags.first(), item.tagged_status.as_deref() == Some("approved")) {
                let status = item.tagged_status.as_deref().unwrap_or("of no status");
                problems.push((index + 1, "Scenario-BR-7", format!("only an approved Scenario is flagged; {} is {status}, and `@{flag}`", ids[0])));
            }
            item.flag = flags.last().map(|flag| flag.to_string());
            item.upstreams = tags
                .iter()
                .filter(|(tag, _)| !tag.starts_with("@SC-") && tag != "@nfr" && tag != MANUAL && !DECIDED.contains(&&tag[1..]) && !FLAGS.contains(&&tag[1..]))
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
