//! The model browser: the tree of the side bar, its groups and its rows; its search is in `filter.rs`.

use super::*;

mod browser;
mod filter;
mod rows;

pub(super) use browser::*;
pub(super) use filter::*;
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
            with_parts(index, &parts, rows.entry(place_of_whole(model, index)).or_default());
        }
    }
    COLLECTIONS.iter().filter_map(|name| collection_group(model, name, &rows)).collect()
}

/// A folder of the tree alone, last in its collection, there when an item of it refines two others or more: each such item is a row there,
/// once, with those under it, as it would be under each otherwise, and found twice.
pub(super) struct SharedFolder {
    pub(super) collection: &'static str,
    /// No group or subfolder has a path with capitals.
    pub(super) path: &'static str,
    title: &'static str,
    /// What it holds, on its page and on that of its collection.
    pub(super) text: &'static str,
}

/// Shared sub-goals and Shared sub-requirements.
const SHARED: [SharedFolder; 2] = [
    SharedFolder {
        collection: "goals",
        path: "goals/SharedSubGoals",
        title: "Shared sub-goals",
        text: "The goals that refine two goals or more. Each is here once, and in the section Sub-goals of each goal that it refines.",
    },
    SharedFolder {
        collection: "normative",
        path: "normative/SharedSubRequirements",
        title: "Shared sub-requirements",
        text: "The requirements that refine two requirements or more. Each is here once, and in the section Downstream of each requirement that it refines.",
    },
];

/// The shared folder of a path, its product left out, if it is one.
pub(super) fn shared_folder(path: &str) -> Option<&'static SharedFolder> {
    SHARED.iter().find(|shared| shared.path == path)
}

/// The path of the group of the tree that holds an item that is under none: its group, or its folder, but the shared folder of its
/// collection for a goal, or a requirement, that refines two or more.
pub(super) fn place_of_whole(model: &Model, whole: usize) -> &str {
    let place = model.place_of(whole);
    let collection = place.split('/').next();
    let shared = SHARED.iter().find(|shared| Some(shared.collection) == collection).filter(|_| model.shared.contains(&whole));
    shared.map_or(place, |shared| shared.path)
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
        for shared in SHARED.iter().filter(|shared| shared.collection == path) {
            if let Some(rows) = rows.get(shared.path) {
                children.push(Group { key: shared.path.to_string(), title: shared.title.to_string(), head: None, feature: None, rows: rows.clone(), children: Vec::new() });
            }
        }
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
