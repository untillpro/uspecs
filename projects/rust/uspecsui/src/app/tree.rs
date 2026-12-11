//! The model browser: the tree of the side bar, its groups and its rows, and its search, by names or by contents.

use super::*;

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

    /// Whether an item of a product shows: it holds the text, and, with Starred only, it is starred, and, with a workset shown, it is in
    /// it; or it is `within` a group starred, or in the workset.
    pub(super) fn matches(&self, model: &Model, product: &str, index: usize, within: Within) -> bool {
        let item = &model.items[index];
        let text = self.text.is_empty()
            || match self.by {
                SearchBy::Names => item.qid.to_lowercase().contains(&self.text) || item.name.as_deref().is_some_and(|name| name.to_lowercase().contains(&self.text)),
                SearchBy::Contents => self.found.get(product).is_some_and(|found| found.contains_key(&index)),
            };
        if !text {
            return false;
        }
        let key = format!("{product}:{}", item.qid);
        let listed = |list: &Option<(BTreeSet<String>, BTreeSet<String>)>, inside: bool| inside || list.as_ref().is_none_or(|(items, _)| items.contains(&key));
        listed(&self.starred, within.starred) && listed(&self.workset, within.workset)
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
        lines.extend(item.todos.iter().map(|todo| format!("TODO {}", plain(model, todo))));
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
        todos[model.top(index)] += item.todos.len();
    }
    Badges { problems, todos }
}

/// The groups of the browser: the collections of the Product, each with its groups or its subfolders, its Features, then its own items,
/// those in no group, and the Contexts, each with its collections. The parts of an item, such as the steps of a use case and the rules
/// of an element, are on its page, and the Scenarios are the rows of their Features.
pub(super) fn groups(model: &Model) -> Vec<Group> {
    let mut rows: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, item) in model.items.iter().enumerate() {
        if !item.kind.is_part() && !item.is_element_rule() && !matches!(item.kind, Kind::Context | Kind::Scenario) {
            rows.entry(model.place_of(index)).or_default().push(index);
        }
    }
    COLLECTIONS.iter().filter_map(|name| collection_group(model, name, &rows)).collect()
}

/// A product in the tree, which has no row of its own: its groups, under the heading Products, each by its key, its product before
/// its path, `shop:actors/guests`; its own key, which a star on its Product page stars, shows it whole.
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
    let children: Vec<Group> = if path == "contexts" {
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
    } else {
        // The groups of its index, or its subfolders, as a folder has one or the other (Grouped-BR-3); then its Features in no group
        let mut children: Vec<Group> = index.map_or_else(Vec::new, |index| index.groups.iter().map(|group| group_node(model, group, rows)).collect());
        let mut subfolders: Vec<&str> =
            model.indexes.iter().map(|index| index.path.as_str()).filter(|other| other.rsplit_once('/').is_some_and(|(parent, _)| parent == path)).collect();
        // By their names, but the shared design system before the channels, as the format has them
        subfolders.sort_by_key(|subfolder| (*subfolder != "design/ds", natural(subfolder)));
        children.extend(subfolders.into_iter().filter_map(|subfolder| collection_group(model, subfolder, rows)));
        children.extend(feature_nodes(model, path));
        children
    };
    let own = rows.get(path).cloned().unwrap_or_default();
    if own.is_empty() && children.is_empty() && index.is_none() {
        return None;
    }
    let title = index.map_or_else(|| path.rsplit('/').next().unwrap_or(path).to_string(), |index| index.title.clone());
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

pub(super) fn find_group<'a>(groups: &'a [Group], key: &str) -> Option<&'a Group> {
    groups.iter().find_map(|group| if group.key == key { Some(group) } else { find_group(&group.children, key) })
}

pub(super) fn total(group: &Group) -> usize {
    group.rows.len() + group.children.iter().map(total).sum::<usize>()
}

/// The items of a group that the filter shows, and whether the group shows: with an item that shows, with its Context matching, or,
/// with no text, whole, as a group starred, with Starred only, or in the workset shown is; `within` such a group, every item matches.
pub(super) fn visible(view: &View, group: &Group, within: Within) -> (usize, bool) {
    let within = view.filter.inner(group, within);
    let matches = |index: usize| view.filter.matches(view.model, view.product, index, within);
    let mut count = group.rows.iter().filter(|&&index| matches(index)).count();
    let mut shown = count > 0 || group.head.is_some_and(matches) || view.filter.whole(within);
    for child in &group.children {
        let (more, child_shown) = visible(view, child, within);
        count += more;
        shown |= child_shown;
    }
    (count, shown)
}

