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
        return no_product(&hub);
    };
    match &page {
        Page::Product(_) => home(&model, state, None),
        Page::Item(_) => match model.by_qid.get(local) {
            Some(&index) => item_page(&model, state, index),
            // --open takes the path of a folder, a group, or a Feature too, e.g. `shop:actors/guests` or `shop:normative/pos`
            None if find_group(&groups(&model), folder_shown(&model, local)).is_some() => collection_page(&model, state, local),
            None if local == GLOSSARY && model.glossary.is_some() => rsx! { GlossaryPage { product: name_of(&model) } },
            None => home(&model, state, Some(local)),
        },
        Page::Collection(_) if local == GLOSSARY && model.glossary.is_some() => rsx! { GlossaryPage { product: name_of(&model) } },
        Page::Collection(_) => collection_page(&model, state, local),
        Page::Hub(_) => rsx! {},
    }
}

/// The page of a hub with no product, in place of the Product page of its first product: that there is none, and where one would be.
fn no_product(hub: &Hub) -> Element {
    let root = hub.workspace.as_ref().map(|workspace| workspace.root.clone()).or_else(|| crate::ROOT.get().cloned()).unwrap_or_default();
    let folder = root.display().to_string();
    let named = hub.workspace.as_ref().map(|workspace| workspace.config.products.join(", "));
    rsx! {
        article {
            h1 { "No product here" }
            p { class: "sh-desc", "There is no product in " code { "{folder}" } "." }
            p {
                match named {
                    Some(named) if !named.is_empty() => rsx! { "The products of this specifications hub go in " code { "{named}" } ", as its " code { "hub.yml" } " names it: a folder each, with an " code { "_index.md" } " and its collections, such as " code { "goals/" } "." },
                    Some(_) => rsx! { "The " code { "hub.yml" } " of this specifications hub names no folder of products." },
                    None => rsx! { "A product is a folder with an " code { "_index.md" } " and its collections, such as " code { "goals/" } ": the folder opened, one right in it, or one in its " code { "products/" } " or its " code { "specs/products/" } "." },
                }
            }
        }
    }
}

