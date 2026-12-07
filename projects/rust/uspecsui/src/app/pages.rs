//! The pages: the Product page, the page of a folder, of a group, or of a Feature, and the page of an item, with its parts and its
//! links.

use super::*;

#[component]
pub(super) fn PageView() -> Element {
    let state = use_context::<State>();
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! { p { class: "status", "Reading the specification..." } };
    };
    // A page is drawn from the model of its product; a page whose product is gone shows the first product
    let page = state.page.read().clone();
    let local = match &page {
        Page::Product(_) => "",
        Page::Item(key) | Page::Collection(key) => hub::split(key).1,
    };
    let Some(model) = shown_product(&hub, &page).cloned() else {
        return rsx! { p { class: "status", "No product in this folder." } };
    };
    match &page {
        Page::Product(_) => home(&model, state, None),
        Page::Item(_) => match model.by_qid.get(local) {
            Some(&index) => item_page(&model, state, index),
            // --open takes the path of a folder, a group, or a Feature too, e.g. `shop:actors/guests` or `shop:normative/pos`
            None if find_group(&groups(&model), local).is_some() => collection_page(&model, state, local),
            None if local == GLOSSARY && model.glossary.is_some() => rsx! { GlossaryPage { product: name_of(&model) } },
            None => home(&model, state, Some(local)),
        },
        Page::Collection(_) if local == GLOSSARY && model.glossary.is_some() => rsx! { GlossaryPage { product: name_of(&model) } },
        Page::Collection(_) => collection_page(&model, state, local),
    }
}

/// The page of a folder, a collection or a subfolder, or of a group of the items of a folder: its title; the text of the index of the
/// folder before its first `##`, or what the group holds, from its header, and the paragraph before its table; its groups, its
/// subfolders, or the Contexts of `contexts`; then the table of its items and its Features, as `check.py --fix` writes it. A Feature has
/// a page of its own.
pub(super) fn collection_page(model: &Model, state: State, path: &str) -> Element {
    let groups = groups(model);
    let Some(group) = find_group(&groups, path) else {
        return home(model, state, Some(path));
    };
    if let Some(feature) = group.feature {
        return feature_page(model, state, group, feature);
    }
    let title = group.title.clone();
    // A group says what it holds in its header, and a folder in the text of its index; a group is of the folder whose index holds it
    let of_folder = model.group(path);
    let folder = of_folder.map_or(path, |(index, _)| index.path.as_str());
    let text = match of_folder {
        Some((_, of)) => [vec![of.description.clone(), String::new()], of.text.clone()].concat(),
        None => model.index_by_path.get(path).map_or(Vec::new(), |&index| model.indexes[index].text.clone()),
    };
    let file = match of_folder {
        Some((index, of)) => format!("{}/README.md:{}", index.path, of.line),
        None => path.to_string(),
    };
    // The README.md of the folder, whose links its text resolves from
    let from = readme_of(model, folder);
    let in_context = path.strip_prefix("contexts/").and_then(|rest| rest.split_once('/')).and_then(|(context, _)| model.by_qid.get(context).copied());
    let collection = !path.contains('/') || (in_context.is_some() && path.matches('/').count() == 2);
    let label = match of_folder {
        Some(_) => "Group",
        None if collection => "Collection",
        None => "Subfolder",
    };
    // A group is of its folder, then of its context, if any; a folder of its context
    let joint = if of_folder.is_some() { "·" } else { "of" };
    // Its groups, its subfolders, or its Contexts, each a row; its Features are rows of the table of its items
    let contexts: Vec<&Group> = group.children.iter().filter(|child| child.head.is_some()).collect();
    let (grouped, subfolders): (Vec<&Group>, Vec<&Group>) =
        group.children.iter().filter(|child| child.head.is_none() && child.feature.is_none()).partition(|child| model.group(&child.key).is_some());
    let features: Vec<usize> = group.children.iter().filter_map(|child| child.feature).collect();
    let item_count = group.rows.len() + features.len();
    let star = Star::Group(format!("{}:{path}", name_of(model)));
    let starred = state.is_starred(&star);
    // The navigation map of a channel, which `check.py --fix` writes in the folder of its design, opens in a window of its own
    let map = path.strip_prefix("design/channels/").filter(|rest| !rest.contains('/')).and_then(|channel| map_of(model, channel));
    let root = model.root.to_string_lossy().into_owned();
    rsx! {
        article {
            div { class: "sh-head",
                div { class: "kindline",
                    span { class: "fi product", {icon(folder_icon(path))} }
                    span { "{label}" }
                    if of_folder.is_some() { span { "of" } {folder_chip(model, state, folder)} }
                    if let Some(context) = in_context { span { "{joint}" } {chip(model, state, context)} }
                    span { class: "file", "{file}" }
                }
                h1 {
                    span { "{title}" }
                    span { class: "acts",
                        if let Some((page, title)) = &map { {open_page_button(&root, page, title, "Navigation map")} }
                        {star_button(state, star, &title, starred)}
                    }
                }
            }
            {text_view(model, state, from, &text)}
            {children_section(model, state, "Contexts", &contexts)}
            {children_section(model, state, "Groups", &grouped)}
            {children_section(model, state, "Subfolders", &subfolders)}
            if item_count > 0 {
                section { class: "sh-sec",
                    h2 { "Items" span { class: "sh-count", "{item_count}" } }
                    {items_table(model, state, folder, &group.rows, &features)}
                }
            }
        }
    }
}

/// The `README.md` of a folder, by its index in `Model::files`; the root `README.md`, the first file, when the folder has none.
pub(super) fn readme_of(model: &Model, folder: &str) -> usize {
    model.file_by_path.get(&format!("{folder}/README.md")).copied().unwrap_or_default()
}

/// A link to the page of a folder: the icon of its folder and its title.
pub(super) fn folder_chip(model: &Model, state: State, path: &str) -> Element {
    let title = model.index_by_path.get(path).map_or_else(|| path.to_string(), |&index| model.indexes[index].title.clone());
    let target = collection_page_of(model, path);
    rsx! {
        a { class: "chip", title: "{path}", onclick: move |event| state.click(&event, target.clone()),
            span { class: "fi product", {icon(folder_icon(path))} }
            span { "{title}" }
        }
    }
}

/// The groups, the subfolders, or the Contexts of a folder on its page, under their heading, none when it has none.
pub(super) fn children_section(model: &Model, state: State, heading: &str, children: &[&Group]) -> Element {
    if children.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "sh-sec",
            h2 { "{heading}" span { class: "sh-count", "{children.len()}" } }
            table { class: "sh-links",
                for child in children.iter() {
                    {child_row(model, state, child)}
                }
            }
        }
    }
}

/// A group, a subfolder, a collection of a Context, or a Context on the page that holds it: its title, the first sentence of what it
/// holds, and its number of items.
pub(super) fn child_row(model: &Model, state: State, group: &Group) -> Element {
    let key = group.key.clone();
    let title = group.title.clone();
    // What it holds, from the file that says it: the Context, or the README.md of the folder of the group, or of the folder itself
    let (target, sentence, from) = match (group.head, model.group(&group.key)) {
        (Some(head), _) => (page_of(model, head), first_sentence(&model.items[head].description), model.items[head].file),
        (None, Some((index, of))) => (collection_page_of(model, &group.key), of.description.clone(), readme_of(model, &index.path)),
        (None, None) => {
            let text = model.index_by_path.get(&group.key).map_or(String::new(), |&index| paragraph(&model.indexes[index].text));
            (collection_page_of(model, &group.key), first_sentence(&text), readme_of(model, &group.key))
        }
    };
    let count = total(group);
    // A Context is marked by its kind tile, a group or a subfolder by the icon of a folder
    let mark = match group.head {
        Some(head) => kind_tile(model, head, false),
        None => rsx! { span { class: "fi product", {icon(folder_icon(&group.key))} } },
    };
    rsx! {
        tr { key: "{key}",
            td { a { class: "chip", onclick: move |event| state.click(&event, target.clone()), {mark} span { "{title}" } } }
            td { class: "nm", {rich(model, state, from, &sentence)} }
            td { span { class: "sh-count", "{count}" } }
        }
    }
}