/// The time of a build of the tree, logged when it is dropped, if it filters.
struct Timed(Instant, bool);

impl Drop for Timed {
    fn drop(&mut self) {
        if self.1 {
            tracing::info!("built the tree in {:.0} ms", self.0.elapsed().as_secs_f64() * 1000.0);
        }
    }
}

#[component]
pub(super) fn Browser() -> Element {
    let state = use_context::<State>();
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! { p { class: "status", "Reading..." } };
    };
    let page = state.page.read().clone();
    if hub.products.is_empty() && hub.workspace.is_none() {
        return rsx! { p { class: "status", "No product in this folder." } };
    }
    let stars = state.stars.read().clone();
    let star_groups = state.star_groups.read().clone();
    let starred_only = *state.starred_only.read();
    let by = *state.search_by.read();
    // The workset shown, whose items and groups the tree shows, with Starred only, if on
    let shown_set = state.worksets.read().shown().cloned();
    let filter = tree_filter(state);
    // How long the tree takes to build while it filters, in the log
    let _timed = Timed(Instant::now(), !filter.text.is_empty());
    // The lines found shown, SHOWN_LINES at most, counted as the rows are built, in the order of the tree
    LINES_LEFT.with(|left| left.set(SHOWN_LINES));
    LINES_HIDDEN.with(|hidden| hidden.set(0));
    let expanded = state.expanded.read().clone();
    let folded = state.folded.read().clone();
    // Every product of the hub, each a row of its own under Products, its collections under it
    let models: Vec<Arc<Model>> = hub.products.clone();
    let names: Vec<String> = models.iter().map(|model| name_of(model)).collect();
    let groups: Vec<Group> = models.iter().map(|model| product_group(model)).collect();
    let all_badges: Vec<Badges> = models.iter().map(|model| badges(model)).collect();
    let views: Vec<View> = (0..models.len())
        .map(|at| View {
            model: &models[at],
            product: &names[at],
            state,
            filter: &filter,
            page: &page,
            expanded: &expanded,
            folded: &folded,
            badges: &all_badges[at],
            stars: &stars,
            star_groups: &star_groups,
        })
        .collect();
    let filtering = filter.active();
    // The sections of the workspace show what matches the text of Names, and, with Starred only or a workset shown, what each holds,
    // the Library, a rule set, a rule, a deliverable, or a project, with what is under it
    let listed: Option<Vec<BTreeSet<String>>> = {
        let sets: Vec<BTreeSet<String>> = [&filter.starred, &filter.workset].into_iter().flatten().map(|(items, _)| hub_stars(items)).collect();
        (!sets.is_empty()).then_some(sets)
    };
    // The files of the projects that match: by names, those whose names hold the text; by contents, those whose text does, found so
    // far, the search running on threads of its own
    let file_found: Arc<crate::search::FileFound> = match by {
        SearchBy::Names => state.by_name.read().clone(),
        SearchBy::Contents => state.by_text.read().clone(),
    };
    let contents = by == SearchBy::Contents && !filter.text.is_empty();
    let hub_view = hub.workspace.as_ref().map(|workspace| HubView {
        workspace,
        state,
        page: &page,
        expanded: &expanded,
        text: if by == SearchBy::Names { filter.text.clone() } else { String::new() },
        stars: hub_stars(&stars),
        listed: listed.clone(),
        files: if filter.text.is_empty() { Arc::default() } else { file_found.clone() },
        contents,
    });
    // The count at the end of the box: the rows that match, by names; the matches and the items, by contents
    let mut rows = 0;
    let mut shown = false;
    for (view, group) in views.iter().zip(&groups) {
        let (more, any) = visible(view, group, Within::default());
        rows += more;
        shown |= any;
    }
    let hub_rows = hub_view.as_ref().map_or(0, HubView::matches);
    let (files, lines) = if hub_view.is_some() && !filter.text.is_empty() { (file_found.files(), file_found.lines()) } else { (0, 0) };
    shown |= hub_rows > 0 || files > 0;
    // With Starred only or a workset, what of the workspace each holds shows, the Library, a section, a deliverable, or a project
    shown |= hub_view.is_some() && filter.text.is_empty() && listed.as_ref().is_some_and(|sets| sets.iter().all(|set| !set.is_empty()));
    // The files counted apart, `+` when the search stopped at its limit
    let more = if file_found.capped { "+" } else { "" };
    let files_words = if files == 1 { "file" } else { "files" };
    let count = match by {
        SearchBy::Names if files > 0 => format!("{} · {files}{more} {files_words}", rows + hub_rows),
        SearchBy::Names => format!("{}", rows + hub_rows),
        SearchBy::Contents => {
            let matches: usize = filter.found.values().map(|found| found.values().map(|found| found.matches(&filter.text)).sum::<usize>()).sum();
            // The files of a workspace alone, as a product alone has no projects
            if hub_view.is_some() { format!("{matches} in {rows} items · {lines}{more} in {files} {files_words}") } else { format!("{matches} in {rows} items") }
        }
    };
    let mut search_by = state.search_by;
    // Collapse all, on the row of the hub: every row closed but the sections and the kinds of the Library, which keep how they are
    let collapse_all = move |_| {
        let mut open = state.expanded;
        open.write().retain(|key| key.starts_with(CLOSED));
    };
    let mut only = state.starred_only;
    let only_class = if starred_only { "toggle level star-only on" } else { "toggle level star-only" };
    let empty = filtering && !shown;
    let nothing_starred = stars.is_empty() && star_groups.is_empty();
    let empty_set = shown_set.as_ref().filter(|set| set.items.is_empty() && set.groups.is_empty()).map(|set| set.name.clone());
    // The folder icons, muted, or coloured by their realm, as an icon theme colours the types of files
    let tree_class = if state.settings.read().folder_icons == FolderIcons::Realm { "sh-tree tint" } else { "sh-tree" };
    let hub_name = hub.workspace.as_ref().map_or_else(
        || crate::ROOT.get().and_then(|root| root.file_name()).map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        |workspace| workspace.name.clone(),
    );
    let products_open = (filtering || !is_shut(&expanded, &section_key("Products"))) && !models.is_empty();
    // Collapse on the head of Products: every product and every group of one closed
    let products_fold = (products_open && !filtering).then(|| fold_button(state, &expanded, None, std::iter::once(PRODUCT_KEY.to_string()).chain(names.iter().map(|name| format!("{name}:"))).collect(), "Products")).flatten();
    let product_rows: Vec<Element> = if products_open { views.iter().zip(&groups).map(|(view, group)| product_row(view, group)).collect() } else { Vec::new() };
    let hub_sections: Vec<Element> = match (&hub_view, hub.workspace.as_ref()) {
        (Some(view), Some(workspace)) => {
            let mut found = Vec::new();
            if let Some(library) = &workspace.library {
                found.push(library_section(view, library));
            }
            found.push(deliverables_section(view));
            found.push(projects_section(view));
            found
        }
        _ => Vec::new(),
    };
    let hidden = LINES_HIDDEN.with(std::cell::Cell::get);
    rsx! {
        div { class: "tree-bar",
            button {
                class: "{only_class}",
                title: "Starred only: the items starred, and the groups starred, whole, with the groups that hold them",
                aria_label: "Starred only",
                onclick: move |_| only.set(!starred_only),
                {icon(if starred_only { "star-filled" } else { "star" })}
            }
            WorksetBar {}
        }
        // The search, under the worksets: by names, the filter, or by contents, the text of the items
        div { class: "sh-searchbar",
            div { class: "sh-seg", role: "group", aria_label: "Search by",
                button { class: if by == SearchBy::Names { "on" } else { "" }, onclick: move |_| search_by.set(SearchBy::Names), "Names" }
                button { class: if by == SearchBy::Contents { "on" } else { "" }, onclick: move |_| search_by.set(SearchBy::Contents), "Contents" }
            }
            SearchBox { count }
        }
        div { class: "{tree_class}",
            // The hub: its name, and Collapse all
            div { class: "sh-row hub", style: "padding-left: 4px",
                span { class: "fi", {icon("spec-hub")} }
                span { class: "nm", "Specifications Hub" }
                span { class: "hub-name", "{hub_name}" }
                span { class: "end",
                    button {
                        class: "sh-iconbtn collapse",
                        title: "Collapse all: every row closed, but the sections and the kinds of the Library",
                        aria_label: "Collapse all",
                        onclick: collapse_all,
                        {icon("collapse-all")}
                    }
                }
            }
            // The rows, which scroll alone, under the head of the side bar and the line of the hub
            div { class: "sh-tree-rows",
                if empty {
                    p { class: "sh-empty",
                        if let Some(set) = empty_set {
                            "{set} holds nothing yet: open an item, and right click {set} to add it."
                        } else if starred_only && nothing_starred {
                            "Nothing is starred yet: the star of a row, or of a group, stars it."
                        } else {
                            "Nothing matches."
                        }
                    }
                }
                if !models.is_empty() && (!filtering || rows > 0) {
                    div { class: "group",
                        {section_head(state, "Products", models.len(), products_open, None, false, rsx! { if let Some(fold) = products_fold { {fold} } {section_star(state, "Products", stars.contains(&format!("{HUB_STAR}{PRODUCTS}")))} })}
                        {product_rows.into_iter()}
                    }
                }
                {hub_sections.into_iter()}
                if hidden > 0 {
                    p { class: "sh-more", "{hidden} more lines found, not shown: a longer text finds fewer" }
                }
            }
        }
    }
}

