//! The model browser: the tree of the side bar, its groups and its rows, and its search, by names or by contents.

use super::*;

mod browser;
mod rows;

pub(super) use browser::*;
pub(super) use rows::*;

/// A group of the browser: a folder, a collection or a subfolder; a group of the items of a folder, a header of its README.md, which
/// shows as a folder; a Context; or a Feature, a `.feature` file; with the groups within it and its items.
pub(super) struct Group {
    /// The path of the folder, e.g. `actors/guests`; of a group, the path of its folder and its own, e.g. `normative/pos`; of a Context,
    /// the path of its collections, e.g. `contexts/payment`; of a Feature, the path of its folder or its group and the name of its file.
    pub(super) key: String,
    pub(super) title: String,
    /// The Context whose page the title opens; none for a folder, a group, or a Feature, whose title opens its own page.
    pub(super) head: Option<usize>,
    /// The Feature, in `Model::features`, whose Scenarios are its rows.
    pub(super) feature: Option<usize>,
    /// Its items, an element of a model that is a part of another one right after it, at any depth, see `Model::over`.
    pub(super) rows: Vec<usize>,
    pub(super) children: Vec<Group>,
}

/// The key of a product as a group, which its star stars, before the name of the product; no key of an item or a group begins with
/// `:`. The build of one product kept it with no name.
pub(super) const PRODUCT_KEY: &str = ":product";

pub(super) fn product_key(name: &str) -> String {
    format!("{PRODUCT_KEY}:{name}")
}

/// The collections of the Product, in the order of the format, its design last.
pub(super) const COLLECTIONS: [&str; 12] =
    ["origins", "goals", "actors", "channels", "variations", "model", "knowledge", "normative", "journeys", "contexts", "verification", "design"];
/// The collections of a Context, in the order of the format.
pub(super) const CONTEXT_COLLECTIONS: [&str; 3] = ["model", "uc", "verification"];
/// The path of the glossary of a product, the page of `glossary.md`, which is no folder: it opens as a Collection whose key is the product
/// and `glossary`, e.g. `shop:glossary`, its row last in the tree, as a book has it at its end.
pub(super) const GLOSSARY: &str = "glossary";

/// What the browser shows: the items whose ID or name holds the text, by names, or whose text holds it, by contents; and, with
/// Starred only, those starred, or within a group starred.
pub(super) struct Filter {
    /// The text searched, in lower case.
    pub(super) text: String,
    pub(super) by: SearchBy,
    /// By contents: what matches, by its product, then by the item of the tree that it is in.
    pub(super) found: Arc<HashMap<String, HashMap<usize, Found>>>,
    /// With Starred only: the items starred, by their keys, and the groups starred, by their keys.
    pub(super) starred: Option<(BTreeSet<String>, BTreeSet<String>)>,
    /// With a workset shown: its items, by their keys, and its groups, by their keys.
    pub(super) workset: Option<(BTreeSet<String>, BTreeSet<String>)>,
}

/// Where a group is: within a group starred, with Starred only, and within a group of the workset shown; either shows whole.
#[derive(Clone, Copy, Default)]
pub(super) struct Within {
    pub(super) starred: bool,
    pub(super) workset: bool,
}

impl Filter {
    pub(super) fn active(&self) -> bool {
        !self.text.is_empty() || self.starred.is_some() || self.workset.is_some()
    }

    /// Where the groups and the items of a group are: within what holds it, or within it, when it is starred, with Starred only, or
    /// in the workset shown.
    pub(super) fn inner(&self, group: &Group, within: Within) -> Within {
        // A product shows whole when it is starred, or when Products is, whatever products come
        let products = format!("{HUB_STAR}{PRODUCTS}");
        let whole = |list: &Option<(BTreeSet<String>, BTreeSet<String>)>| {
            list.as_ref().is_some_and(|(items, groups)| groups.contains(&group.key) || (group.key.starts_with(PRODUCT_KEY) && items.contains(&products)))
        };
        Within { starred: within.starred || whole(&self.starred), workset: within.workset || whole(&self.workset) }
    }