/// The columns of the table of the items of a folder, as `check.py --fix` writes them in its README.md.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Columns {
    /// A folder of one kind: the columns of its kind.
    Kind(Kind),
    /// A folder of several kinds: a column Type, and the status when its kinds have one.
    Kinds { status: bool },
    /// The `verification/` of a context: its Features, by their files and their names.
    Features,
}

/// The kinds whose items say their status in the index of their folder.
pub(super) fn has_status(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::ProductGoal
            | Kind::ProductNonGoal
            | Kind::BusinessRule
            | Kind::ProductRequirement
            | Kind::UCRequirement
            | Kind::AccessRule
            | Kind::Grant
            | Kind::Knowledge
            | Kind::UseCase
    )
}

/// The columns of the table of the items of a folder, by its path, as the loader of `check.py` reads the folder: one kind, several kinds,
/// with the status when any item of the folder has one, or Features.
pub(super) fn columns(model: &Model, folder: &str) -> Columns {
    let parts: Vec<&str> = folder.split('/').collect();
    match parts.as_slice() {
        ["channels", ..] => Columns::Kind(Kind::Channel),
        ["variations", ..] => Columns::Kind(Kind::Variation),
        ["model", ..] | ["contexts", _, "model", ..] => Columns::Kind(Kind::ModelElement),
        ["journeys", ..] | ["contexts", _, "uc", ..] => Columns::Kind(Kind::UseCase),
        ["contexts", _, "verification", ..] => Columns::Features,
        // `components/` and `ic/` with their subfolders, Grouped as the folders of the specification are
        ["design", ..] if parts.contains(&"components") => Columns::Kind(Kind::Component),
        ["design", "channels", _, "ic", ..] => Columns::Kind(Kind::InteractionContext),
        ["design", "channels", _] => Columns::Kind(Kind::Shell),
        _ => {
            let status = model.items.iter().enumerate().any(|(index, item)| item.parent.is_none() && has_status(item.kind) && model.collection_of(index) == folder);
            Columns::Kinds { status }
        }
    }
}

/// A row of the table of the items of a folder: an item, or a Feature.
#[derive(Clone, Copy)]
pub(super) enum Line {
    Item(usize),
    Feature(usize),
}

/// The table of the items and the Features of a folder or of a group, sorted by their IDs, with the columns that `check.py --fix` writes
/// in the README.md of the folder: in a folder of one kind, those of its kind; in a folder of several kinds, a column Type, and the status
/// where its kinds have one; a Feature by its file and its name.
pub(super) fn items_table(model: &Model, state: State, folder: &str, items: &[usize], features: &[usize]) -> Element {
    let columns = columns(model, folder);
    let headers: Vec<&str> = match columns {
        Columns::Kind(Kind::ModelElement) => vec!["ID", "Type", "Definition"],
        Columns::Kind(Kind::Variation) => vec!["ID", "Variants", "Groups"],
        Columns::Kind(kind) => {
            let mut headers = vec!["ID", "Name"];
            headers.extend((kind == Kind::UseCase).then_some("Primary actor"));
            headers.extend((kind == Kind::Component).then_some("Tag"));
            headers.extend((has_status(kind) || kind.is_design()).then_some("Status"));
            headers.extend((kind == Kind::InteractionContext).then_some("Anatomy"));
            headers
        }
        Columns::Kinds { status } => [&["ID", "Type", "Name"][..], if status { &["Status"][..] } else { &[] }].concat(),
        Columns::Features => vec!["ID", "Name"],
    };
    let id = |line: &Line| match *line {
        Line::Item(index) => model.items[index].id.clone(),
        Line::Feature(feature) => model.files[model.features[feature].file].rsplit('/').next().unwrap_or_default().to_string(),
    };
    let mut lines: Vec<Line> = items.iter().map(|&index| Line::Item(index)).chain(features.iter().map(|&feature| Line::Feature(feature))).collect();
    lines.sort_by_cached_key(|line| natural(&id(line)));
    rsx! {
        table { class: "sh-links",
            tr {
                for header in headers {
                    th { key: "{header}", "{header}" }
                }
            }
            for line in lines {
                {table_row(model, state, columns, line)}
            }
        }
    }
}

/// A row of the table of the items of a folder, its cells as the columns of the folder have them.
pub(super) fn table_row(model: &Model, state: State, columns: Columns, line: Line) -> Element {
    let index = match line {
        Line::Item(index) => index,
        Line::Feature(feature) => {
            let name = model.features[feature].name.clone();
            let key = feature_key(model, feature);
            return rsx! {
                tr { key: "{key}",
                    td { {feature_chip(model, state, feature)} }
                    if matches!(columns, Columns::Kinds { .. }) { td { class: "rel", "Feature" } }
                    td { class: "nm", "{name}" }
                    if columns == (Columns::Kinds { status: true }) { td {} }
                }
            };
        }
    };
    let item = &model.items[index];
    let key = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let tone = tone(&status);
    let field = |key: &str| item.field(key).map(|field| field.value.clone()).unwrap_or_default();
    let from = item.file;
    let cells: Vec<(&str, Element)> = match columns {
        Columns::Kind(Kind::ModelElement) => {
            let element_type = item.element_type().unwrap_or_default().to_string();
            vec![("rel", rsx! { "{element_type}" }), ("nm", rich(model, state, from, &item.description))]
        }
        Columns::Kind(Kind::Variation) => {
            let (variants, groups) = (variants_of(item).join(", "), variation_groups(item).join(", "));
            vec![("nm", rsx! { "{variants}" }), ("nm", rsx! { "{groups}" })]
        }
        Columns::Kind(kind) => {
            let mut cells = vec![("nm", rsx! { "{name}" })];
            if kind == Kind::UseCase {
                cells.push(("nm", rich(model, state, from, &field("primary_actor"))));
            }
            if kind == Kind::Component {
                cells.push(("", rich(model, state, from, &field("tag"))));
            }
            if has_status(kind) || kind.is_design() {
                cells.push(("", rsx! { if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } } }));
            }
            if kind == Kind::InteractionContext {
                let anatomy = anatomy_of(model, index, None).map(|page| (model.root.to_string_lossy().into_owned(), page, format!("{} · anatomy", item.qid)));
                cells.push(("", rsx! { if let Some((root, page, title)) = &anatomy { {open_page_button(root, page, title, "Anatomy")} } }));
            }
            cells
        }
        Columns::Kinds { status: with_status } => {
            let words = kind_words(model, index);
            let mut cells = vec![("rel", rsx! { "{words}" }), ("nm", rsx! { "{name}" })];
            if with_status {
                cells.push(("", rsx! { if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } } }));
            }
            cells
        }
        Columns::Features => vec![("nm", rsx! { "{name}" })],
    };
    rsx! {
        tr { key: "{key}",
            td { {chip(model, state, index)} }
            for (at, (class, cell)) in cells.into_iter().enumerate() {
                td { key: "{at}", class: "{class}", {cell} }
            }
        }
    }
}