/// The box of the search of the tree, a component of its own, so that a key typed draws it alone, and not the tree: its text, kept by
/// the input as typed, which a redraw never writes back, set by the window only when it clears it or switches Names and Contents; the
/// count of what the last search found; and the bar, while a search by contents runs, or the files are listed, as after opening.
#[component]
fn SearchBox(count: String) -> Element {
    let state = use_context::<State>();
    let by = *state.search_by.read();
    let mut text = if by == SearchBy::Names { state.filter } else { state.contents };
    let typed = text.read().clone();
    let searched = typed.to_lowercase();
    let contents = by == SearchBy::Contents;
    let workspace = state.hub.read().as_ref().is_some_and(|hub| hub.workspace.is_some());
    let items_running = contents && !searched.is_empty() && *state.found_for.read() != searched;
    let files_running = contents && !searched.is_empty() && workspace && state.by_text.read().text != searched;
    let busy = *state.listing.read() || items_running || files_running;
    let placeholder = if by == SearchBy::Names { "Find items, rules, and files by name" } else { "Search the text of the items and the files" };
    // Cleared by the window: the signal, and the input, which keeps what was typed until told
    let clear = move || {
        text.set(String::new());
        let _ = document::eval("const input = document.getElementById('tree-search'); if (input) { input.value = ''; }");
    };
    let mut on_escape = clear;
    let mut on_clear = clear;
    rsx! {
        label { class: if typed.is_empty() { "sh-find" } else { "sh-find has" },
            {icon("filter")}
            input {
                // A new input for each switch of Names and Contents, which starts with the text of its search
                key: "{by:?}",
                id: "tree-search",
                r#type: "text",
                autocomplete: "off",
                spellcheck: "false",
                "writingsuggestions": "false",
                placeholder: "{placeholder}",
                initial_value: "{typed}",
                oninput: move |event| text.set(event.value()),
                onkeydown: move |event| {
                    if event.key() == Key::Escape {
                        on_escape();
                    }
                },
            }
            if busy {
                span { class: "sh-busy", role: "progressbar", aria_label: "Searching" }
            }
            if !typed.is_empty() {
                span { class: "n", "{count}" }
                button { class: "sh-iconbtn x", title: "Clear", onclick: move |_| on_clear(), {icon("close")} }
            }
        }
    }
}

