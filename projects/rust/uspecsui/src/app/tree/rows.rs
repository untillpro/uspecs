//! The rows of the tree: a product, its glossary, a group, an item, and a line found, with their buttons; and the tiles and the
//! tones of the kinds and the statuses.

use super::*;

/// A product, a row of its own under Products: its tile, its title, its count, and its star; open, its collections, then its glossary;
/// a click opens its Product page.
pub(in crate::app) fn product_row(view: &View, group: &Group) -> Element {
    let state = view.state;
    let model = view.model;
    let filtering = view.filter.active();
    let Visible { items: count, shown, .. } = if filtering { visible(view, group, Within::default()) } else { Visible { items: total(group), groups: 0, shown: true } };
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
    let (todos, problems) = (product_todos(model), product_problems(model).len());
    // What its lines in the panel start with
    let spec = state.hub.peek().as_ref().map_or_else(String::new, |hub| spec_name(hub, "product", view.product));
    let fold = (!filtering && open).then(|| fold_button(state, view.expanded, Some(key.clone()), vec![format!("{}:", view.product)], false, &title)).flatten();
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
                        {question_count(state, todos, &spec)}
                    }
                    if problems > 0 {
                        {problem_count(state, problems, &spec)}
                    }
                    span { class: "sh-count", "{count}" }
                    if let Some(fold) = fold { {fold} }
                    {star_button(state, Star::Group(key.clone()), &title, starred)}
                }
            }
            if open {
                for child in group.children.iter().filter(|child| group_shown(view, child, within)) {
                    {group_view(view, child, 2, within)}
                }
                if let Some(glossary) = glossary { {glossary} }
            }
        }
    }
}

/// The count of the open questions of a row of the tree, `?2`: a click lists them in the panel, whose filter names `spec`, what their
/// lines start with.
pub(in crate::app) fn question_count(state: State, count: usize, spec: &str) -> Element {
    let spec = spec.to_string();
    rsx! {
        span {
            class: "sh-count warning mark",
            title: "{count} open questions: a click lists them in the panel",
            onclick: move |event| {
                event.stop_propagation();
                show_in_panel(state, Tab::Todo, &spec);
            },
            "?{count}"
        }
    }
}

/// The row of the glossary of a product, if it has one: its tile, its title, the count of the open questions of its terms, if any, as an
/// item has it, and the count of its terms; a click opens its page.
pub(in crate::app) fn glossary_row(model: &Model, state: State, page: &Page) -> Option<Element> {
    let glossary = model.glossary.as_ref()?;
    let count = glossary.terms.len();
    let todos: usize = glossary.terms.iter().map(|term| term.questions.iter().filter(|question| !question.decided()).count()).sum();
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
                    if todos > 0 { span { class: "sh-count warning", title: "open questions, but the decisions", "{todos}" } }
                    span { class: "sh-count", "{count}" }
                }
            }
        }
    })
}

/// The kind tile of the glossary, which is no item.
pub(in crate::app) fn glossary_tile() -> Element {
    rsx! {
        span { class: "sh-kind product", title: "Glossary", "GL" }
    }
}

/// The title of a product, as its README gives it, or the name of its folder.
pub(in crate::app) fn product_title(model: &Model) -> String {
    model.product.as_ref().map_or_else(|| name_of(model), |product| product.title.clone())
}

/// Whether a group shows, with no filter or with a match in it: the rows of the groups that do not are left out of the list of their
/// siblings, and not drawn as nothing, as the groups drawn are keyed and Dioxus allows no list that mixes keyed and unkeyed nodes.
pub(in crate::app) fn group_shown(view: &View, group: &Group, within: Within) -> bool {
    !view.filter.active() || visible(view, group, within).shown
}