/// The variants of a Variation, in the order its `variants` names them, with the regions of each, as `check.py --fix` lists them.
pub(super) fn variants_of(item: &Item) -> Vec<String> {
    fn walk(bullets: &[Bullet], found: &mut Vec<String>) {
        for bullet in bullets {
            let name = bullet.text.split_once(": ").map_or(bullet.text.as_str(), |(name, _)| name);
            if pascal(name) {
                if !found.iter().any(|known| known == name) {
                    found.push(name.to_string());
                }
                walk(&bullet.children, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(item.field("variants").map_or(&[][..], |field| field.children.as_slice()), &mut found);
    found
}

/// The groups of a Variation, as its `groups` names them, `Name: Variant, Variant`, each by its name.
pub(super) fn variation_groups(item: &Item) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for bullet in item.field("groups").map_or(&[][..], |field| field.children.as_slice()) {
        let Some((name, variants)) = bullet.text.split_once(": ") else { continue };
        if pascal(name) && variants.split(", ").all(pascal) && !found.iter().any(|known| known == name) {
            found.push(name.to_string());
        }
    }
    found
}

/// Whether a word is in Pascal case, as a variant and a group of a Variation are named, e.g. `Portugal`.
pub(super) fn pascal(word: &str) -> bool {
    word.starts_with(|char: char| char.is_ascii_uppercase()) && word.chars().all(|char| char.is_ascii_alphanumeric())
}

/// A link to the page of a Feature: its tile and the name of its file, its ID in the index of its folder, with its name as a tooltip.
pub(super) fn feature_chip(model: &Model, state: State, feature: usize) -> Element {
    let key = feature_key(model, feature);
    let file = key.rsplit('/').next().unwrap_or_default().to_string();
    let name = model.features[feature].name.clone();
    let target = collection_page_of(model, &key);
    rsx! {
        a { class: "chip", title: "{name}", onclick: move |event| state.click(&event, target.clone()),
            {feature_tile()}
            span { class: "sh-ref", "{file}" }
        }
    }
}

/// The page of a Feature, a `.feature` file: its name, its context, if any, its file, and its Scenarios, each with its steps.
pub(super) fn feature_page(model: &Model, state: State, group: &Group, feature: usize) -> Element {
    let held = &model.features[feature];
    let title = group.title.clone();
    let file = model.files[held.file].clone();
    let in_context = file.strip_prefix("contexts/").and_then(|rest| rest.split_once('/')).and_then(|(context, _)| model.by_qid.get(context).copied());
    let count = held.scenarios.len();
    let star = Star::Group(format!("{}:{}", name_of(model), group.key));
    let starred = state.is_starred(&star);
    rsx! {
        article {
            div { class: "sh-head",
                div { class: "kindline",
                    {feature_tile()}
                    span { "Feature" }
                    if let Some(context) = in_context { span { "of" } {chip(model, state, context)} }
                    span { class: "file", "{file}" }
                }
                h1 {
                    span { "{title}" }
                    span { class: "acts", {star_button(state, star, &title, starred)} }
                }
            }
            if count > 0 {
                section { class: "sh-sec",
                    h2 { "Scenarios" span { class: "sh-count", "{count}" } }
                    for &scenario in held.scenarios.iter() {
                        {scenario_view(model, state, scenario)}
                    }
                }
            }
        }
    }
}

/// A Scenario on the page of its Feature: its ID, its name, its status, whether it is of a non-functional requirement, and its steps.
pub(super) fn scenario_view(model: &Model, state: State, scenario: usize) -> Element {
    let item = &model.items[scenario];
    let key = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let tone = tone(&status);
    rsx! {
        div { key: "{key}", class: "sh-path",
            h3 {
                {chip(model, state, scenario)}
                if !name.is_empty() { span { class: "condition", "{name}" } }
                if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } }
                if item.nfr { span { class: "sh-badge", title: "a Scenario of a non-functional requirement", "nfr" } }
            }
            {gherkin_steps(&item.steps)}
        }
    }
}

/// The steps of a Scenario as its `.feature` file writes them, each keyword, Given, When, Then, And, or But, in bold; and its examples,
/// as written.
pub(super) fn gherkin_steps(steps: &[String]) -> Element {
    if steps.is_empty() {
        return rsx! {};
    }
    let lines: Vec<(&str, &str)> = steps
        .iter()
        .map(|step| match step.split_once(' ') {
            Some((word, rest)) if ["Given", "When", "Then", "And", "But", "*"].contains(&word) => (word, rest),
            _ => ("", step.as_str()),
        })
        .collect();
    rsx! {
        ol { class: "sh-steps",
            for (at, (word, rest)) in lines.into_iter().enumerate() {
                li { key: "{at}",
                    span {
                        if !word.is_empty() { strong { "{word} " } }
                        "{rest}"
                    }
                }
            }
        }
    }
}

/// The first paragraph of a text, on one line.
pub(super) fn paragraph(lines: &[String]) -> String {
    lines.iter().map(|line| line.trim()).take_while(|line| !line.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The first sentence of a paragraph.
pub(super) fn first_sentence(text: &str) -> String {
    match text.find(". ") {
        Some(end) => text[..=end].to_string(),
        None => text.to_string(),
    }
}

/// The text of an index before its first `##`: its paragraphs, and its bullets, with their links clickable, those inline resolved from
/// its file, `from`.
pub(super) fn text_view(model: &Model, state: State, from: usize, lines: &[String]) -> Element {
    // Each block is a paragraph, false, or a list, true, with its lines, each with its indent
    let mut blocks: Vec<(bool, Vec<(usize, String)>)> = Vec::new();
    for line in lines {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            blocks.push((false, Vec::new()));
        } else if let Some(text) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            let indent = line.len() - trimmed.len();
            match blocks.last_mut() {
                Some((true, entries)) => entries.push((indent, text.to_string())),
                _ => blocks.push((true, vec![(indent, text.to_string())])),
            }
        } else {
            match blocks.last_mut() {
                Some((false, entries)) if !entries.is_empty() => {
                    entries[0].1.push(' ');
                    entries[0].1.push_str(trimmed);
                }
                _ => blocks.push((false, vec![(0, trimmed.to_string())])),
            }
        }
    }
    blocks.retain(|(_, entries)| !entries.is_empty());
    rsx! {
        for (position, (list, entries)) in blocks.into_iter().enumerate() {
            {text_block(model, state, from, position, list, entries)}
        }
    }
}

pub(super) fn text_block(model: &Model, state: State, from: usize, position: usize, list: bool, entries: Vec<(usize, String)>) -> Element {
    if !list {
        let text = entries.into_iter().next().map(|(_, text)| text).unwrap_or_default();
        return rsx! { p { key: "{position}", class: "sh-desc", {rich(model, state, from, &text)} } };
    }
    rsx! {
        ul { key: "{position}", class: "bullets",
            for (line, (indent, text)) in entries.into_iter().enumerate() {
                li { key: "{line}", style: "margin-left: {indent * 8}px", {rich(model, state, from, &text)} }
            }
        }
    }
}

/// The page of the product: its fields, its items by kind, its problems, and its open questions.
pub(super) fn home(model: &Model, state: State, gone: Option<&str>) -> Element {
    let title = model.product.as_ref().map_or(String::new(), |product| product.title.clone());
    let description = model.product.as_ref().map_or(String::new(), |product| product.description.clone());
    let fields = model.product.as_ref().map_or(Vec::new(), |product| product.fields.clone());
    let from = model.product.as_ref().map_or(0, |product| product.file);
    let glossary_file = model.glossary.as_ref().map_or(0, |glossary| glossary.file);
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for item in &model.items {
        *kinds.entry(spell(item.kind.name())).or_default() += 1;
    }
    let root = model.root.display().to_string();
    let problem_count = model.problems.len();
    let todos: Vec<(usize, String)> = model.items.iter().enumerate().flat_map(|(index, item)| item.todos.iter().map(move |todo| (index, todo.clone()))).collect();
    // Then those of the terms of the glossary, each by its term and its place among the marks of the term
    let term_todos: Vec<(usize, usize, String)> = model
        .glossary
        .iter()
        .flat_map(|glossary| glossary.terms.iter().enumerate())
        .flat_map(|(term, held)| held.todos.iter().enumerate().map(move |(n, todo)| (term, n, todo.clone())))
        .collect();
    let todo_count = todos.len() + term_todos.len();
    // The star of the product, which has no row of its own in the tree
    let star = Star::Group(product_key(&name_of(model)));
    let starred = state.is_starred(&star);
    // The version of the format it is written in, marked when uspecsui reads an older one
    let specshub = model.product.as_ref().and_then(|product| product.specshub.clone());
    let newer = specshub.as_deref().and_then(version_key) > version_key(SPECSHUB);
    rsx! {
        article {
            if let Some(gone) = gone { p { class: "sh-note notice", "{gone} is no longer in the specification." } }
            div { class: "sh-head",
                div { class: "kindline",
                    span { class: "sh-kind product", title: "Product", "PRD" }
                    span { "Product" }
                    if let Some(version) = specshub {
                        span { "·" }
                        if newer {
                            span { class: "version newer", title: "uspecsui reads specshub {SPECSHUB}, and may miss what is new", "specshub {version}" }
                        } else {
                            span { class: "version", title: "The version of the format it is written in", "specshub {version}" }
                        }
                    }
                    span { class: "file", "{root}" }
                }
                h1 {
                    span { "{title}" }
                    span { class: "acts", {star_button(state, star, &title, starred)} }
                }
            }
            if !description.is_empty() { p { class: "sh-desc", {rich(model, state, from, &description)} } }
            {fields_view(model, state, from, &fields)}
            section { class: "sh-sec",
                h2 { "Items" }
                table { class: "sh-links counts",
                    for (kind, count) in kinds {
                        tr { key: "{kind}", td { "{kind}" } td { class: "number", "{count}" } }
                    }
                }
            }
            section { class: "sh-sec",
                h2 { "Problems" span { class: "sh-count", "{problem_count}" } }
                if problem_count == 0 { p { class: "status", "None." } }
                ul { class: "plain",
                    for position in 0..problem_count {
                        {problem_line(model, state, position, true)}
                    }
                }
            }
            section { class: "sh-sec",
                h2 { "Open questions" span { class: "sh-count", "{todo_count}" } }
                if todo_count == 0 { p { class: "status", "None." } }
                ul { class: "plain",
                    for (position, (index, todo)) in todos.iter().enumerate() {
                        li { key: "{position}", {chip(model, state, model.top(*index))} span { {rich(model, state, model.items[*index].file, todo)} } }
                    }
                    for (term, n, todo) in term_todos.iter() {
                        li { key: "term-{term}-{n}", {term_chip(model, state, *term, *n)} span { {rich(model, state, glossary_file, todo)} } }
                    }
                }
            }
        }
    }
}

pub(super) fn item_page(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let qid = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let file = format!("{}:{}", model.files[item.file], item.line);
    let description = item.description.clone();
    // The identity and the fields of a model element go in its table of fields, not in the list
    let table = item.kind == Kind::ModelElement && item.field("fields").is_some();
    let fields: Vec<_> = item
        .fields
        .iter()
        .filter(|field| field.key != "status" && field.key != "type" && !(table && (field.key == "identity" || field.key == "fields")))
        .cloned()
        .collect();
    let parts: Vec<usize> = model.parts(index).collect();
    let mut own: Vec<usize> = vec![index];
    own.extend(&parts);
    let requirements: Vec<usize> =
        parts.iter().copied().filter(|&part| matches!(model.items[part].kind, Kind::UCRequirement | Kind::BusinessRule | Kind::Grant)).collect();
    let requirements_title = match item.kind {
        Kind::UseCase => "Requirements",
        Kind::AccessRule => "Grants",
        _ => "Rules",
    };
    // The marks of the item and of its parts, the one last clicked in the panel marked
    let focus = state.todo_focus.read().clone();
    let mut todos: Vec<(usize, String, bool)> = Vec::new();
    for &part in &own {
        for (n, todo) in model.items[part].todos.iter().enumerate() {
            let focused = focus.as_ref().is_some_and(|(key, m)| *key == key_of(model, part) && *m == n);
            todos.push((part, todo.clone(), focused));
        }
    }
    let todo_count = todos.len();
    let problems: Vec<usize> = (0..model.problems.len()).filter(|&position| model.problem_items[position].is_some_and(|owner| own.contains(&owner))).collect();
    let problem_count = problems.len();
    // An item of the tree has a star, and a Context the star of its group, one star; a part, such as a step, has none
    let starrable = !item.kind.is_part() && !item.is_element_rule();
    let star = if item.kind == Kind::Context { Star::Group(format!("{}:contexts/{}", name_of(model), item.id)) } else { Star::Item(key_of(model, index)) };
    let starred = state.is_starred(&star);
    let words = kind_words(model, index);
    let tone = tone(&status);
    let product = model.product.as_ref().map(|product| product.title.clone()).unwrap_or_default();
    // The navigation map of the channel of a shell, which opens in a window of its own
    let map = match (&item.kind, &item.container) {
        (Kind::Shell, Container::Design(channel)) => map_of(model, channel),
        _ => None,
    };
    let root = model.root.to_string_lossy().into_owned();
    // A Scenario is of the Feature of its `.feature` file
    let feature = if item.kind == Kind::Scenario { model.feature_of(index) } else { None };
    // The body after the fields, under no heading of its own; that of a Lookup is its rows, a section after its fields
    let lookup = item.kind == Kind::ModelElement && item.element_type() == Some("Lookup") && !item.body.is_empty();
    let rows = body_rows(&item.body);
    rsx! {
        article {
            div { class: "sh-head",
                div { class: "kindline",
                    {kind_tile(model, index, false)}
                    span { "{words}" }
                    if let Some(parent) = item.parent { span { "of" } {chip(model, state, parent)} }
                    if let Some(feature) = feature { span { "of" } {feature_chip(model, state, feature)} }
                    if let Some(context) = item.context { span { "·" } {chip(model, state, context)} }
                    if let Container::Design(design) = &item.container { span { "·" } {design_place(model, state, design)} }
                    if !product.is_empty() { span { "·" } span { "{product}" } }
                    span { class: "file", "{file}" }
                }
                h1 {
                    span { class: "id", "{qid}" }
                    if !name.is_empty() { span { "{name}" } }
                    if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } }
                    if item.nfr { span { class: "sh-badge", title: "a Scenario of a non-functional requirement", "nfr" } }
                    if starrable {
                        span { class: "acts",
                            if let Some((page, title)) = &map { {open_page_button(&root, page, title, "Navigation map")} }
                            {star_button(state, star, &qid, starred)}
                        }
                    }
                }
            }
            if !description.is_empty() { p { class: "sh-desc", {rich(model, state, item.file, &description)} } }
            {fields_with(model, state, item.file, &fields, channel_design(model, state, index))}
            if !lookup { {body_view(model, state, item.file, &item.body)} }
            {fields_table(model, state, index)}
            if lookup {
                section { class: "sh-sec",
                    h2 { "Rows" span { class: "sh-count", "{rows}" } }
                    {body_view(model, state, item.file, &item.body)}
                }
            }
            if matches!(item.kind, Kind::InteractionContext | Kind::Component) { {drawing_view(model, index)} }
            if item.kind == Kind::InteractionContext { {parts_view(model, state, index)} }
            {states_view(model, state, index)}
            if item.kind == Kind::UseCase { {paths_view(model, state, index)} }
            if item.kind == Kind::Path { {path_view(model, state, index)} }
            if item.kind == Kind::Scenario && !item.steps.is_empty() {
                section { class: "sh-sec",
                    h2 { "Steps" }
                    {gherkin_steps(&item.steps)}
                }
            }
            if !requirements.is_empty() {
                section { class: "sh-sec",
                    h2 { "{requirements_title}" }
                    for part in requirements { {statement(model, state, part)} }
                }
            }
            {links_view(model, state, &own)}
            {linked_by_view(model, state, index, &own)}
            if todo_count > 0 {
                section { class: "sh-sec",
                    h2 { "Open questions" span { class: "sh-count", "{todo_count}" } }
                    ul { class: "plain",
                        for (position, (part, todo, focused)) in todos.iter().enumerate() {
                            li { key: "{position}", class: if *focused { "focus" } else { "" }, id: if *focused { "todo-focus" } else { "" },
                                if *part != index { {chip(model, state, *part)} }
                                span { {rich(model, state, model.items[*part].file, todo)} }
                            }
                        }
                    }
                }
            }
            if problem_count > 0 {
                section { class: "sh-sec", id: "problems",
                    h2 { "Problems" span { class: "sh-count", "{problem_count}" } }
                    ul { class: "plain",
                        for position in problems {
                            {problem_line(model, state, position, false)}
                        }
                    }
                }
            }
        }
    }
}