/// The lines found that the tree shows at most, so that a short text, which finds thousands, builds it fast; the rest counted in a row
/// at its end.
const SHOWN_LINES: usize = 256;

thread_local! {
    /// The lines found that the tree being built may still show, and those it left out, reset as the tree begins.
    static LINES_LEFT: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) };
    static LINES_HIDDEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether a line found is shown, the next of the tree being built, or counted as left out.
pub(super) fn take_line() -> bool {
    LINES_LEFT.with(|left| {
        if left.get() > 0 {
            left.set(left.get() - 1);
            true
        } else {
            LINES_HIDDEN.with(|hidden| hidden.set(hidden.get() + 1));
            false
        }
    })
}

/// A product, a row of its own under Products: its tile, its title, its count, and its star; open, its collections, then its glossary;
/// a click opens its Product page.
pub(super) fn product_row(view: &View, group: &Group) -> Element {
    let state = view.state;
    let model = view.model;
    let filtering = view.filter.active();
    let (count, shown) = if filtering { visible(view, group, Within::default()) } else { (total(group), true) };
    if !shown {
        return rsx! {};
    }
    let key = group.key.clone();
    let toggle = key.clone();
    let open = filtering || view.expanded.contains(&key);
    let within = view.filter.inner(group, Within::default());
    let target = Page::Product(view.product.to_string());
    let selected = if *view.page == target { " sel" } else { "" };
    let title = product_title(model);
    let starred = view.star_groups.contains(&key);
    let twisty = if open { "twisty-open" } else { "twisty" };
    let glossary = (open && !filtering).then(|| glossary_row(model, state, view.page)).flatten();
    let controls = consume_context::<Controls>();
    let pointed = target.clone();
    let (todos, problems) = (model.todo_count(), model.problems.len());
    let (todo_product, problem_product) = (view.product.to_string(), view.product.to_string());
    let fold = (!filtering && open).then(|| fold_button(state, view.expanded, Some(key.clone()), vec![format!("{}:", view.product)], &title)).flatten();
    rsx! {
        div { key: "{key}", class: "group",
            div {
                class: "sh-row cat product{selected}",
                style: "padding-left: 16px",
                onclick: move |event| state.click(&event, target.clone()),
                oncontextmenu: move |event| row_context(controls, event, pointed.clone()),
                span {
                    class: "tw",
                    onclick: move |event| {
                        event.stop_propagation();
                        state.toggle(&toggle);
                    },
                    {icon(twisty)}
                }
                span { class: "sh-kind product", title: "Product", "PRD" }
                span { class: "nm pri", "{title}" }
                span { class: "end",
                    if todos > 0 {
                        span {
                            class: "sh-count warning mark",
                            title: "{todos} open questions: a click lists them in the panel",
                            onclick: move |event| {
                                event.stop_propagation();
                                show_in_panel(state, Tab::Todo, &todo_product);
                            },
                            "?{todos}"
                        }
                    }
                    if problems > 0 {
                        span {
                            class: "sh-count danger mark",
                            title: "{problems} problems: a click lists them in the panel",
                            onclick: move |event| {
                                event.stop_propagation();
                                show_in_panel(state, Tab::Problems, &problem_product);
                            },
                            "!{problems}"
                        }
                    }
                    span { class: "sh-count", "{count}" }
                    if let Some(fold) = fold { {fold} }
                    {star_button(state, Star::Group(key.clone()), &title, starred)}
                }
            }
            if open {
                for child in group.children.iter() {
                    {group_view(view, child, 2, within)}
                }
                if let Some(glossary) = glossary { {glossary} }
            }
        }
    }
}