/// A group: its head, with its star, an arrow that opens or closes it, and its title, which opens its page; when open, its groups,
/// then its items, then the shared folder of its collection, if any. `within` a group starred, with Starred only, or in the workset shown, the group keeps its own state, open or closed.
pub(in crate::app) fn group_view(view: &View, group: &Group, depth: usize, within: Within) -> Element {
    let model = view.model;
    let state = view.state;
    let filtering = view.filter.active();
    let Visible { items: count, shown, .. } = if filtering { visible(view, group, within) } else { Visible { items: total(group), groups: 0, shown: true } };
    if !shown {
        return rsx! {};
    }
    // With a text, every group with a match opens; with Starred only, or a workset shown, the groups down to what they show, and the
    // group that shows whole itself
    let listing = (view.filter.starred.is_some() && !within.starred) || (view.filter.workset.is_some() && !within.workset);
    let open = if !view.filter.text.is_empty() || listing { true } else { view.expanded.contains(&group.key) };
    let inner = view.filter.inner(group, within);
    let starred = view.star_groups.contains(&group.key);
    let key = group.key.clone();
    let toggle = group.key.clone();
    let title = group.title.clone();
    // A Context opens its page, and a folder, a group, or a Feature its own
    let target = match group.head {
        Some(head) => page_of(model, head),
        None => Page::Collection(group.key.clone()),
    };
    let selected = if *view.page == target { " sel" } else { "" };
    // A group of the components of a design system opens the page of the design system at its group, as its section Components heads it
    let product = name_of(model);
    let reach = group.head.is_none().then(|| components_group(model, hub::split(&group.key).1)).flatten().map(|(system, name)| (format!("{product}:{system}"), name));
    let status = group.head.and_then(|head| model.items[head].status()).unwrap_or_default().to_string();
    let tone = tone(&status);
    let twisty = if open { "twisty-open" } else { "twisty" };
    let indent = 4 + depth * 12;
    // The rows of its items, and the Collapse of an element of a model with an element open under it, as a group has one
    let shut = |index: usize| is_shut(view.expanded, &key_of(model, index));
    let whole = !filtering || view.filter.whole(inner);
    let rows = shown_rows(model, &group.rows, whole, |index| view.filter.matches(model, view.product, index, inner), shut);
    let open_under = |index: usize| rows.iter().any(|&(other, under)| under == Under::Open && model.over(other).contains(&index));
    let folds: Vec<Option<Element>> = rows.iter().map(|&(index, under)| (under == Under::Open && open_under(index)).then(|| parts_fold(view, &group.rows, index))).collect();
    let parts_open = rows.iter().any(|&(_, under)| under == Under::Open);
    let fold = (!filtering && open).then(|| fold_button(state, view.expanded, Some(group.key.clone()), vec![format!("{}/", group.key)], parts_open, &group.title)).flatten();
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
                onclick: move |event| match &reach {
                    Some((system, name)) => open_group(state, &event, Page::Collection(system.clone()), system, name),
                    None => state.click(&event, target.clone()),
                },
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
                for child in group.children.iter().filter(|child| !is_shared(child) && group_shown(view, child, inner)) {
                    {group_view(view, child, depth + 1, inner)}
                }
                if !rows.is_empty() {
                    ul { class: "rows",
                        for ((index, under), fold) in rows.into_iter().zip(folds) {
                            {row(view, index, depth + 1 + model.over(index).len(), under, fold)}
                        }
                    }
                }
                for child in group.children.iter().filter(|child| is_shared(child) && group_shown(view, child, inner)) {
                    {group_view(view, child, depth + 1, inner)}
                }
            }
        }
    }
}

/// Whether a group is a shared folder, of any product.
fn is_shared(group: &Group) -> bool {
    shared_folder(hub::split(&group.key).1).is_some()
}