    /// Whether a group shows whole, with no text: within what Starred only and the workset shown show whole, both, when both are on.
    pub(super) fn whole(&self, within: Within) -> bool {
        self.text.is_empty() && (self.starred.is_none() || within.starred) && (self.workset.is_none() || within.workset)
    }

    /// Whether an item of a product shows: it holds the text, by Names in its ID, its name, or the ID of an open question or a decision of
    /// it or of its parts, e.g. `Q-12`, and, with Starred only, it is starred, and, with a workset shown, it is in it; or it is `within` a
    /// group starred, or in the workset.
    pub(super) fn matches(&self, model: &Model, product: &str, index: usize, within: Within) -> bool {
        let item = &model.items[index];
        let text = self.text.is_empty()
            || match self.by {
                SearchBy::Names => {
                    item.qid.to_lowercase().contains(&self.text)
                        || item.name.as_deref().is_some_and(|name| name.to_lowercase().contains(&self.text))
                        // Its parts follow it in the model, as the parser reads them from its file
                        || (index..model.items.len())
                            .take_while(|&part| part == index || model.top(part) == index)
                            .flat_map(|part| model.items[part].questions.iter())
                            .any(|question| question.id.as_deref().is_some_and(|id| id.to_lowercase().contains(&self.text)))
                }
                SearchBy::Contents => self.found.get(product).is_some_and(|found| found.contains_key(&index)),
            };
        if !text {
            return false;
        }
        let key = format!("{product}:{}", item.qid);
        let listed = |list: &Option<(BTreeSet<String>, BTreeSet<String>)>, inside: bool| inside || list.as_ref().is_none_or(|(items, _)| items.contains(&key));
        listed(&self.starred, within.starred) && listed(&self.workset, within.workset)
    }

    /// Whether the name of a group, a collection or a topic, holds the text, by names, so that its row shows; with Starred only or a
    /// workset, `within` one that shows whole. A Context is an item, which `matches` finds, and a product has no name to find here.
    pub(super) fn names(&self, group: &Group, within: Within) -> bool {
        let named = self.by == SearchBy::Names && !self.text.is_empty() && group.head.is_none() && !group.key.starts_with(PRODUCT_KEY);
        named && group.title.to_lowercase().contains(&self.text) && (self.starred.is_none() || within.starred) && (self.workset.is_none() || within.workset)
    }

    /// What matches the search by contents in an item of a product, if anything.
    pub(super) fn found_in(&self, product: &str, index: usize) -> Option<&Found> {
        self.found.get(product).and_then(|found| found.get(&index))
    }
}

/// What matches the search by contents in an item of the tree and its parts: the matches in its ID and its name, which its row
/// highlights, and its other lines that match, as plain text.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Found {
    pub(super) in_row: usize,
    pub(super) lines: Vec<String>,
}

impl Found {
    pub(super) fn matches(&self, text: &str) -> usize {
        self.in_row + self.lines.iter().map(|line| occurrences(line, text)).sum::<usize>()
    }
}

/// The items of the tree whose text holds a text, in lower case: their IDs and names, their descriptions, their fields, their open
/// questions, the steps of a Scenario, and the names, the descriptions, and the fields of their parts, such as the paths and the steps
/// of a use case.
pub(super) fn search_contents(model: &Model, text: &str) -> HashMap<usize, Found> {
    let mut found: HashMap<usize, Found> = HashMap::new();
    for (index, item) in model.items.iter().enumerate() {
        let top = model.top(index);
        let mut lines: Vec<String> = Vec::new();
        let mut in_row = 0;
        if index == top {
            in_row = occurrences(&item.qid, text) + item.name.as_deref().map_or(0, |name| occurrences(name, text));
        } else if let Some(name) = &item.name {
            let name = plain(model, name);
            lines.push(match item.kind {
                Kind::Path => format!("{}. {name}", item.label),
                Kind::ActionStep | Kind::ReferenceStep => format!("step {}: {name}", item.label),
                _ => format!("{}: {name}", item.id),
            });
        }
        lines.extend(item.description.lines().map(|line| plain(model, line.trim())));
        for field in &item.fields {
            lines.push(format!("{}: {}", spell_key(&field.key), plain(model, &field.value)));
            bullet_lines(model, &field.children, &mut lines);
        }
        lines.extend(item.questions.iter().map(|question| question_words(model, question)));
        lines.extend(item.steps.iter().cloned());
        lines.retain(|line| occurrences(line, text) > 0);
        if in_row > 0 || !lines.is_empty() {
            let entry = found.entry(top).or_default();
            entry.in_row += in_row;
            entry.lines.extend(lines);
        }
    }
    found
}