/// The script of the frame of a drawing, its id and its zoom put in, `'fit'` or a scale: the drawing is laid out at the size its content
/// needs, wider while a part of it scrolls sideways, or than the frame, such as the screen of a tablet, and taller while a part scrolls
/// down, such as a form layer over its frame, so that nothing of it scrolls; then scaled, at Fit down to the width of the frame only; and
/// the frame tells the page the height of what it draws, and the scale. An element drawn alone takes, from where it is in its drawing, drawn
/// hidden beside it, its width, and the face, the colours, and the ground around it, which it would have there.
pub(super) const DRAWING_SCRIPT: &str = r#"(function () {
  var id = '__ID__';
  var zoom = __ZOOM__;
  var host = document.querySelector('[data-uspecsui-host]');
  // The element where it is in its drawing, once the scripts of the drawing have drawn it
  function placed() {
    return host && host.querySelector(host.getAttribute('data-uspecsui-host'));
  }
  function around(element) {
    var parent = element.parentElement || element;
    var style = getComputedStyle(parent);
    ['fontFamily', 'fontSize', 'fontWeight', 'lineHeight', 'letterSpacing', 'color'].forEach(function (name) {
      document.body.style[name] = style[name];
    });
    var ground = parent;
    while (ground && /^(transparent|rgba\(0, 0, 0, 0\))$/.test(getComputedStyle(ground).backgroundColor)) ground = ground.parentElement;
    document.body.style.backgroundColor = ground ? getComputedStyle(ground).backgroundColor : '';
  }
  function drawings() {
    return Array.prototype.filter.call(document.body.children, function (drawing) {
      return drawing.tagName !== 'SCRIPT' && !drawing.hasAttribute('data-uspecsui-host');
    });
  }
  function scrolls(value) { return value === 'auto' || value === 'scroll'; }
  function unscroll(drawing) {
    for (var round = 0; round < 6; round++) {
      var wide = Math.max(0, drawing.scrollWidth - drawing.offsetWidth), tall = 0;
      drawing.querySelectorAll('*').forEach(function (element) {
        var style = getComputedStyle(element);
        if (scrolls(style.overflowX)) wide = Math.max(wide, element.scrollWidth - element.clientWidth);
        if (scrolls(style.overflowY)) tall = Math.max(tall, element.scrollHeight - element.clientHeight);
      });
      if (wide <= 1 && tall <= 1) return;
      if (wide > 1) drawing.style.width = (drawing.offsetWidth + wide) + 'px';
      if (tall > 1) drawing.style.height = (drawing.offsetHeight + tall) + 'px';
    }
  }
  function fit() {
    document.documentElement.style.overflowX = zoom === 'fit' ? 'hidden' : 'auto';
    var room = document.documentElement.clientWidth - (host ? 32 : 0);
    var width = 0;
    var where = placed();
    // An element that the scripts of the drawing draw inside another, copied as they drew it
    if (where && !drawings().length) document.body.insertBefore(where.cloneNode(true), document.body.querySelector('script'));
    drawings().forEach(function (drawing) { drawing.style.zoom = ''; drawing.style.width = ''; drawing.style.height = ''; });
    if (where) {
      around(where);
      drawings().forEach(function (drawing) { drawing.style.width = (Math.ceil(where.getBoundingClientRect().width) + 1) + 'px'; });
    }
    drawings().forEach(function (drawing) { unscroll(drawing); width = Math.max(width, drawing.offsetWidth); });
    var scale = zoom === 'fit' ? Math.min(1, room / Math.max(width, 1)) : zoom;
    drawings().forEach(function (drawing) { drawing.style.zoom = String(scale); });
    var sideways = document.documentElement.scrollWidth > document.documentElement.clientWidth ? 18 : 0;
    parent.postMessage({ uspecsuiDrawing: id, height: Math.ceil(document.body.getBoundingClientRect().height) + sideways, scale: scale, fit: zoom === 'fit' }, '*');
  }
  window.addEventListener('load', fit);
  window.addEventListener('resize', fit);
  setTimeout(fit, 250);
  setTimeout(fit, 1000);
  fit();
})();"#;