/// The row of the glossary of a product, if it has one: its tile, its title, the count of the open questions of its terms, if any, as an
/// item has it, and the count of its terms; a click opens its page.
pub(super) fn glossary_row(model: &Model, state: State, page: &Page) -> Option<Element> {
    let glossary = model.glossary.as_ref()?;
    let count = glossary.terms.len();
    let todos: usize = glossary.terms.iter().map(|term| term.todos.len()).sum();
    let target = collection_page_of(model, GLOSSARY);
    let selected = if *page == target { " sel" } else { "" };
    let controls = consume_context::<Controls>();
    let pointed = target.clone();
    Some(rsx! {
        div { key: "{GLOSSARY}", class: "group",
            div {
                class: "sh-row cat glossary{selected}",
                style: "padding-left: 28px",
                title: "The important terms of the specification that its model does not define, by the context they belong to",
                onclick: move |event| state.click(&event, target.clone()),
                oncontextmenu: move |event| row_context(controls, event, pointed.clone()),
                span { class: "tw" }
                {glossary_tile()}
                span { class: "nm pri", "Glossary" }
                span { class: "end",
                    if todos > 0 { span { class: "sh-count warning", title: "open questions, the // TODO marks", "{todos}" } }
                    span { class: "sh-count", "{count}" }
                }
            }
        }
    })
}

/// The kind tile of the glossary, which is no item.
pub(super) fn glossary_tile() -> Element {
    rsx! {
        span { class: "sh-kind product", title: "Glossary", "GL" }
    }
}

/// The title of a product, as its README gives it, or the name of its folder.
pub(super) fn product_title(model: &Model) -> String {
    model.product.as_ref().map_or_else(|| name_of(model), |product| product.title.clone())
}