/// An open question or a decision as one line of text, for Contents: its ID, or `TODO` for a mark of before 0.35, its severity, its kind,
/// who answers it, its question, its quotes, its problem and its readings, its proposed answer, and the decision.
pub(super) fn question_words(model: &Model, question: &uspecs_model::Question) -> String {
    let mut words: Vec<String> = vec![question.id.clone().unwrap_or_else(|| "TODO".to_string())];
    words.extend(question.severity().map(|severity| severity.word().to_string()));
    words.extend(question.kind().map(str::to_string));
    words.extend(question.owner().map(|owner| format!("{owner}:")));
    words.push(plain(model, &question.text));
    words.extend(question.quotes().iter().chain(question.problem().map(str::to_string).iter()).map(|text| plain(model, text)));
    words.extend(question.readings().iter().map(|text| plain(model, text)));
    words.extend(question.proposed().map(|text| format!("Proposed: {}", plain(model, text))));
    words.extend(question.field("decision").map(|text| format!("Decided: {}", plain(model, text))));
    words.join(" ")
}

pub(super) fn bullet_lines(model: &Model, bullets: &[Bullet], lines: &mut Vec<String>) {
    for bullet in bullets {
        lines.push(plain(model, &bullet.text));
        bullet_lines(model, &bullet.children, lines);
    }
}

/// How many times a text, in lower case, is in another, with no regard to case.
pub(super) fn occurrences(haystack: &str, text: &str) -> usize {
    if text.is_empty() { 0 } else { haystack.to_lowercase().matches(text).count() }
}

/// The parts of a text, each marked whether it is the text searched, in lower case; the whole text, unmarked, when its lower case is
/// not as long as it is.
pub(super) fn split_matches(haystack: &str, text: &str) -> Vec<(String, bool)> {
    let lower = haystack.to_lowercase();
    if text.is_empty() || lower.len() != haystack.len() {
        return vec![(haystack.to_string(), false)];
    }
    let mut parts = Vec::new();
    let mut at = 0;
    for (start, _) in lower.match_indices(text) {
        let end = start + text.len();
        if !haystack.is_char_boundary(start) || !haystack.is_char_boundary(end) {
            continue;
        }
        if start > at {
            parts.push((haystack[at..start].to_string(), false));
        }
        parts.push((haystack[start..end].to_string(), true));
        at = end;
    }
    if at < haystack.len() {
        parts.push((haystack[at..].to_string(), false));
    }
    parts
}

/// A text with the text searched marked, wherever it is.
pub(super) fn highlighted(haystack: &str, text: &str) -> Element {
    rsx! {
        for (position, (part, hit)) in split_matches(haystack, text).into_iter().enumerate() {
            if hit {
                mark { key: "{position}", "{part}" }
            } else {
                span { key: "{position}", "{part}" }
            }
        }
    }
}

/// A line that matches, from a little before its first match, so that a long line still shows where it matches.
pub(super) fn excerpt(line: &str, text: &str) -> String {
    let lower = line.to_lowercase();
    let Some(at) = lower.find(text).filter(|&at| at > 16 && lower.len() == line.len()) else {
        return line.to_string();
    };
    let mut start = at - 12;
    while !line.is_char_boundary(start) {
        start -= 1;
    }
    format!("…{}", &line[start..])
}