/// A problem, where it is, the rule it breaks, and its message; on the page of the product, with the item that holds it.
pub(super) fn problem_line(model: &Model, state: State, position: usize, with_item: bool) -> Element {
    let problem = &model.problems[position];
    let place = format!("{}:{}", problem.file, problem.line);
    let rule = problem.rule.clone();
    let message = problem.message.clone();
    let owner = model.problem_items[position].filter(|_| with_item).map(|owner| model.top(owner));
    rsx! {
        li { key: "{position}", class: "problem",
            span { class: "err", {icon("error")} }
            if let Some(owner) = owner { {chip(model, state, owner)} }
            span { "{message}" }
            span { class: "file", "{place}" }
            span { class: "rule", "{rule}" }
        }
    }
}

/// The fields of the file `from`, by its index in `Model::files`.
pub(super) fn fields_view(model: &Model, state: State, from: usize, fields: &[uspecs_model::Field]) -> Element {
    fields_with(model, state, from, fields, None)
}

/// The fields, and rows of what the page adds to them, such as the design of a channel.
pub(super) fn fields_with(model: &Model, state: State, from: usize, fields: &[uspecs_model::Field], more: Option<Element>) -> Element {
    if fields.is_empty() && more.is_none() {
        return rsx! {};
    }
    rsx! {
        dl { class: "sh-fields",
            for field in fields.iter() {
                {field_row(model, state, from, field)}
            }
            if let Some(more) = more { {more} }
        }
    }
}

