//! The pages: the Product page, the page of a folder, of a group, or of a Feature, and the page of an item, with its parts and its
//! links.

use super::*;

mod item;
mod linked;

pub(super) use item::*;
pub(super) use linked::*;

#[component]
pub(super) fn PageView() -> Element {
    let state = use_context::<State>();
    // The bar of the sections of the page of an item marks the section in view, and goes to one, by a script of its own
    use_hook(|| {
        let _ = document::eval(SECTIONS_SCRIPT);
    });
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! { p { class: "status", "Reading the specification..." } };
    };
    // A page is drawn from the model of its product; a page whose product is gone shows the first product
    let page = state.page.read().clone();
    let local = match &page {
        Page::Product(_) => "",
        Page::Item(key) | Page::Collection(key) => hub::split(key).1,
        Page::Hub(key) => return hub_page(&hub, state, key),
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
        Page::Hub(_) => rsx! {},
    }
}

/// The page of a folder, a collection or a subfolder, or of a group of the items of a folder: its title; the text of the index of the
/// folder before its first `##`, or what the group holds, from its header, and the paragraph before its table; its groups, its
/// subfolders, or the Contexts of `contexts`; then the table of its items and its Features, as the checker writes it. A Feature has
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
    // The navigation map of a channel, which the checker writes in the folder of its design, opens in a window of its own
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

/// The columns of the table of the items of a folder, as the checker writes them in its README.md.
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
            | Kind::EntityGrant
            | Kind::ChannelGrant
            | Kind::Knowledge
            | Kind::UseCase
    )
}

/// The columns of the table of the items of a folder, by its path, as the loader of `uspecs.py` reads the folder: one kind, several kinds,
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

/// The table of the items and the Features of a folder or of a group, sorted by their IDs, with the columns that the checker writes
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

/// The variants of a Variation, in the order its `variants` names them, with the regions of each, as the checker lists them.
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
            Some((word, rest)) if GHERKIN_WORDS.contains(&word) => (word, rest),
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