/// Selects the match of a text, in lower case, the how-manyeth one on the page of an item, and scrolls it into view, once the page
/// has been drawn; the first, when the page has fewer.
pub(super) fn select_on_page(text: &str, nth: usize) {
    let text = serde_json::to_string(text).unwrap_or_default();
    let _ = document::eval(&format!(
        r#"setTimeout(() => {{
            const page = document.querySelector('main.page');
            if (!page) return;
            const text = {text};
            let left = {nth}, first = null, chosen = null;
            const walker = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
            for (let node = walker.nextNode(); node && !chosen; node = walker.nextNode()) {{
                const lower = node.nodeValue.toLowerCase();
                for (let at = lower.indexOf(text); at >= 0 && !chosen; at = lower.indexOf(text, at + 1)) {{
                    first = first || [node, at];
                    if (left === 0) chosen = [node, at]; else left -= 1;
                }}
            }}
            const [node, at] = chosen || first || [];
            if (!node) return;
            const range = document.createRange();
            range.setStart(node, at);
            range.setEnd(node, at + text.length);
            const selection = window.getSelection();
            selection.removeAllRanges();
            selection.addRange(range);
            node.parentElement.scrollIntoView({{ block: 'center' }});
        }}, 300);"#
    ));
}

/// What the views of the browser share, for a product: its model and its name.
pub(super) struct View<'a> {
    pub(super) model: &'a Model,
    pub(super) product: &'a str,
    pub(super) state: State,
    pub(super) filter: &'a Filter,
    pub(super) page: &'a Page,
    pub(super) expanded: &'a HashSet<String>,
    pub(super) folded: &'a HashSet<String>,
    pub(super) badges: &'a Badges,
    pub(super) stars: &'a BTreeSet<String>,
    pub(super) star_groups: &'a BTreeSet<String>,
}

/// The counts that a row shows, of the item and of its parts.
pub(super) struct Badges {
    pub(super) problems: Vec<usize>,
    pub(super) todos: Vec<usize>,
}

pub(super) fn badges(model: &Model) -> Badges {
    let mut problems = vec![0; model.items.len()];
    for owner in model.problem_items.iter().flatten() {
        problems[model.top(*owner)] += 1;
    }
    let mut todos = vec![0; model.items.len()];
    for (index, item) in model.items.iter().enumerate() {
        todos[model.top(index)] += item.questions.iter().filter(|question| !question.decided()).count();
    }
    Badges { problems, todos }
}

/// The groups of the browser: the collections of the Product, each with its groups or its subfolders, its Features, then its own items,
/// those in no group, and the Contexts, each with its collections. The parts of an item, such as the steps of a use case and the rules
/// of an element, are on its page, and the Scenarios are the rows of their Features.
pub(super) fn groups(model: &Model) -> Vec<Group> {
    let mut rows: HashMap<&str, Vec<usize>> = HashMap::new();
    let parts = parts_under(model);
    for (index, item) in model.items.iter().enumerate() {
        if !item.kind.is_part() && !item.is_element_rule() && !matches!(item.kind, Kind::Context | Kind::Scenario) && !model.under.contains_key(&index) {
            with_parts(index, &parts, rows.entry(model.place_of(index)).or_default());
        }
    }
    COLLECTIONS.iter().filter_map(|name| collection_group(model, name, &rows)).collect()
}

/// Per element of a model, those right under it, in the order of the items.
fn parts_under(model: &Model) -> HashMap<usize, Vec<usize>> {
    let mut parts: HashMap<usize, Vec<usize>> = HashMap::new();
    for (&part, &over) in &model.under {
        parts.entry(over).or_default().push(part);
    }
    for under in parts.values_mut() {
        under.sort_unstable();
    }
    parts
}

/// Adds an item, then what is under it, at any depth.
fn with_parts(index: usize, parts: &HashMap<usize, Vec<usize>>, rows: &mut Vec<usize>) {
    rows.push(index);
    for &part in parts.get(&index).into_iter().flatten() {
        with_parts(part, parts, rows);
    }
}

/// What is under the row of an item: nothing; the parts of an element of a model, shown, or not, as its arrow says; or those of them that the
/// filter shows, which it keeps open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Under {
    Nothing,
    Open,
    Closed,
    Filtered,
}