/// A field, its key in sentence case and its value; the `url` of an origin, a URL whole, a link to its page, which opens in the browser
/// of the system; the verdict of a review, `pass` or `fail`, a badge in its colour, as a status.
pub(super) fn field_row(model: &Model, state: State, from: usize, field: &uspecs_model::Field) -> Element {
    let key = field.key.clone();
    let term = spell_key(&key);
    let url = bare_url(&field.value).filter(|_| key == "url").map(str::to_string);
    let verdict = (key == "verdict").then(|| field.value.clone());
    let verdict_tone = tone(&field.value);
    rsx! {
        dt { key: "{key}-term", "{term}" }
        dd {
            if let Some(url) = url {
                span { {web_link(0, rsx! { "{url}" }, url.clone())} }
            } else if let Some(verdict) = verdict {
                span { class: "sh-badge {verdict_tone}", "{verdict}" }
            } else {
                span { {rich(model, state, from, &field.value)} }
            }
            {bullets_view(model, state, from, &field.children)}
        }
    }
}

/// The key of a field as a label in sentence case: `success_guarantee` as Success guarantee.
pub(super) fn spell_key(key: &str) -> String {
    let words = key.replace('_', " ");
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

pub(super) fn bullets_view(model: &Model, state: State, from: usize, bullets: &[Bullet]) -> Element {
    if bullets.is_empty() {
        return rsx! {};
    }
    rsx! {
        ul { class: "bullets",
            for bullet in bullets.iter() {
                {bullet_view(model, state, from, bullet)}
            }
        }
    }
}

pub(super) fn bullet_view(model: &Model, state: State, from: usize, bullet: &Bullet) -> Element {
    let line = bullet.line;
    rsx! {
        li { key: "{line}",
            {rich(model, state, from, &bullet.text)}
            {bullets_view(model, state, from, &bullet.children)}
        }
    }
}

/// The states of an Entity, each with the use cases whose steps set it, and those whose precondition needs it.
/// The fields of a model element, `- fields:`, as a table of Field, Type, and Note: the identity of an Entity first, after a key, as
/// the key of the table, `a generated ID; none stated` when its file states none; then each field, how many values it holds after its type, and the inner fields of an inline ValueObject under
/// it, indented. Its count is the fields, the identity not among them.
pub(super) fn fields_table(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let Some(fields) = item.field("fields").filter(|_| item.kind == Kind::ModelElement) else {
        return rsx! {};
    };
    // An Entity has the row of the key, the identity its file states, or what none means in practice
    let identity = item.field("identity").map(|identity| identity.value.clone());
    let unstated = item.is_entity() && identity.is_none();
    let count = fields.children.len();
    let mut rows: Vec<Element> = Vec::new();
    let from = item.file;
    for (at, bullet) in fields.children.iter().enumerate() {
        rows.push(attribute_row(model, state, from, &bullet.text, false, format!("{at}")));
        for (inner, child) in bullet.children.iter().enumerate() {
            rows.push(attribute_row(model, state, from, &child.text, true, format!("{at}.{inner}")));
        }
    }
    rsx! {
        section { class: "sh-sec",
            h2 {
                "Fields "
                span { class: "sh-count", "{count}" }
            }
            table { class: "sh-links fields",
                tr { th { "Field" } th { "Type" } th { "Note" } }
                if let Some(identity) = identity {
                    tr { class: "identity",
                        td {
                            span { class: "key", title: "The key of the table", {icon("key")} }
                            "identity"
                        }
                        td { colspan: "2", {rich(model, state, from, &identity)} }
                    }
                }
                if unstated {
                    tr { class: "identity none",
                        td {
                            span { class: "key", title: "The key of the table", {icon("key")} }
                            "identity"
                        }
                        td { colspan: "2", title: "The file of the Entity says nothing of how people tell one from another", "a generated ID; none stated" }
                    }
                }
                {rows.into_iter()}
            }
        }
    }
}

/// A row of the table of fields: the name, what it holds with how many, and its note; a text that is no attribute shows whole, as its
/// note.
pub(super) fn attribute_row(model: &Model, state: State, from: usize, text: &str, inner: bool, key: String) -> Element {
    let (name, holds, mark, note) = match text::attribute(text) {
        Some(found) => {
            let mark = match found.mark {
                Some('?') => "optional",
                Some('+') => "one or more",
                Some('*') => "any number",
                _ => "",
            };
            (found.name, found.holds, mark, found.note)
        }
        None => (String::new(), String::new(), "", text.to_string()),
    };
    rsx! {
        tr { key: "{key}", class: if inner { "inner" } else { "" },
            td { class: "sh-mono", "{name}" }
            td {
                if !holds.is_empty() { {rich(model, state, from, &holds)} }
                if !mark.is_empty() { " " span { class: "mark", "{mark}" } }
            }
            td { class: "nm", {rich(model, state, from, &note)} }
        }
    }
}

pub(super) fn states_view(model: &Model, state: State, index: usize) -> Element {
    let Some(rows) = model.states.get(&index).filter(|rows| !rows.is_empty()) else {
        return rsx! {};
    };
    rsx! {
        section { class: "sh-sec",
            h2 { "States" }
            table { class: "sh-links",
                tr { th { "State" } th { "Set by" } th { "Needed by" } }
                for row in rows.iter() {
                    {state_row(model, state, row)}
                }
            }
        }
    }
}

pub(super) fn state_row(model: &Model, state: State, row: &uspecs_model::StateRow) -> Element {
    let name = row.state.clone();
    let declared = row.declared;
    rsx! {
        tr { key: "{name}",
            td {
                code { "{name}" }
                if !declared { span { class: "sh-badge danger", title: "a step sets it, and the Entity does not declare it", "undeclared" } }
            }
            td { for &use_case in row.set_by.iter() { {chip(model, state, use_case)} } }
            td { for &use_case in row.needed_by.iter() { {chip(model, state, use_case)} } }
        }
    }
}

pub(super) fn paths_view(model: &Model, state: State, use_case: usize) -> Element {
    let paths: Vec<usize> = model.parts(use_case).filter(|&part| model.items[part].kind == Kind::Path).collect();
    if paths.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "sh-sec",
            h2 { "Paths" }
            for path in paths {
                {path_view(model, state, path)}
            }
        }
    }
}

pub(super) fn path_view(model: &Model, state: State, path: usize) -> Element {
    let item = &model.items[path];
    let key = item.qid.clone();
    let open = key_of(model, path);
    let label = item.label.clone();
    let condition = item.name.clone().unwrap_or_default();
    let upstreams = labels_text(&item.upstreams);
    let steps: Vec<usize> = (0..model.items.len()).filter(|&step| model.items[step].path == Some(path)).collect();
    // How the path ends, as a badge, `success`, `fail`, or `back`; then where it goes back to, and where it applies
    let ending = item.field("ending").map(|field| field.value.clone()).unwrap_or_default();
    let ending_tone = tone(&ending);
    let more: Vec<String> = ["back_to", "applies_in"].iter().filter_map(|key| item.field(key).map(|field| format!("{}: {}", spell_key(&field.key), field.value))).collect();
    let from = item.file;
    rsx! {
        div { key: "{key}", class: "sh-path",
            h3 {
                a { class: "label", onclick: move |event| state.click(&event, Page::Item(open.clone())), "{label}" }
                if !condition.is_empty() { span { class: "condition", {rich(model, state, from, &condition)} } }
                if !upstreams.is_empty() { span { class: "upstreams", "(" {rich(model, state, from, &upstreams)} ")" } }
            }
            ol { class: "sh-steps",
                for step in steps { {step_view(model, state, step)} }
            }
            if !ending.is_empty() {
                div { class: "sh-ending", span { class: "sh-badge {ending_tone}", "{ending}" } "ending" }
            }
            for (position, line) in more.iter().enumerate() {
                div { key: "{position}", class: "sh-ending", {rich(model, state, from, line)} }
            }
        }
    }
}