/// The page of a folder, a collection or a subfolder, or of a group of the items of a folder: its title; the text of the index of the
/// folder before its first `##`, or what the group holds, from its header, and the paragraph before its table; its groups, its
/// subfolders, or the Contexts of `contexts`; not its items and its Features, which the tree shows, but the components of a design system,
/// a card each. A Feature has
/// a page of its own. The page of a model shows the preview of its ER diagram too, before its groups.
pub(super) fn collection_page(model: &Model, state: State, path: &str) -> Element {
    let path = folder_shown(model, path);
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
    let shared = shared_folder(path);
    let folder = of_folder.map_or(path, |(index, _)| index.path.as_str());
    let text = match (of_folder, shared) {
        (Some((_, of)), _) => [vec![of.description.clone(), String::new()], of.text.clone()].concat(),
        (None, Some(shared)) => vec![shared.text.to_string()],
        (None, None) => model.index_by_path.get(path).map_or(Vec::new(), |&index| model.indexes[index].text.clone()),
    };
    // The design of the product names the design systems of the Library that it takes, `- ds:`, which its page shows as a row of links,
    // Library design systems, as everything taken from the Library is shown, and not as text
    let taken: Vec<String> = if path == "design" {
        let mut names: Vec<String> = model.designs.iter().filter(|design| design.of == (DesignOf::System { library: true })).map(|design| design.name.clone()).collect();
        names.sort_by_key(|name| natural(name));
        names
    } else {
        Vec::new()
    };
    let text: Vec<String> = if taken.is_empty() { text } else { text.into_iter().filter(|line| !line.starts_with("- ds:")).collect() };
    let file = match (of_folder, shared) {
        (Some((index, of)), _) => format!("{}:{}", model.files[readme_of(model, &index.path)], of.line),
        (None, Some(shared)) => shared.collection.to_string(),
        (None, None) => path.to_string(),
    };
    // The index of the folder, whose links its text resolves from
    let from = readme_of(model, folder);
    let in_context = path.strip_prefix("contexts/").and_then(|rest| rest.split_once('/')).and_then(|(context, _)| model.by_qid.get(context).copied());
    let collection = !path.contains('/') || (in_context.is_some() && path.matches('/').count() == 2);
    // A folder of the design says what it is in the fields of its index, which the page shows as fields, not as text
    let design = model.design_at(path);
    let label = match (of_folder, design.map(|design| &design.of)) {
        (Some(_), _) => "Group",
        (None, None) if shared.is_some() => "Group",
        (None, Some(DesignOf::System { .. })) => "Design system",
        (None, Some(DesignOf::Channel)) => "Channel design",
        (None, Some(DesignOf::Extension)) => "Extension of a design system",
        (None, None) if collection => "Collection",
        (None, None) => "Subfolder",
    };
    // A group is of its folder, then of its context, if any; a folder of its context
    let joint = if of_folder.is_some() { "·" } else { "of" };
    // Its groups, its subfolders, or its Contexts, each a row; its Features are rows of the table of its items
    let contexts: Vec<&Group> = group.children.iter().filter(|child| child.head.is_some()).collect();
    let (grouped, subfolders): (Vec<&Group>, Vec<&Group>) =
        group.children.iter().filter(|child| child.head.is_none() && child.feature.is_none()).partition(|child| shared_folder(&child.key).is_some() || model.group(&child.key).is_some());
    let star = Star::Group(format!("{}:{path}", name_of(model)));
    let starred = state.is_starred(&star);
    // The navigation map of a channel, which the checker writes in the folder of its design, opens in a window of its own
    let map = path.strip_prefix("design/channels/").filter(|rest| !rest.contains('/')).and_then(|channel| map_of(model, channel));
    let root = model.root.to_string_lossy().into_owned();
    // The ER diagram of a model with an entity; a preview of its own per model, as its filter keeps its text
    let diagram = Graph::of(model, path).map(|graph| {
        let page = graph.key.clone();
        let preview = rsx! {
            for graph in [graph] {
                ErPreview { key: "{graph.key}", graph }
            }
        };
        sections_view(state, &page, vec![Section::plain("sec-er", "ER diagram", 0, preview).uncounted()])
    });
    // A design system of the product, or the extension of it of a channel, shows its components as cards
    let cards = design.filter(|design| matches!(design.of, DesignOf::System { .. } | DesignOf::Extension)).and_then(|_| {
        let page = format!("{}:{path}", name_of(model));
        let of = CardsOf::Product { product: name_of(model), path: path.to_string() };
        let section = state.hub.read().as_ref().map(|hub| components_section(&page, hub, of))?;
        Some(sections_view(state, &page, vec![section]))
    });
    // The groups of its components show in the section Components, as chips and headings, not as rows of Groups or of Subfolders too
    let (grouped, subfolders) = if cards.is_some() {
        let (components, under) = (format!("{path}/components"), format!("{path}/components/"));
        let of_components = |child: &&Group| model.group(&child.key).is_some_and(|(index, _)| index.path == components);
        (grouped.into_iter().filter(|child| !of_components(child)).collect(), subfolders.into_iter().filter(|child| !child.key.starts_with(&under)).collect())
    } else {
        (grouped, subfolders)
    };
    rsx! {
        article {
            div { class: "sh-head",
                div { class: "kindline",
                    span { class: "fi product", {icon(folder_icon(path))} }
                    span { "{label}" }
                    if of_folder.is_some() { span { "of" } {folder_chip(model, state, folder)} }
                    if let Some(shared) = shared { span { "of" } {folder_chip(model, state, shared.collection)} }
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
            if !taken.is_empty() {
                dl { class: "sh-fields",
                    dt { "Library design systems" }
                    dd {
                        ul { class: "plain",
                            for name in taken {
                                li { key: "{name}", {library_chip(state, &format!("design-systems/{name}"), &name, "")} }
                            }
                        }
                    }
                }
            }
            match design {
                Some(design) => rsx! { {design_view(model, state, design)} },
                None => rsx! { {text_view(model, state, from, &text)} },
            }
            if let Some(diagram) = diagram { {diagram} }
            if let Some(cards) = cards { {cards} }
            {children_section(model, state, "Contexts", &contexts)}
            {children_section(model, state, "Groups", &grouped)}
            {children_section(model, state, "Subfolders", &subfolders)}
        }
    }
}

/// The index of a folder, `_index.md`, or `README.md` of before 0.21, by its index in `Model::files`; the root index, the first file, when
/// the folder has none.
pub(super) fn readme_of(model: &Model, folder: &str) -> usize {
    let file = |name: &str| model.file_by_path.get(&format!("{folder}/{name}")).copied();
    file("_index.md").or_else(|| file("README.md")).unwrap_or_default()
}

/// What a folder of the design says in its index: its description, its fields, and its body, such as the foundations of a design system.
/// A channel design names its design system, a link to its page, and where it starts; a design system its class, its themes, its layouts,
/// and its frame, if any; a channel design shows the frame of its channel too, which its extension or its design system names.
pub(super) fn design_view(model: &Model, state: State, design: &Design) -> Element {
    let from = design.file;
    let description = design.description.clone();
    let frame = (design.of == DesignOf::Channel).then(|| model.frame_of(&design.name)).flatten().map(|(of, frame)| (of.file, frame.value.clone()));
    let more = rsx! {
        if let Some((file, value)) = frame {
            dt { "Frame" }
            dd { span { {rich(model, state, file, &value)} } }
        }
    };
    rsx! {
        if !description.is_empty() { p { class: "sh-desc", {rich(model, state, from, &description)} } }
        dl { class: "sh-fields",
            for field in design.fields.iter() {
                if field.key == "ds" {
                    dt { key: "{field.key}-term", "Design system" }
                    dd { {ds_link(model, state, field.value.trim())} }
                } else {
                    {field_row(model, state, from, field)}
                }
            }
            {more}
        }
        {body_view(model, state, from, &design.body)}
    }
}

/// The design systems that `- ds:` of a design names, separated by commas, each a link, `system_link`: one of the Library, which the
/// product takes, a link to it there, as everything taken from the Library is; one of the product, a link to its folder.
fn ds_link(model: &Model, state: State, value: &str) -> Element {
    let names: Vec<String> = value.split(',').map(|name| name.trim().trim_matches('`').to_string()).filter(|name| !name.is_empty()).collect();
    rsx! {
        for (at, name) in names.into_iter().enumerate() {
            span { key: "{name}",
                if at > 0 { ", " }
                {system_link(model, state, &name)}
            }
        }
    }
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
    // What it holds, from the file that says it: the Context, or the index of the folder of the group, or of the folder itself
    let (target, sentence, from) = match (group.head, model.group(&group.key), shared_folder(&group.key)) {
        (Some(head), ..) => (page_of(model, head), first_sentence(&model.items[head].description), model.items[head].file),
        (None, Some((index, of)), _) => (collection_page_of(model, &group.key), of.description.clone(), readme_of(model, &index.path)),
        (None, None, Some(shared)) => (collection_page_of(model, shared.path), shared.text.to_string(), readme_of(model, shared.collection)),
        (None, None, None) => {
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

/// A Scenario on the page of its Feature: its ID, its name, its status, whether it is of a non-functional requirement, how far it
/// is implemented, what it verifies, and its steps.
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
                {item_sign(model, scenario)}
            }
            {verifies_line(model, state, scenario)}
            {gherkin_steps(&item.steps)}
        }
    }
}

/// What a Scenario verifies, the items that its tags name, in the order of its file, a chip each; a tag that names no item as written, which
/// opens nothing. None for a Scenario with no such tag.
pub(super) fn verifies_line(model: &Model, state: State, scenario: usize) -> Element {
    let tags = &model.items[scenario].upstreams;
    if tags.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "sh-verifies",
            span { "Verifies" }
            for (at, (tag, _)) in tags.iter().enumerate() {
                Fragment { key: "{at}",
                    match model.resolve(tag) {
                        Some(item) => chip_titled(model, state, item, verified_name(model, item)),
                        None => rsx! { span { class: "unlinked", title: "names no item of the product", "{tag}" } },
                    }
                }
            }
        }
    }
}

/// The name of an item that a Scenario verifies; of a main path, which has none, that of its use case, which it is the main path of.
fn verified_name(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    match (&item.name, item.parent) {
        (Some(name), _) => name.clone(),
        (None, Some(parent)) if item.kind == Kind::Path && item.label == "main" => {
            let use_case = &model.items[parent];
            format!("The main path of {} {}", use_case.qid, use_case.name.as_deref().unwrap_or_default()).trim_end().to_string()
        }
        _ => String::new(),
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