/// The rows of a group that the tree shows, each with what is under it. A group that shows whole, as any does with no filter, shows
/// every one but those under an element that is `shut`; any other those that match, and the elements over them.
pub(super) fn shown_rows(model: &Model, rows: &[usize], whole: bool, matches: impl Fn(usize) -> bool, shut: impl Fn(usize) -> bool) -> Vec<(usize, Under)> {
    let wholes = |rows: &[usize]| -> HashSet<usize> { rows.iter().filter_map(|index| model.under.get(index).copied()).collect() };
    if whole {
        let wholes = wholes(rows);
        let under = |index: usize| match (wholes.contains(&index), shut(index)) {
            (false, _) => Under::Nothing,
            (true, false) => Under::Open,
            (true, true) => Under::Closed,
        };
        return rows.iter().copied().filter(|&index| !model.over(index).into_iter().any(&shut)).map(|index| (index, under(index))).collect();
    }
    let matched: HashSet<usize> = rows.iter().copied().filter(|&index| matches(index)).collect();
    let over: HashSet<usize> = matched.iter().flat_map(|&index| model.over(index)).collect();
    let shown: Vec<usize> = rows.iter().copied().filter(|index| matched.contains(index) || over.contains(index)).collect();
    let wholes = wholes(&shown);
    shown.into_iter().map(|index| (index, if wholes.contains(&index) { Under::Filtered } else { Under::Nothing })).collect()
}

/// A product in the tree, which has no row of its own: its groups, under the heading Products, each by its key, its product before
/// its path, `shop:actors/guests`; its own key, which a star on its Product page stars, shows it whole. What it takes from the Library has
/// no row: its pages link it.
pub(super) fn product_group(model: &Model) -> Group {
    fn named(mut group: Group, name: &str) -> Group {
        group.key = format!("{name}:{}", group.key);
        group.children = group.children.into_iter().map(|child| named(child, name)).collect();
        group
    }
    let name = name_of(model);
    let children = groups(model).into_iter().map(|group| named(group, &name)).collect();
    Group { key: product_key(&name), title: product_title(model), head: None, feature: None, rows: Vec::new(), children }
}

pub(super) fn collection_group(model: &Model, path: &str, rows: &HashMap<&str, Vec<usize>>) -> Option<Group> {
    let index = model.index_by_path.get(path).map(|&index| &model.indexes[index]);
    let mut children: Vec<Group> = if path == "contexts" {
        model
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.kind == Kind::Context)
            .map(|(context, item)| {
                let key = format!("contexts/{}", item.id);
                let children = CONTEXT_COLLECTIONS.iter().filter_map(|name| collection_group(model, &format!("{key}/{name}"), rows)).collect();
                Group { key, title: item.id.clone(), head: Some(context), feature: None, rows: Vec::new(), children }
            })
            .collect()
    } else if path == DESIGN_CHANNELS {
        // The channel designs, flat in their folder, in the groups that the checker writes in its index, then those in no group
        let groups = index.map_or(&[][..], |index| index.groups.as_slice());
        let mut children: Vec<Group> = groups.iter().map(|group| channel_group_node(model, group, rows)).collect();
        let mut placed: HashSet<String> = HashSet::new();
        placed_keys(groups, &mut placed);
        let mut rest: Vec<&Design> = model.designs.iter().filter(|design| design.of == DesignOf::Channel && !placed.contains(&design.name)).collect();
        rest.sort_by_key(|design| natural(&design.name));
        children.extend(rest.into_iter().filter_map(|design| collection_group(model, &design.folder, rows)));
        children
    } else {
        // The groups of its index, or its subfolders, as a folder has one or the other (Grouped-BR-3); then its Features in no group
        let mut children: Vec<Group> = index.map_or_else(Vec::new, |index| index.groups.iter().map(|group| group_node(model, group, rows)).collect());
        // The design systems of the product, `design/ds/<name>`, are the subfolders of its design, as `ds/` has no index of its own
        let system = |other: &str| other.starts_with("design/ds/") && other.matches('/').count() == 2;
        let child = |other: &str| if system(other) { path == "design" } else { other.rsplit_once('/').is_some_and(|(parent, _)| parent == path) };
        let mut subfolders: Vec<&str> = model.indexes.iter().map(|index| index.path.as_str()).filter(|other| child(other)).collect();
        // By their names, but the design systems before the channels, as the format has them
        subfolders.sort_by_key(|subfolder| (!subfolder.starts_with("design/ds/"), natural(subfolder)));
        children.extend(subfolders.into_iter().filter_map(|subfolder| collection_group(model, subfolder, rows)));
        children.extend(feature_nodes(model, path));
        children
    };
    let mut own = rows.get(path).cloned().unwrap_or_default();
    // A design system of the product, or the extension of it of a channel, opens to its components, a row each, by name, case aside,
    // with no row of its folder `components/`
    if model.design_at(path).is_some_and(|design| matches!(design.of, DesignOf::System { .. } | DesignOf::Extension)) {
        let components = format!("{path}/components");
        if let Some(at) = children.iter().position(|child| child.key == components) {
            let held = children.remove(at);
            own.extend(held.rows);
            own.sort_by_key(|&index| model.items[index].id.to_lowercase());
            children.splice(at..at, held.children);
        }
    }
    if own.is_empty() && children.is_empty() && index.is_none() {
        return None;
    }
    // A design system by its name, as the channel designs name it, the title of its index being the same for all
    let system = model.design_at(path).filter(|design| matches!(design.of, DesignOf::System { .. }));
    let title = match (system, index) {
        (Some(system), _) => system.name.clone(),
        (None, Some(index)) => index.title.clone(),
        (None, None) => path.rsplit('/').next().unwrap_or(path).to_string(),
    };
    Some(Group { key: path.to_string(), title, head: None, feature: None, rows: own, children })
}