/// A group: its head, with its star, an arrow that opens or closes it, and its title, which opens its page; when open, its groups,
/// then its items. `within` a group starred, with Starred only, or in the workset shown, the group keeps its own state, open or closed.
pub(super) fn group_view(view: &View, group: &Group, depth: usize, within: Within) -> Element {
    let model = view.model;
    let state = view.state;
    let filtering = view.filter.active();
    let (count, shown) = if filtering { visible(view, group, within) } else { (total(group), true) };
    if !shown {
        return rsx! {};
    }
    // With a text, every group with a match opens; with Starred only, or a workset shown, the groups down to what they show, and the
    // group that shows whole itself
    let listing = (view.filter.starred.is_some() && !within.starred) || (view.filter.workset.is_some() && !within.workset);
    let open = if !view.filter.text.is_empty() || listing { true } else { view.expanded.contains(&group.key) };
    let inner = view.filter.inner(group, within);
    let starred = view.star_groups.contains(&group.key);
    let fold = (!filtering && open).then(|| fold_button(state, view.expanded, Some(group.key.clone()), vec![format!("{}/", group.key)], &group.title)).flatten();
    let key = group.key.clone();
    let toggle = group.key.clone();
    let title = group.title.clone();
    // A Context opens its page, and a folder, a group, or a Feature its own
    let target = match group.head {
        Some(head) => page_of(model, head),
        None => Page::Collection(group.key.clone()),
    };
    let selected = if *view.page == target { " sel" } else { "" };
    let status = group.head.and_then(|head| model.items[head].status()).unwrap_or_default().to_string();
    let tone = tone(&status);
    let twisty = if open { "twisty-open" } else { "twisty" };
    let indent = 4 + depth * 12;
    let rows: Vec<usize> = group.rows.iter().copied().filter(|&index| view.filter.matches(model, view.product, index, inner)).collect();
    // A Context is marked by its kind tile, a Feature by its own, and a folder or a group by the icon of a folder
    let mark = match (group.head, group.feature) {
        (Some(head), _) => kind_tile(model, head, false),
        (None, Some(_)) => feature_tile(),
        (None, None) => rsx! { span { class: "fi product", {icon(folder_icon(hub::split(&group.key).1))} } },
    };
    let name_class = if group.head.is_some() { "nm pri context" } else { "nm pri" };
    let controls = consume_context::<Controls>();
    let pointed = target.clone();
    rsx! {
        div { key: "{key}", class: "group",
            div {
                class: "sh-row cat{selected}",
                style: "padding-left: {indent}px",
                onclick: move |event| state.click(&event, target.clone()),
                oncontextmenu: move |event| row_context(controls, event, pointed.clone()),
                span {
                    class: "tw",
                    onclick: move |event| {
                        event.stop_propagation();
                        state.toggle(&toggle);
                    },
                    {icon(twisty)}
                }
                {mark}
                span { class: "{name_class}", "{title}" }
                span { class: "end",
                    if !status.is_empty() { span { class: "sh-dot {tone}", title: "{status}" } }
                    span { class: "sh-count", "{count}" }
                    if let Some(fold) = fold { {fold} }
                    {star_button(state, Star::Group(group.key.clone()), &group.title, starred)}
                }
            }
            if open {
                for child in group.children.iter() {
                    {group_view(view, child, depth + 1, inner)}
                }
                if !rows.is_empty() {
                    ul { class: "rows",
                        for index in rows {
                            {row(view, index, depth + 1)}
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn row(view: &View, index: usize, depth: usize) -> Element {
    let state = view.state;
    let item = &view.model.items[index];
    // The row shows the qualified ID, but an item of the design its own, as its folder names its channel; its page, its star, and its
    // fold are by its key, its product before it
    let qid = if item.kind.is_design() { item.id.clone() } else { item.qid.clone() };
    let key = key_of(view.model, index);
    let open = Page::Item(key.clone());
    let selected = if *view.page == open { " sel" } else { "" };
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let tone = tone(&status);
    let problems = view.badges.problems[index];
    let todos = view.badges.todos[index];
    let starred = view.stars.contains(&key);
    let indent = 4 + depth * 12;
    // By contents, the lines that match go under the row, and its twisty folds them; the matches in its ID and name are its own
    let text = view.filter.text.clone();
    let found = match view.filter.by {
        SearchBy::Contents if !text.is_empty() => view.filter.found_in(view.product, index).cloned(),
        _ => None,
    };
    let matches = found.as_ref().map_or(0, |found| found.matches(&text));
    let lines = found.map(|found| found.lines).unwrap_or_default();
    let folded = view.folded.contains(&key);
    let twisty = if folded { "twisty" } else { "twisty-open" };
    let fold = key.clone();
    let mut folds = state.folded;
    let in_row = view.filter.found_in(view.product, index).map_or(0, |found| found.in_row);
    let controls = consume_context::<Controls>();
    let pointed = open.clone();
    // Its lines, unless folded, as many as the tree still shows, each with the how-manyeth match it starts at
    let mut nth = in_row;
    let line_rows: Vec<Element> = if folded {
        Vec::new()
    } else {
        lines
            .iter()
            .filter_map(|line| {
                let at = nth;
                nth += occurrences(line, &text);
                take_line().then(|| hit_row(state, &key, line, &text, at, indent + 12))
            })
            .collect()
    };
    rsx! {
        li {
            key: "{key}",
            class: "sh-row{selected}",
            style: "padding-left: {indent}px",
            title: "{name}",
            onclick: move |event| state.click(&event, open.clone()),
            oncontextmenu: move |event| row_context(controls, event, pointed.clone()),
            span {
                class: "tw",
                onclick: move |event| {
                    event.stop_propagation();
                    let mut folds = folds.write();
                    if !folds.remove(&fold) {
                        folds.insert(fold.clone());
                    }
                },
                if !lines.is_empty() { {icon(twisty)} }
            }
            {kind_tile(view.model, index, false)}
            span { class: "id", {highlighted(&qid, &text)} }
            span { class: "nm", {highlighted(&name, &text)} }
            span { class: "end",
                if matches > 0 { span { class: "sh-count", title: "matches", "{matches}" } }
                if problems > 0 { span { class: "sh-count danger", title: "problems", "{problems}" } }
                if todos > 0 { span { class: "sh-count warning", title: "open questions, the // TODO marks", "{todos}" } }
                if !status.is_empty() { span { class: "sh-dot {tone}", title: "{status}" } }
                {star_button(state, Star::Item(key.clone()), &qid, starred)}
            }
        }
        {line_rows.into_iter()}
    }
}

/// A line of an item that matches the search by contents, under its row: a click opens the item, with the match selected, the
/// how-manyeth on its page.
pub(super) fn hit_row(state: State, key: &str, line: &str, text: &str, nth: usize, indent: usize) -> Element {
    let open = Page::Item(key.to_string());
    let search = text.to_string();
    let shown = excerpt(line, text);
    rsx! {
        li {
            key: "{key}#{nth}",
            class: "sh-row hit",
            style: "padding-left: {indent}px",
            title: "{line}",
            onclick: move |_| {
                state.unfold_page(&open);
                state.open(open.clone());
                select_on_page(&search, nth);
            },
            span { class: "tw" }
            span { class: "ln", {highlighted(&shown, text)} }
        }
    }
}

/// Collapse on a row, shown while the mouse is over it: closes the row, `own`, and every row under it, those whose keys begin with
/// one of `under`; none when no row under it is open, as its twisty then does the same.
pub(super) fn fold_button(state: State, expanded: &HashSet<String>, own: Option<String>, under: Vec<String>, name: &str) -> Option<Element> {
    let open_under = expanded.iter().any(|key| !key.starts_with(CLOSED) && Some(key) != own.as_ref() && under.iter().any(|start| key.starts_with(start.as_str())));
    if !open_under {
        return None;
    }
    let label = format!("Collapse {name}: it and every row under it closed");
    Some(rsx! {
        button {
            class: "sh-iconbtn sh-fold",
            title: "{label}",
            aria_label: "{label}",
            onclick: move |event| {
                event.stop_propagation();
                state.collapse(own.as_deref(), &under);
            },
            {icon("collapse-all")}
        }
    })
}

/// The star of an item or of a group, named in its label: filled in `star` when it is starred, and an outline, shown to star it while
/// the mouse is over a row or the head of a group.
pub(super) fn star_button(state: State, star: Star, name: &str, starred: bool) -> Element {
    let (class, label) = if starred { ("sh-star on", format!("Unstar {name}")) } else { ("sh-star", format!("Star {name}")) };
    let shape = if starred { "star-filled" } else { "star" };
    rsx! {
        button {
            class: "{class}",
            title: "{label}",
            aria_label: "{label}",
            onclick: move |event| {
                event.stop_propagation();
                state.toggle_star(&star);
            },
            {icon(shape)}
        }
    }
}

/// The colour of a status, in the design system's words: approved and verified a success, proposed an information, deferred muted, as
/// the item waits and is no warning, rejected a danger; the verdict of a review and the ending of a path likewise, pass and success a
/// success, fail a danger; anything else, such as the ending back, neutral; a status is always shown with its word, in a badge or the
/// title of a dot.
pub(super) fn tone(status: &str) -> &'static str {
    match status {
        "approved" | "verified" | "pass" | "success" => "success",
        "proposed" => "info",
        "deferred" => "muted",
        "rejected" | "fail" => "danger",
        _ => "",
    }
}

/// The letters of the kind tile of an item, the colour of its realm being the product's: the codes of the design system, e.g. `UC`, `E`,
/// `CTX`, and short ones of their own for the kinds it does not name, e.g. `SH` for a Stakeholder.
pub(super) fn kind_code(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    let code = match item.kind {
        Kind::Stakeholder => "SH",
        Kind::ExternalSpec => "ES",
        Kind::Origin => "ORG",
        Kind::ProductGoal => "G",
        Kind::ProductNonGoal => "NG",
        Kind::Role => "RL",
        Kind::RoleGroup => "RG",
        Kind::ExternalSystem => "SYS",
        Kind::Actor => "A",
        Kind::Channel => "CH",
        Kind::Variation => "VAR",
        Kind::ModelElement => return element_code(item.element_type()),
        Kind::BusinessRule => "BR",
        Kind::ProductRequirement | Kind::UCRequirement => "R",
        Kind::AccessRule => "AR",
        Kind::EntityGrant => "GR",
        Kind::ChannelGrant => "CG",
        Kind::Knowledge => "KB",
        Kind::UseCase => "UC",
        Kind::Path => "PTH",
        Kind::ActionStep | Kind::ReferenceStep => "STP",
        Kind::Context => "CTX",
        Kind::Review => "RV",
        Kind::Scenario => "SC",
        Kind::Shell => "SHL",
        Kind::InteractionContext => "IC",
        Kind::Component => "CMP",
    };
    code.to_string()
}

/// The letters of a model element by its type: `E` an Entity, `VO` a ValueObject, and the capitals of any other type, e.g. `DE` a
/// DomainEvent, or its first two letters.
pub(super) fn element_code(element_type: Option<&str>) -> String {
    match element_type {
        Some("Entity") => "E".to_string(),
        Some("ValueObject") => "VO".to_string(),
        Some("Lookup") => "LK".to_string(),
        Some(other) => {
            let capitals: String = other.chars().filter(char::is_ascii_uppercase).collect();
            if capitals.len() >= 2 { capitals } else { other.chars().take(2).collect::<String>().to_uppercase() }
        }
        None => "ME".to_string(),
    }
}

/// The kind tile of an item, before its ID in every row, tab, link, and chip; large in the head of its page.
pub(super) fn kind_tile(model: &Model, index: usize, large: bool) -> Element {
    let code = kind_code(model, index);
    let title = type_of(model, index);
    let class = if large { "sh-kind product lg" } else { "sh-kind product" };
    rsx! {
        span { class: "{class}", title: "{title}", "{code}" }
    }
}

/// The kind tile of a Feature, a `.feature` file of Scenarios, which is no item.
pub(super) fn feature_tile() -> Element {
    rsx! {
        span { class: "sh-kind product", title: "Feature", "FT" }
    }
}

/// The type of an item as a row shows it: the type of a ModelElement, e.g. Entity, and the kind of any other item, e.g. Role.
pub(super) fn type_of(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    match (item.kind, item.element_type()) {
        (Kind::ModelElement, Some(element_type)) => element_type.to_string(),
        (kind, _) => kind.name().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn element_codes() {
        assert_eq!(element_code(Some("Entity")), "E");
        assert_eq!(element_code(Some("ValueObject")), "VO");
        assert_eq!(element_code(Some("DomainEvent")), "DE");
        assert_eq!(element_code(Some("Enum")), "EN");
        assert_eq!(element_code(Some("Lookup")), "LK");
        assert_eq!(element_code(Some("EntityGroup")), "EG");
        assert_eq!(element_code(None), "ME");
    }

    /// The statuses of the format, the verdicts of a review, and the endings of a path, each in its colour; deferred muted, and no
    /// status of an older format, such as in review, coloured
    #[test]
    fn tones() {
        let tones: Vec<&str> = ["approved", "proposed", "deferred", "rejected"].into_iter().map(tone).collect();
        assert_eq!(tones, ["success", "info", "muted", "danger"]);
        assert_eq!(["pass", "fail"].map(tone), ["success", "danger"]);
        assert_eq!(["success", "fail", "back"].map(tone), ["success", "danger", ""]);
        assert_eq!(tone("verified"), "success");
        assert_eq!(["in progress", "in review", ""].map(tone), ["", "", ""]);
    }
}