/// The row of an item, an element of a model with its parts under it having an arrow before its tile, which opens and closes them, and
/// the Collapse of these, if one of them is open.
pub(in crate::app) fn row(view: &View, index: usize, depth: usize, under: Under, collapse: Option<Element>) -> Element {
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
    // The arrow folds the lines found, if any, else the parts under it, which the filter keeps open
    let has_lines = !lines.is_empty();
    let twisty = match under {
        _ if has_lines => Some(if folded { "twisty" } else { "twisty-open" }),
        Under::Nothing => None,
        Under::Closed => Some("twisty"),
        Under::Open | Under::Filtered => Some("twisty-open"),
    };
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
                take_line().then(|| hit_row(state, &key, Page::Item(key.clone()), line, &text, at, indent + 12))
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
                    if has_lines {
                        let mut folds = folds.write();
                        if !folds.remove(&fold) {
                            folds.insert(fold.clone());
                        }
                    } else if matches!(under, Under::Open | Under::Closed) {
                        state.toggle(&format!("{CLOSED}{fold}"));
                    }
                },
                if let Some(twisty) = twisty { {icon(twisty)} }
            }
            {kind_tile(view.model, index, false)}
            span { class: "id", {highlighted(&qid, &text)} }
            span { class: "nm", {highlighted(&name, &text)} }
            span { class: "end",
                if let Some(collapse) = collapse { {collapse} }
                if matches > 0 { span { class: "sh-count", title: "matches", "{matches}" } }
                if problems > 0 { span { class: "sh-count danger", title: "format errors", "{problems}" } }
                if todos > 0 { span { class: "sh-count warning", title: "open questions, but the decisions", "{todos}" } }
                {contradicts_sign(view.model, index)}
                {item_sign(view.model, index)}
                if !status.is_empty() { span { class: "sh-dot {tone}", title: "{status}" } }
                {star_button(state, Star::Item(key.clone()), &qid, starred)}
            }
        }
        {line_rows.into_iter()}
    }
}