/// A group of the items of a folder, as the README.md of the folder writes it, which the tree shows as a folder: its name as written, the
/// groups within it, its Features, and its items.
pub(super) fn group_node(model: &Model, group: &uspecs_model::Group, rows: &HashMap<&str, Vec<usize>>) -> Group {
    let mut children: Vec<Group> = group.groups.iter().map(|inner| group_node(model, inner, rows)).collect();
    children.extend(feature_nodes(model, &group.path));
    let own = rows.get(group.path.as_str()).cloned().unwrap_or_default();
    Group { key: group.path.clone(), title: group.name.clone(), head: None, feature: None, rows: own, children }
}

/// The folder of the channel designs, whose index the checker writes, with the groups of the channels.
pub(super) const DESIGN_CHANNELS: &str = "design/channels";

/// A group of the channel designs, as `design/channels/_index.md` writes it, which the tree shows as a folder: its name, the groups within
/// it, and the folder of each channel design that its table names, by the ID of its channel.
pub(super) fn channel_group_node(model: &Model, group: &uspecs_model::Group, rows: &HashMap<&str, Vec<usize>>) -> Group {
    let mut children: Vec<Group> = group.groups.iter().map(|inner| channel_group_node(model, inner, rows)).collect();
    children.extend(group.keys.iter().filter_map(|channel| collection_group(model, &format!("{DESIGN_CHANNELS}/{channel}"), rows)));
    Group { key: group.path.clone(), title: group.name.clone(), head: None, feature: None, rows: Vec::new(), children }
}

/// The keys of the groups and of the groups within them.
fn placed_keys(groups: &[uspecs_model::Group], placed: &mut HashSet<String>) {
    for group in groups {
        placed.extend(group.keys.iter().cloned());
        placed_keys(&group.groups, placed);
    }
}

/// The Features of a folder or of a group, those of the `.feature` files that it holds, each by its name, with its Scenarios as its rows.
pub(super) fn feature_nodes(model: &Model, place: &str) -> Vec<Group> {
    model
        .features
        .iter()
        .enumerate()
        .filter(|(_, feature)| model.place_of_file(feature.file) == place)
        .map(|(at, feature)| {
            let key = feature_key(model, at);
            let title = if feature.name.is_empty() { key.rsplit('/').next().unwrap_or_default().to_string() } else { feature.name.clone() };
            Group { key, title, head: None, feature: Some(at), rows: feature.scenarios.clone(), children: Vec::new() }
        })
        .collect()
}

/// The folder whose page shows for a path: the folder `components/` of a design system, or of the extension of it of a channel, has no
/// row in the tree, its components being rows of the design system, so its page, from a link or a tab kept, is that of the design system.
pub(super) fn folder_shown<'a>(model: &Model, path: &'a str) -> &'a str {
    path.strip_suffix("/components")
        .filter(|system| model.design_at(system).is_some_and(|design| matches!(design.of, DesignOf::System { .. } | DesignOf::Extension)))
        .unwrap_or(path)
}