pub(super) fn step_view(model: &Model, state: State, step: usize) -> Element {
    let item = &model.items[step];
    let label = item.label.clone();
    let text = match (&item.kind, &item.target) {
        (Kind::ReferenceStep, Some(target)) => format!("[{target}] {}", item.name.clone().unwrap_or_default()),
        _ => item.name.clone().unwrap_or_default(),
    };
    let upstreams = labels_text(&item.upstreams);
    // Each outcome as the step writes it: `new` or `deleted`, the Entity, the fields it writes, and its state
    let outcomes: Vec<String> = item
        .outcomes
        .iter()
        .map(|outcome| {
            let change = outcome.change.as_deref().map(|change| format!("{change} ")).unwrap_or_default();
            let fields = match outcome.fields.as_slice() {
                [] => String::new(),
                [field] => format!(".{field}"),
                fields => format!(".({})", fields.join(", ")),
            };
            let state = outcome.state.as_deref().map(|state| format!(" `{state}`")).unwrap_or_default();
            format!("{change}[{}]{fields}{state}", outcome.entity)
        })
        .collect();
    let outcomes = outcomes.join(", ");
    // The interaction contexts of the design in which the step is done, by their `supports` and their parts
    let mut supported: Vec<usize> =
        model.links_in[step].iter().map(|&link| model.links[link].from).filter(|&from| model.items[from].kind == Kind::InteractionContext).collect();
    supported.sort_unstable();
    supported.dedup();
    let from = item.file;
    rsx! {
        li { key: "{label}",
            span { class: "n", "{label}" }
            span {
                {rich(model, state, from, &text)}
                if !upstreams.is_empty() { span { class: "upstreams", " (" {rich(model, state, from, &upstreams)} ")" } }
                if !outcomes.is_empty() { span { class: "out", "outcomes: " {rich(model, state, from, &outcomes)} } }
                if !supported.is_empty() {
                    span { class: "out supported",
                        "supported by: "
                        for context in supported { {chip(model, state, context)} }
                    }
                }
            }
        }
    }
}

/// A UCRequirement, a rule of an element, or a grant of an AccessRule, as a card under its owner: its ID, its name, its status, and, for
/// a requirement of a use case, the steps and the paths of the use case that cite it; its statement; its fields, its upstreams with their
/// parts, `applies_in`, and the actors, the scope, and the operations of a grant; and its body, each from the file of its owner, which
/// holds it.
pub(super) fn statement(model: &Model, state: State, part: usize) -> Element {
    let item = &model.items[part];
    let key = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let description = item.description.clone();
    let status = item.status().unwrap_or_default().to_string();
    let tone = tone(&status);
    let fields: Vec<_> = item.fields.iter().filter(|field| field.key != "status").cloned().collect();
    let (steps, paths) = if item.kind == Kind::UCRequirement { cited_at(model, part) } else { (Vec::new(), Vec::new()) };
    let step_word = if steps.len() == 1 { "step" } else { "steps" };
    let path_word = if paths.len() == 1 { "path" } else { "paths" };
    let both = !steps.is_empty() && !paths.is_empty();
    let at_title = model.items[model.top(part)].qid.clone();
    rsx! {
        div { key: "{key}", class: "statement",
            div { class: "head",
                {chip(model, state, part)}
                if !name.is_empty() { span { class: "title", "{name}" } }
                if !status.is_empty() { span { class: "sh-badge {tone}", "{status}" } }
                if !steps.is_empty() || !paths.is_empty() {
                    span { class: "at", title: "Where it applies: the steps and the paths of {at_title} that cite it",
                        "at"
                        if !steps.is_empty() {
                            " {step_word} "
                            for &step in steps.iter() { {part_chip(model, state, step)} }
                        }
                        if both { "," }
                        if !paths.is_empty() {
                            " {path_word} "
                            for &path in paths.iter() { {part_chip(model, state, path)} }
                        }
                    }
                }
            }
            if !description.is_empty() { p { class: "sh-desc", {rich(model, state, item.file, &description)} } }
            {fields_view(model, state, item.file, &fields)}
            {body_view(model, state, item.file, &item.body)}
        }
    }
}

/// Where a requirement of a use case applies: the steps, and the paths, of its use case that cite it, in the order of its file.
pub(super) fn cited_at(model: &Model, part: usize) -> (Vec<usize>, Vec<usize>) {
    let owner = model.top(part);
    let mut citing: Vec<usize> = model.links_in[part].iter().map(|&link| model.links[link].from).filter(|&from| from != part && model.top(from) == owner).collect();
    citing.sort_unstable();
    citing.dedup();
    let (paths, steps): (Vec<usize>, Vec<usize>) =
        citing.into_iter().filter(|&from| matches!(model.items[from].kind, Kind::ActionStep | Kind::ReferenceStep | Kind::Path)).partition(|&from| model.items[from].kind == Kind::Path);
    (steps, paths)
}

/// The context of an item in the tables of links: a Context is its own, and an item of the product has none.
pub(super) fn context_of(model: &Model, index: usize) -> Option<usize> {
    if model.items[index].kind == Kind::Context { Some(index) } else { model.items[index].context }
}

/// The order of the tables of links: by context, the items of the product first, the Context itself first in its context, then by ID.
pub(super) fn link_order(model: &Model, index: usize) -> (String, bool, Vec<(i128, String)>) {
    let context = context_of(model, index).map(|context| model.items[context].id.clone()).unwrap_or_default();
    (context, model.items[index].kind != Kind::Context, natural(&model.items[index].qid))
}

/// What the item and its parts link, one item per row, with whether it is an upstream.
pub(super) fn links_view(model: &Model, state: State, own: &[usize]) -> Element {
    let mut targets: BTreeMap<usize, bool> = BTreeMap::new();
    for &part in own {
        for &link in &model.links_out[part] {
            let link = &model.links[link];
            if !own.contains(&link.to) {
                *targets.entry(link.to).or_default() |= link.upstream;
            }
        }
    }
    if targets.is_empty() {
        return rsx! {};
    }
    let mut rows: Vec<(usize, bool)> = targets.into_iter().collect();
    rows.sort_by_cached_key(|&(target, _)| link_order(model, target));
    let count = rows.len();
    rsx! {
        section { class: "sh-sec",
            h2 { "Links" span { class: "sh-count", "{count}" } }
            table { class: "sh-links",
                tr { th { "Context" } th { "ID" } th { "Name" } th { "Upstream" } }
                for (target, upstream) in rows {
                    {link_row(model, state, target, Some(upstream), &[])}
                }
            }
        }
    }
}