/// A line of an item, or of a file of the specifications hub, that matches the search by contents, under its row: a click opens its page,
/// `open`, with the match selected, the how-manyeth on it.
pub(in crate::app) fn hit_row(state: State, key: &str, open: Page, line: &str, text: &str, nth: usize, indent: usize) -> Element {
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

/// The Collapse of an element of a model: it and every element under it closed, of the rows of its group.
fn parts_fold(view: &View, rows: &[usize], index: usize) -> Element {
    let (state, model) = (view.state, view.model);
    let wholes: HashSet<usize> = rows.iter().flat_map(|&row| model.over(row)).filter(|&over| over == index || model.over(over).contains(&index)).collect();
    let keys: Vec<String> = wholes.into_iter().map(|whole| key_of(model, whole)).collect();
    collapse_button(&model.items[index].qid, move || state.shut(keys.clone()))
}

/// Whether the key of a row is one of those given, or under one: a key that ends with its separator is of all that begins with it, and
/// any other of itself and of what follows it after a separator, so that `project/kitchen` is not `project/kitchen-web` too.
pub(in crate::app) fn is_under(key: &str, under: &[String]) -> bool {
    under.iter().any(|start| key.strip_prefix(start.as_str()).is_some_and(|rest| rest.is_empty() || start.ends_with(['/', ':']) || rest.starts_with(['/', ':'])))
}

/// Collapse on a row, shown while the mouse is over it: closes the row, `own`, and every row under it, those of `under`, see
/// [`is_under`]; none when no row under it is open, nor, as `parts_open` says, an element of a model with its parts, as its twisty then
/// does the same.
pub(in crate::app) fn fold_button(state: State, expanded: &HashSet<String>, own: Option<String>, under: Vec<String>, parts_open: bool, name: &str) -> Option<Element> {
    let open_under = parts_open
        || expanded.iter().any(|key| !key.starts_with(CLOSED) && Some(key) != own.as_ref() && is_under(key, &under));
    if !open_under {
        return None;
    }
    Some(collapse_button(name, move || state.collapse(own.as_deref(), &under)))
}

fn collapse_button(name: &str, mut collapse: impl FnMut() + 'static) -> Element {
    let label = format!("Collapse {name}: it and every row under it closed");
    rsx! {
        button {
            class: "sh-iconbtn sh-fold",
            title: "{label}",
            aria_label: "{label}",
            onclick: move |event| {
                event.stop_propagation();
                collapse();
            },
            {icon("collapse-all")}
        }
    }
}

/// The star of an item or of a group, named in its label: filled in `star` when it is starred, and an outline, shown to star it while
/// the mouse is over a row or the head of a group.
pub(in crate::app) fn star_button(state: State, star: Star, name: &str, starred: bool) -> Element {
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
/// the item waits and is no warning, rejected a danger; the ending of a path likewise, success a success, fail a danger; anything else,
/// such as the ending back, neutral; a status is always shown with its word, in a badge or the title of a dot.
pub(in crate::app) fn tone(status: &str) -> &'static str {
    match status {
        "approved" | "verified" | "success" => "success",
        "proposed" => "info",
        "deferred" => "muted",
        "rejected" | "fail" => "danger",
        _ => "",
    }
}

/// The letters of the kind tile of an item, the colour of its realm being the product's: the codes of the design system, e.g. `UC`, `E`,
/// `CTX`, and short ones of their own for the kinds it does not name, e.g. `SH` for a Stakeholder.
pub(in crate::app) fn kind_code(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    let code = match item.kind {
        Kind::Stakeholder => "SH",
        Kind::TargetGroup => "TG",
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
        Kind::Scenario => "SC",
        Kind::InteractionContext => "IC",
        Kind::Component => "CMP",
    };
    code.to_string()
}

/// The letters of a model element by its type: `E` an Entity, `VO` a ValueObject, and the capitals of any other type, e.g. `DE` a
/// DomainEvent, or its first two letters.
pub(in crate::app) fn element_code(element_type: Option<&str>) -> String {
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
pub(in crate::app) fn kind_tile(model: &Model, index: usize, large: bool) -> Element {
    let code = kind_code(model, index);
    let title = type_of(model, index);
    let class = if large { "sh-kind product lg" } else { "sh-kind product" };
    rsx! {
        span { class: "{class}", title: "{title}", "{code}" }
    }
}

/// The kind tile of a Feature, a `.feature` file of Scenarios, which is no item.
pub(in crate::app) fn feature_tile() -> Element {
    rsx! {
        span { class: "sh-kind product", title: "Feature", "FT" }
    }
}

/// The type of an item as a row shows it: the type of a ModelElement, e.g. Entity, and the kind of any other item, e.g. Role.
pub(in crate::app) fn type_of(model: &Model, index: usize) -> String {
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
    fn a_row_is_under_its_own_keys_alone() {
        let under = ["@ws:project/kitchen".to_string(), "@ws:project/shop/".to_string(), "crm:".to_string()];
        for key in ["@ws:project/kitchen", "@ws:project/kitchen/architecture", "@ws:project/shop/rules", "crm:goals"] {
            assert!(is_under(key, &under), "{key}");
        }
        for key in ["@ws:project/kitchen-web", "@ws:project/kitchen-web/rules", "@ws:project/shop", "crm-old:goals"] {
            assert!(!is_under(key, &under), "{key}");
        }
    }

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

    /// The statuses of the format and the endings of a path, each in its colour; deferred muted, and no
    /// status of an older format, such as in review, coloured
    #[test]
    fn tones() {
        let tones: Vec<&str> = ["approved", "proposed", "deferred", "rejected"].into_iter().map(tone).collect();
        assert_eq!(tones, ["success", "info", "muted", "danger"]);
        assert_eq!(["success", "fail", "back"].map(tone), ["success", "danger", ""]);
        assert_eq!(tone("verified"), "success");
        assert_eq!(["in progress", "in review", ""].map(tone), ["", "", ""]);
    }
}