pub(super) fn find_group<'a>(groups: &'a [Group], key: &str) -> Option<&'a Group> {
    groups.iter().find_map(|group| if group.key == key { Some(group) } else { find_group(&group.children, key) })
}

pub(super) fn total(group: &Group) -> usize {
    group.rows.len() + group.children.iter().map(total).sum::<usize>()
}

/// What the filter shows of a group: its items, at any depth; the groups that match by themselves, it and those within it, a Context as
/// an item and any other by its name; and whether it shows at all.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Visible {
    pub(super) items: usize,
    pub(super) groups: usize,
    pub(super) shown: bool,
}

/// What the filter shows of a group, which shows with an item that shows, matching by itself, or, with no text, whole, as a group
/// starred, with Starred only, or in the workset shown is; `within` such a group, every item matches.
pub(super) fn visible(view: &View, group: &Group, within: Within) -> Visible {
    let within = view.filter.inner(group, within);
    let matches = |index: usize| view.filter.matches(view.model, view.product, index, within);
    let items = group.rows.iter().filter(|&&index| matches(index)).count();
    let own = group.head.is_some_and(matches) || view.filter.names(group, within);
    let mut found = Visible { items, groups: usize::from(own), shown: items > 0 || own || view.filter.whole(within) };
    for child in &group.children {
        let under = visible(view, child, within);
        found.items += under.items;
        found.groups += under.groups;
        found.shown |= under.shown;
    }
    found
}

/// The filter of the tree, as its search, Starred only, and the workset shown set it.
pub(super) fn tree_filter(state: State) -> Filter {
    let by = *state.search_by.read();
    // By contents, the text last searched, so that a key typed builds the tree again only once its search ends
    let typed = if by == SearchBy::Names { state.filter.read().clone() } else { state.found_for.read().clone() };
    let starred = (*state.starred_only.read()).then(|| (state.stars.read().clone(), state.star_groups.read().clone()));
    let workset = state.worksets.read().shown().map(|set| (set.items.iter().cloned().collect(), set.groups.iter().cloned().collect()));
    Filter { text: typed.to_lowercase(), by, found: state.found.read().clone(), starred, workset }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Order, 1, owns OrderLine, 3, which owns OrderOption, 4; Cart, 2, owns CartLine, 5; Table, 0, is a part of none
    fn sales() -> (Model, Vec<usize>) {
        let model = Model { under: HashMap::from([(3, 1), (4, 3), (5, 2)]), ..Model::default() };
        let parts = parts_under(&model);
        let mut rows = Vec::new();
        for whole in [0, 1, 2] {
            with_parts(whole, &parts, &mut rows);
        }
        (model, rows)
    }

    #[test]
    fn parts_after_their_whole() {
        assert_eq!(sales().1, [0, 1, 3, 4, 2, 5]);
    }

    #[test]
    fn rows_under_a_closed_one_are_not_shown() {
        let (model, rows) = sales();
        let shown = |shut: &[usize]| shown_rows(&model, &rows, true, |_| true, |index| shut.contains(&index));
        use Under::{Closed, Nothing, Open};
        assert_eq!(shown(&[]), [(0, Nothing), (1, Open), (3, Open), (4, Nothing), (2, Open), (5, Nothing)]);
        assert_eq!(shown(&[3]), [(0, Nothing), (1, Open), (3, Closed), (2, Open), (5, Nothing)]);
        // What is closed under a closed one keeps that, for when the one over it opens
        assert_eq!(shown(&[1, 3]), [(0, Nothing), (1, Closed), (2, Open), (5, Nothing)]);
    }

    #[test]
    fn a_match_shows_what_is_over_it() {
        let (model, rows) = sales();
        let shown = |matched: &[usize]| shown_rows(&model, &rows, false, |index| matched.contains(&index), |_| true);
        use Under::{Filtered, Nothing};
        // Open, though each was closed, and the other parts of the whole not shown
        assert_eq!(shown(&[4]), [(1, Filtered), (3, Filtered), (4, Nothing)]);
        assert_eq!(shown(&[1, 5]), [(1, Nothing), (2, Filtered), (5, Nothing)]);
        assert_eq!(shown(&[]), []);
    }
}