/// What links the item or its parts, one item per row, with the steps of it that do, e.g. those of a use case.
pub(super) fn linked_by_view(model: &Model, state: State, index: usize, own: &[usize]) -> Element {
    let mut sources: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &part in own {
        for &link in &model.links_in[part] {
            let from = model.links[link].from;
            let top = model.top(from);
            if top == index {
                continue;
            }
            let via = sources.entry(top).or_default();
            if from != top && !via.contains(&from) {
                via.push(from);
            }
        }
    }
    if sources.is_empty() {
        return rsx! {};
    }
    let mut rows: Vec<(usize, Vec<usize>)> = sources.into_iter().collect();
    rows.sort_by_cached_key(|(top, _)| link_order(model, *top));
    for (_, via) in rows.iter_mut() {
        via.sort_unstable();
    }
    let count = rows.len();
    rsx! {
        section { class: "sh-sec",
            h2 { "Linked by" span { class: "sh-count", "{count}" } }
            table { class: "sh-links",
                tr { th { "Context" } th { "ID" } th { "Name" } th { "Steps" } }
                for (top, via) in rows {
                    {link_row(model, state, top, None, &via)}
                }
            }
        }
    }
}

/// A row of a table of links: the context, the ID, the name, then whether it is an upstream, or the steps that link.
pub(super) fn link_row(model: &Model, state: State, index: usize, upstream: Option<bool>, steps: &[usize]) -> Element {
    let key = model.items[index].qid.clone();
    let name = model.items[index].name.clone().unwrap_or_default();
    let context = context_of(model, index);
    rsx! {
        tr { key: "{key}",
            td { if let Some(context) = context { {chip(model, state, context)} } }
            td { {chip(model, state, index)} }
            td { class: "nm", "{name}" }
            td {
                match upstream {
                    Some(true) => rsx! { span { class: "upstream-mark", "yes" } },
                    Some(false) => rsx! {},
                    None => rsx! {
                        span { class: "via",
                            for &step in steps {
                                {part_chip(model, state, step)}
                            }
                        }
                    },
                }
            }
        }
    }
}

pub(super) fn labels_text(labels: &[(String, usize)]) -> String {
    labels.iter().map(|(label, _)| format!("[{label}]")).collect::<Vec<_>>().join(", ")
}

/// A link to an item: its kind tile and its qualified ID, and its name as a tooltip.
pub(super) fn chip(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let qid = item.qid.clone();
    let open = key_of(model, index);
    let name = item.name.clone().unwrap_or_default();
    rsx! {
        a { class: "chip", title: "{name}", onclick: move |event| state.click(&event, Page::Item(open.clone())),
            {kind_tile(model, index, false)}
            span { class: "sh-ref", "{qid}" }
        }
    }
}

/// The kind of an item in words, as the kind line of its page and the column Type of an index have it: the type of a model element, e.g.
/// Entity; the word of `check.py` for a kind of a folder of several kinds, e.g. Rule or System; or the kind spelled out, e.g. Use case.
pub(super) fn kind_words(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    match (item.kind, item.element_type()) {
        (Kind::ModelElement, Some(element_type)) => element_type.to_string(),
        (kind, _) => type_word(kind).map_or_else(|| spell(kind.name()), str::to_string),
    }
}

/// What the column Type of the index of a folder of several kinds says of a kind, as `check.py --fix` writes it, e.g. Rule for a
/// BusinessRule, or System for an ExternalSystem; none for a kind of a folder of its own.
pub(super) fn type_word(kind: Kind) -> Option<&'static str> {
    let word = match kind {
        Kind::ProductGoal => "Goal",
        Kind::ProductNonGoal => "Non-goal",
        Kind::Stakeholder => "Stakeholder",
        Kind::ExternalSpec => "Spec",
        Kind::Role => "Role",
        Kind::RoleGroup => "Role group",
        Kind::ExternalSystem => "System",
        Kind::BusinessRule => "Rule",
        Kind::ProductRequirement => "Requirement",
        Kind::AccessRule => "Access rule",
        Kind::Knowledge => "Knowledge",
        Kind::Review => "Review",
        _ => return None,
    };
    Some(word)
}

/// A name in camel case as words, in sentence case, its acronyms kept: `UseCase` as Use case, `UCRequirement` as UC requirement.
pub(super) fn spell(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut words: Vec<String> = Vec::new();
    for (at, &char) in chars.iter().enumerate() {
        let after_lower = at > 0 && chars[at - 1].is_lowercase();
        let acronym_ends = at > 0 && chars[at - 1].is_uppercase() && chars.get(at + 1).is_some_and(|next| next.is_lowercase());
        if words.is_empty() || (char.is_uppercase() && (after_lower || acronym_ends)) {
            words.push(String::new());
        }
        words.last_mut().expect("a word was pushed").push(char);
    }
    words
        .into_iter()
        .enumerate()
        .map(|(at, word)| if at > 0 && !word.chars().all(char::is_uppercase) { word.to_lowercase() } else { word })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A link to a part, by its label within the item that holds it, e.g. `3a1` for a step.
pub(super) fn part_chip(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let open = key_of(model, index);
    let label = if item.label.is_empty() { item.qid.clone() } else { item.label.clone() };
    let name = item.name.clone().unwrap_or_default();
    rsx! {
        a { key: "{open}", class: "part", title: "{name}", onclick: move |event| state.click(&event, Page::Item(open.clone())), "{label}" }
    }
}

/// A text of the specification, of the file `from`, by its index in `Model::files`, with its links to items clickable, its inline links
/// opening what they name, resolved from the file, its code in code, and its broken links marked.
pub(super) fn rich(model: &Model, state: State, from: usize, text: &str) -> Element {
    let parts = segments(model, text);
    rsx! {
        for (position, segment) in parts.into_iter().enumerate() {
            {segment_view(model, state, from, position, segment)}
        }
    }
}

pub(super) fn segment_view(model: &Model, state: State, from: usize, position: usize, segment: Segment) -> Element {
    match segment {
        Segment::Text(text) => rsx! { span { key: "{position}", "{text}" } },
        Segment::Code(code) => rsx! { code { key: "{position}", "{code}" } },
        Segment::Link { text, target: Some(target), .. } => {
            let open = key_of(model, target);
            let title = model.items[target].name.clone().unwrap_or_default();
            // A term of the product's language is underlined with dots; any other item is named by its ID, a link in mono
            let class = if model.items[target].kind.is_language() { "sh-term" } else { "sh-ref" };
            rsx! {
                a { key: "{position}", class: "{class}", title: "{title}", onclick: move |event| state.click(&event, Page::Item(open.clone())), "{text}" }
            }
        }
        Segment::Link { text, target: None, .. } => rsx! { span { key: "{position}", class: "broken", title: "names no item", "{text}" } },
        Segment::Inline { text, target } => inline_link(model, state, from, position, &text, &target),
    }
}

/// A text of the specification as plain text: its links by their labels, its code without its backticks.
pub(super) fn plain(model: &Model, text: &str) -> String {
    segments(model, text)
        .into_iter()
        .map(|segment| match segment {
            Segment::Text(text) | Segment::Code(text) => text,
            Segment::Link { text, .. } | Segment::Inline { text, .. } => text,
        })
        .collect()
}

/// Scrolls the page on the right to an element of it, once the page has been drawn.
pub(super) fn scroll_to(id: &str) {
    let _ = document::eval(&format!("setTimeout(() => document.getElementById('{id}')?.scrollIntoView({{ block: 'center' }}), 200);"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelled() {
        assert_eq!(spell("UseCase"), "Use case");
        assert_eq!(spell("UCRequirement"), "UC requirement");
        assert_eq!(spell("ProductNonGoal"), "Product non goal");
        assert_eq!(spell_key("success_guarantee"), "Success guarantee");
    }
}
