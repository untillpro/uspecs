//! The window: the model browser on the left, and the page of the selected item on the right, with what it links and what links it.
//!
//! The UI only reads snapshots of the model that `watch` sends; nothing here reads a file.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use dioxus::html::input_data::MouseButton;
use dioxus::html::point_interaction::PointerInteraction;
use dioxus::prelude::*;
use uspecs_model::text::{segments, Segment};
use uspecs_model::{natural, Bullet, Kind, Model};

const CSS: &str = include_str!("style.css");

/// What the right side shows: the Product, an item by its qualified ID, or a collection or a topic by its path.
#[derive(Clone, Debug, PartialEq)]
enum Page {
    Product,
    Item(String),
    Collection(String),
}

/// A page of the history, with the scroll position it was left at.
#[derive(Clone, Debug)]
struct Entry {
    page: Page,
    scroll: f64,
}

#[derive(Clone, Copy)]
struct State {
    model: Signal<Option<Arc<Model>>>,
    page: Signal<Page>,
    back: Signal<Vec<Entry>>,
    forward: Signal<Vec<Entry>>,
    filter: Signal<String>,
    /// The toggles next to the filter: only the items with `// TODO` marks, and only those with problems.
    todo_only: Signal<bool>,
    problems_only: Signal<bool>,
    /// The groups of the browser that are open, by their paths; every group starts closed.
    expanded: Signal<HashSet<String>>,
}

impl State {
    /// Opens a page from a link or the browser: the page left goes on Back at its scroll position, Forward empties, and the page
    /// opened starts at its top.
    fn open(self, page: Page) {
        if *self.page.peek() == page {
            return;
        }
        spawn(async move {
            let scroll = page_scroll().await;
            let mut state = self;
            let current = state.page.peek().clone();
            state.back.write().push(Entry { page: current, scroll });
            state.forward.write().clear();
            state.page.set(page);
            scroll_page_to(0.0);
        });
    }

    fn go_back(self) {
        self.step(self.back, self.forward);
    }

    fn go_forward(self) {
        self.step(self.forward, self.back);
    }

    /// Back or Forward: the page left goes on the other stack at its scroll position, and the page returned to opens where it was left.
    fn step(self, mut from: Signal<Vec<Entry>>, mut to: Signal<Vec<Entry>>) {
        spawn(async move {
            let scroll = page_scroll().await;
            let Some(entry) = from.write().pop() else { return };
            let mut state = self;
            let current = state.page.peek().clone();
            to.write().push(Entry { page: current, scroll });
            state.page.set(entry.page);
            scroll_page_to(entry.scroll);
        });
    }

    fn toggle(mut self, key: &str) {
        let mut expanded = self.expanded.write();
        if !expanded.remove(key) {
            expanded.insert(key.to_string());
        }
    }
}

#[component]
pub fn App() -> Element {
    let model = use_signal(|| None::<Arc<Model>>);
    let page = use_signal(|| crate::OPEN.get().cloned().map_or(Page::Product, Page::Item));
    let back = use_signal(Vec::<Entry>::new);
    let forward = use_signal(Vec::<Entry>::new);
    let filter = use_signal(String::new);
    let todo_only = use_signal(|| false);
    let problems_only = use_signal(|| false);
    let expanded = use_signal(HashSet::<String>::new);
    let state = use_context_provider(|| State { model, page, back, forward, filter, todo_only, problems_only, expanded });
    // Alt+Left and Alt+Right, wherever the focus is
    use_hook(move || {
        spawn(async move {
            let mut keys = document::eval(
                r#"
                window.addEventListener('keydown', (event) => {
                    if (event.altKey && event.key === 'ArrowLeft') { event.preventDefault(); dioxus.send('back'); }
                    if (event.altKey && event.key === 'ArrowRight') { event.preventDefault(); dioxus.send('forward'); }
                });
                await new Promise(() => {});
                "#,
            );
            while let Ok(key) = keys.recv::<String>().await {
                match key.as_str() {
                    "back" => state.go_back(),
                    "forward" => state.go_forward(),
                    _ => {}
                }
            }
        });
    });
    use_hook(move || {
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<Arc<Model>>();
        let root = crate::ROOT.get().cloned().expect("ROOT is set before launch");
        std::thread::spawn(move || crate::watch::run(root, sender));
        let mut model = model;
        spawn(async move {
            while let Some(next) = receiver.recv().await {
                model.set(Some(next));
            }
        });
    });
    // The page opened, from a link, the browser, or --open: its groups open down to it, and it scrolls into view
    use_effect(move || {
        let page = state.page.read().clone();
        let Some(model) = (*state.model.read()).clone() else { return };
        // --open with the path of a collection or a topic opens its page
        if let Page::Item(id) = &page
            && !model.by_qid.contains_key(id)
            && find_group(&groups(&model), id).is_some()
        {
            let mut current = state.page;
            current.set(Page::Collection(id.clone()));
            return;
        }
        let mut expanded = state.expanded;
        let missing: Vec<String> = reveal(&model, &page).into_iter().filter(|key| !expanded.peek().contains(key)).collect();
        if !missing.is_empty() {
            expanded.write().extend(missing);
        }
        let _ = document::eval("setTimeout(() => document.querySelector('.browser .selected')?.scrollIntoView({ block: 'nearest' }), 60);");
    });

    rsx! {
        style { {CSS} }
        div {
            class: "app",
            // The back and forward buttons of a mouse
            onmouseup: move |event| match event.trigger_button() {
                Some(MouseButton::Fourth) => state.go_back(),
                Some(MouseButton::Fifth) => state.go_forward(),
                _ => {}
            },
            Header {}
            div { class: "body",
                nav { class: "browser", Browser {} }
                main { class: "page", PageView {} }
            }
        }
    }
}

/// The scroll position of the page on the right.
async fn page_scroll() -> f64 {
    document::eval("return document.querySelector('main.page')?.scrollTop ?? 0;").join::<f64>().await.unwrap_or(0.0)
}

/// Scrolls the page on the right to a position, once the page has been drawn.
fn scroll_page_to(top: f64) {
    let _ = document::eval(&format!("setTimeout(() => {{ const page = document.querySelector('main.page'); if (page) page.scrollTop = {top}; }}, 50);"));
}

/// The groups of the browser down to a page: the collection or the topic of an item, and those that hold it.
fn reveal(model: &Model, page: &Page) -> Vec<String> {
    let path = match page {
        Page::Item(qid) => match model.by_qid.get(qid) {
            Some(&index) => model.collection_of(model.top(index)).to_string(),
            None => qid.clone(),
        },
        Page::Collection(path) => path.clone(),
        Page::Product => return Vec::new(),
    };
    let mut keys = Vec::new();
    let mut prefix = String::new();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(part);
        keys.push(prefix.clone());
    }
    keys
}

#[component]
fn Header() -> Element {
    let state = use_context::<State>();
    let model = (*state.model.read()).clone();
    let can_go_back = !state.back.read().is_empty();
    let can_go_forward = !state.forward.read().is_empty();
    let mut filter = state.filter;
    let title = model.as_ref().and_then(|model| model.product.as_ref()).map_or("uspecsui".to_string(), |product| product.title.clone());
    let summary = match &model {
        Some(model) => format!(
            "{} items · {} problems · {} TODO · {} files, {} read in {:.0} ms",
            model.items.len(),
            model.problems.len(),
            model.todo_count(),
            model.stats.files,
            model.stats.parsed,
            model.stats.millis
        ),
        None => "Reading...".to_string(),
    };
    // The number of items that each toggle leaves, as the browser counts them: an item with its parts
    let (with_todos, with_problems) = model.as_ref().map_or((0, 0), |model| {
        let badges = badges(model);
        (badges.todos.iter().filter(|&&count| count > 0).count(), badges.problems.iter().filter(|&&count| count > 0).count())
    });
    let mut todo_only = state.todo_only;
    let mut problems_only = state.problems_only;
    let todo_class = if *todo_only.read() { "toggle on" } else { "toggle" };
    let problems_class = if *problems_only.read() { "toggle on" } else { "toggle" };
    rsx! {
        header {
            button { class: "back", disabled: !can_go_back, title: "Back (Alt+Left)", onclick: move |_| state.go_back(), "←" }
            button { class: "back", disabled: !can_go_forward, title: "Forward (Alt+Right)", onclick: move |_| state.go_forward(), "→" }
            a { class: "product", title: "The product", onclick: move |_| state.open(Page::Product), "{title}" }
            input {
                class: "filter",
                r#type: "search",
                placeholder: "Filter by ID or name",
                value: "{filter}",
                oninput: move |event| filter.set(event.value()),
            }
            button {
                class: "{todo_class}",
                title: "Only the items with // TODO marks",
                onclick: move |_| {
                    let on = *todo_only.peek();
                    todo_only.set(!on);
                },
                "TODO "
                span { class: "count", "{with_todos}" }
            }
            button {
                class: "{problems_class}",
                title: "Only the items with problems",
                onclick: move |_| {
                    let on = *problems_only.peek();
                    problems_only.set(!on);
                },
                "Problems "
                span { class: "count", "{with_problems}" }
            }
            span { class: "summary", "{summary}" }
        }
    }
}

// --- the model browser

/// A group of the browser: a collection, a topic, or a Context, with the groups within it and its items.
struct Group {
    /// The path of the collection or the topic, e.g. `actors/guests`; of a Context, the path of its collections, e.g. `contexts/payment`.
    key: String,
    title: String,
    /// The Context whose page the title opens; none for a collection or a topic, whose title opens its own page.
    head: Option<usize>,
    rows: Vec<usize>,
    children: Vec<Group>,
}

/// The collections of the Product, in the order of the format.
const COLLECTIONS: [&str; 11] = ["origins", "goals", "actors", "channels", "variations", "model", "normative", "constraints", "journeys", "contexts", "verification"];
/// The collections of a Context, in the order of the format.
const CONTEXT_COLLECTIONS: [&str; 3] = ["model", "uc", "verification"];

/// What the browser shows: the items whose ID or name holds the text, and with the toggles on, only those with `// TODO` marks,
/// or with problems, in them or in their parts.
struct Filter {
    text: String,
    todo: bool,
    problems: bool,
}

impl Filter {
    fn active(&self) -> bool {
        !self.text.is_empty() || self.todo || self.problems
    }

    fn matches(&self, model: &Model, badges: &Badges, index: usize) -> bool {
        let item = &model.items[index];
        let text = self.text.is_empty()
            || item.qid.to_lowercase().contains(&self.text)
            || item.name.as_deref().is_some_and(|name| name.to_lowercase().contains(&self.text));
        text && (!self.todo || badges.todos[index] > 0) && (!self.problems || badges.problems[index] > 0)
    }
}

/// What the views of the browser share.
struct View<'a> {
    model: &'a Model,
    state: State,
    filter: &'a Filter,
    page: &'a Page,
    expanded: &'a HashSet<String>,
    badges: &'a Badges,
}

/// The counts that a row shows, of the item and of its parts.
struct Badges {
    problems: Vec<usize>,
    todos: Vec<usize>,
}

fn badges(model: &Model) -> Badges {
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

/// The groups of the browser: the collections of the Product, each with its topics, then its own items, and the Contexts, each with
/// its collections. The parts of an item, such as the steps of a use case and the rules of an element, are on its page.
fn groups(model: &Model) -> Vec<Group> {
    let mut rows: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, item) in model.items.iter().enumerate() {
        if !item.kind.is_part() && !item.is_element_rule() && item.kind != Kind::Context {
            rows.entry(model.collection_of(index)).or_default().push(index);
        }
    }
    COLLECTIONS.iter().filter_map(|name| collection_group(model, name, &rows)).collect()
}

fn collection_group(model: &Model, path: &str, rows: &HashMap<&str, Vec<usize>>) -> Option<Group> {
    let children: Vec<Group> = if path == "contexts" {
        model
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.kind == Kind::Context)
            .map(|(context, item)| {
                let key = format!("contexts/{}", item.id);
                let children = CONTEXT_COLLECTIONS.iter().filter_map(|name| collection_group(model, &format!("{key}/{name}"), rows)).collect();
                Group { key, title: item.id.clone(), head: Some(context), rows: Vec::new(), children }
            })
            .collect()
    } else {
        let mut topics: Vec<&str> =
            model.indexes.iter().map(|index| index.path.as_str()).filter(|other| other.rsplit_once('/').is_some_and(|(parent, _)| parent == path)).collect();
        topics.sort_by_key(|topic| natural(topic));
        topics.into_iter().filter_map(|topic| collection_group(model, topic, rows)).collect()
    };
    let own = rows.get(path).cloned().unwrap_or_default();
    let index = model.index_by_path.get(path).map(|&index| &model.indexes[index]);
    if own.is_empty() && children.is_empty() && index.is_none() {
        return None;
    }
    let title = index.map_or_else(|| path.rsplit('/').next().unwrap_or(path).to_string(), |index| index.title.clone());
    Some(Group { key: path.to_string(), title, head: None, rows: own, children })
}

fn find_group<'a>(groups: &'a [Group], key: &str) -> Option<&'a Group> {
    groups.iter().find_map(|group| if group.key == key { Some(group) } else { find_group(&group.children, key) })
}

fn total(group: &Group) -> usize {
    group.rows.len() + group.children.iter().map(total).sum::<usize>()
}

fn visible(view: &View, group: &Group) -> usize {
    let matches = |index: usize| view.filter.matches(view.model, view.badges, index);
    let head = usize::from(group.head.is_some_and(matches));
    head + group.rows.iter().filter(|&&index| matches(index)).count() + group.children.iter().map(|child| visible(view, child)).sum::<usize>()
}

#[component]
fn Browser() -> Element {
    let state = use_context::<State>();
    let Some(model) = (*state.model.read()).clone() else {
        return rsx! { p { class: "status", "Reading..." } };
    };
    let filter = Filter { text: state.filter.read().to_lowercase(), todo: *state.todo_only.read(), problems: *state.problems_only.read() };
    let page = state.page.read().clone();
    let expanded = state.expanded.read().clone();
    let groups = groups(&model);
    let badges = badges(&model);
    let view = View { model: &model, state, filter: &filter, page: &page, expanded: &expanded, badges: &badges };
    rsx! {
        for group in groups.iter() {
            {group_view(&view, group, 0)}
        }
    }
}

/// A group: its head, which opens its page, with an arrow that opens or closes it; when open, its groups, then its items.
fn group_view(view: &View, group: &Group, depth: usize) -> Element {
    let model = view.model;
    let state = view.state;
    let filtering = view.filter.active();
    let count = if filtering { visible(view, group) } else { total(group) };
    if filtering && count == 0 {
        return rsx! {};
    }
    let open = filtering || view.expanded.contains(&group.key);
    let key = group.key.clone();
    let toggle = group.key.clone();
    let title = group.title.clone();
    let target = match group.head {
        Some(head) => Page::Item(model.items[head].qid.clone()),
        None => Page::Collection(group.key.clone()),
    };
    let head_class = if *view.page == target { "group-head selected" } else { "group-head" };
    let title_class = if group.head.is_some() { "title context" } else { "title" };
    let status = group.head.and_then(|head| model.items[head].status()).unwrap_or_default().to_string();
    let chevron = if open { "▾" } else { "▸" };
    let indent = 4 + depth * 14;
    let rows: Vec<usize> = group.rows.iter().copied().filter(|&index| view.filter.matches(model, view.badges, index)).collect();
    rsx! {
        div { key: "{key}", class: "group",
            div { class: "{head_class}", style: "padding-left: {indent}px",
                span { class: "chevron", onclick: move |_| state.toggle(&toggle), "{chevron}" }
                a { class: "{title_class}", onclick: move |_| state.open(target.clone()), "{title}" }
                if !status.is_empty() { span { class: "status {status}", "{status}" } }
                span { class: "count", "{count}" }
            }
            if open {
                for child in group.children.iter() {
                    {group_view(view, child, depth + 1)}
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

fn row(view: &View, index: usize, depth: usize) -> Element {
    let state = view.state;
    let item = &view.model.items[index];
    let qid = item.qid.clone();
    let open = Page::Item(item.qid.clone());
    let class = if *view.page == open { "row selected" } else { "row" };
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let problems = view.badges.problems[index];
    let todos = view.badges.todos[index];
    let type_name = type_of(view.model, index);
    let indent = 22 + depth * 14;
    rsx! {
        li { key: "{qid}", class: "{class}", style: "padding-left: {indent}px", title: "{name}", onclick: move |_| state.open(open.clone()),
            span { class: "id", "{qid}" }
            span { class: "name", "{name}" }
            span { class: "detail", "{type_name}" }
            if problems > 0 { span { class: "badge problem", title: "problems", "{problems}" } }
            if todos > 0 { span { class: "badge todo", title: "// TODO marks", "{todos}" } }
            if !status.is_empty() { span { class: "status {status}", "{status}" } }
        }
    }
}

/// The type of an item as a row shows it: the type of a ModelElement, e.g. Entity, and the kind of any other item, e.g. Role.
fn type_of(model: &Model, index: usize) -> String {
    let item = &model.items[index];
    match (item.kind, item.element_type()) {
        (Kind::ModelElement, Some(element_type)) => element_type.to_string(),
        (kind, _) => kind.name().to_string(),
    }
}

// --- the pages

#[component]
fn PageView() -> Element {
    let state = use_context::<State>();
    let Some(model) = (*state.model.read()).clone() else {
        return rsx! { p { class: "status", "Reading the specification..." } };
    };
    let page = state.page.read().clone();
    match &page {
        Page::Product => home(&model, state, None),
        Page::Item(qid) => match model.by_qid.get(qid) {
            Some(&index) => item_page(&model, state, index),
            // --open takes the path of a collection or a topic too, e.g. `actors/guests`
            None if find_group(&groups(&model), qid).is_some() => collection_page(&model, state, qid),
            None => home(&model, state, Some(qid)),
        },
        Page::Collection(path) => collection_page(&model, state, path),
    }
}

/// The page of a collection or a topic: its title, the text of its index before its first `##`, its topics, or the Contexts of
/// `contexts`, then its items.
fn collection_page(model: &Model, state: State, path: &str) -> Element {
    let groups = groups(model);
    let Some(group) = find_group(&groups, path) else {
        return home(model, state, Some(path));
    };
    let title = group.title.clone();
    let text = model.index_by_path.get(path).map_or(Vec::new(), |&index| model.indexes[index].text.clone());
    let in_context = path.strip_prefix("contexts/").and_then(|rest| rest.split_once('/')).and_then(|(context, _)| model.by_qid.get(context).copied());
    let label = if in_context.is_some() || !path.contains('/') { "Collection" } else { "Topic" };
    let children_title = if path == "contexts" { "Contexts" } else { "Topics" };
    let item_count = group.rows.len();
    rsx! {
        article {
            div { class: "kind", "{label}" }
            h1 { "{title}" }
            p { class: "meta",
                if let Some(context) = in_context { span { "of " } {chip(model, state, context)} }
                span { class: "file", "{path}" }
            }
            {text_view(model, state, &text)}
            if !group.children.is_empty() {
                section {
                    h2 { "{children_title}" span { class: "count", "{group.children.len()}" } }
                    table { class: "links",
                        for child in group.children.iter() {
                            {topic_row(model, state, child)}
                        }
                    }
                }
            }
            if item_count > 0 {
                section {
                    h2 { "Items" span { class: "count", "{item_count}" } }
                    table { class: "links",
                        tr { th { "ID" } th { "Name" } th { "Type" } th { "Status" } }
                        for &index in group.rows.iter() {
                            {item_row(model, state, index)}
                        }
                    }
                }
            }
        }
    }
}

/// A topic, a collection of a Context, or a Context on the page that holds it: its title, the first sentence of what it holds, and
/// its number of items.
fn topic_row(model: &Model, state: State, group: &Group) -> Element {
    let key = group.key.clone();
    let title = group.title.clone();
    let (target, sentence) = match group.head {
        Some(head) => (Page::Item(model.items[head].qid.clone()), first_sentence(&model.items[head].description)),
        None => {
            let text = model.index_by_path.get(&group.key).map_or(String::new(), |&index| paragraph(&model.indexes[index].text));
            (Page::Collection(group.key.clone()), first_sentence(&text))
        }
    };
    let count = total(group);
    rsx! {
        tr { key: "{key}",
            td { a { class: "chip", onclick: move |_| state.open(target.clone()), "{title}" } }
            td { class: "name", {rich(model, state, &sentence)} }
            td { class: "number", "{count}" }
        }
    }
}

fn item_row(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let key = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let type_name = type_of(model, index);
    let status = item.status().unwrap_or_default().to_string();
    rsx! {
        tr { key: "{key}",
            td { {chip(model, state, index)} }
            td { class: "name", "{name}" }
            td { class: "detail", "{type_name}" }
            td { if !status.is_empty() { span { class: "status {status}", "{status}" } } }
        }
    }
}

/// The first paragraph of a text, on one line.
fn paragraph(lines: &[String]) -> String {
    lines.iter().map(|line| line.trim()).take_while(|line| !line.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The first sentence of a paragraph.
fn first_sentence(text: &str) -> String {
    match text.find(". ") {
        Some(end) => text[..=end].to_string(),
        None => text.to_string(),
    }
}

/// The text of an index before its first `##`: its paragraphs, and its bullets, with their links clickable.
fn text_view(model: &Model, state: State, lines: &[String]) -> Element {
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
            {text_block(model, state, position, list, entries)}
        }
    }
}

fn text_block(model: &Model, state: State, position: usize, list: bool, entries: Vec<(usize, String)>) -> Element {
    if !list {
        let text = entries.into_iter().next().map(|(_, text)| text).unwrap_or_default();
        return rsx! { p { key: "{position}", class: "description", {rich(model, state, &text)} } };
    }
    rsx! {
        ul { key: "{position}", class: "bullets",
            for (line, (indent, text)) in entries.into_iter().enumerate() {
                li { key: "{line}", style: "margin-left: {indent * 8}px", {rich(model, state, &text)} }
            }
        }
    }
}

/// The page of the product: its fields, its items by kind, its problems, and its open questions.
fn home(model: &Model, state: State, gone: Option<&str>) -> Element {
    let title = model.product.as_ref().map_or(String::new(), |product| product.title.clone());
    let description = model.product.as_ref().map_or(String::new(), |product| product.description.clone());
    let fields = model.product.as_ref().map_or(Vec::new(), |product| product.fields.clone());
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for item in &model.items {
        *kinds.entry(item.kind.name()).or_default() += 1;
    }
    let root = model.root.display().to_string();
    let problem_count = model.problems.len();
    let todos: Vec<(usize, String)> = model.items.iter().enumerate().flat_map(|(index, item)| item.todos.iter().map(move |todo| (index, todo.clone()))).collect();
    let todo_count = todos.len();
    rsx! {
        article {
            if let Some(gone) = gone { p { class: "notice", "{gone} is no longer in the specification." } }
            div { class: "kind", "Product" }
            h1 { "{title}" }
            p { class: "meta", span { class: "file", "{root}" } }
            if !description.is_empty() { p { class: "description", {rich(model, state, &description)} } }
            {fields_view(model, state, &fields)}
            section {
                h2 { "Items" }
                table { class: "counts",
                    for (kind, count) in kinds {
                        tr { key: "{kind}", td { "{kind}" } td { class: "number", "{count}" } }
                    }
                }
            }
            section {
                h2 { "Problems" span { class: "count", "{problem_count}" } }
                if problem_count == 0 { p { class: "status", "None." } }
                ul { class: "plain",
                    for position in 0..problem_count {
                        {problem_line(model, state, position, true)}
                    }
                }
            }
            section {
                h2 { "Open questions" span { class: "count", "{todo_count}" } }
                if todos.is_empty() { p { class: "status", "None." } }
                ul { class: "plain",
                    for (position, (index, todo)) in todos.iter().enumerate() {
                        li { key: "{position}", {chip(model, state, model.top(*index))} span { {rich(model, state, todo)} } }
                    }
                }
            }
        }
    }
}

fn item_page(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let kind = item.kind.name();
    let element_type = if item.kind == Kind::ModelElement { item.element_type().unwrap_or_default().to_string() } else { String::new() };
    let qid = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let status = item.status().unwrap_or_default().to_string();
    let file = format!("{}:{}", model.files[item.file], item.line);
    let description = item.description.clone();
    let fields: Vec<_> = item.fields.iter().filter(|field| field.key != "status" && field.key != "type").cloned().collect();
    let parts: Vec<usize> = model.parts(index).collect();
    let mut own: Vec<usize> = vec![index];
    own.extend(&parts);
    let requirements: Vec<usize> = parts.iter().copied().filter(|&part| matches!(model.items[part].kind, Kind::UCRequirement | Kind::BusinessRule)).collect();
    let todos: Vec<(usize, String)> = own.iter().flat_map(|&part| model.items[part].todos.iter().map(move |todo| (part, todo.clone()))).collect();
    let todo_count = todos.len();
    let problems: Vec<usize> = (0..model.problems.len()).filter(|&position| model.problem_items[position].is_some_and(|owner| own.contains(&owner))).collect();
    let problem_count = problems.len();
    rsx! {
        article {
            div { class: "kind",
                "{kind}"
                if !element_type.is_empty() { " · {element_type}" }
            }
            h1 {
                span { class: "id", "{qid}" }
                if !name.is_empty() { span { class: "title", "{name}" } }
            }
            p { class: "meta",
                if !status.is_empty() { span { class: "status {status}", "{status}" } }
                if let Some(context) = item.context { span { "in " } {chip(model, state, context)} }
                if let Some(parent) = item.parent { span { "of " } {chip(model, state, parent)} }
                span { class: "file", "{file}" }
            }
            if !description.is_empty() { p { class: "description", {rich(model, state, &description)} } }
            {fields_view(model, state, &fields)}
            {states_view(model, state, index)}
            if item.kind == Kind::UseCase { {paths_view(model, state, index)} }
            if item.kind == Kind::Path { {path_view(model, state, index)} }
            if !requirements.is_empty() {
                section {
                    h2 { if item.kind == Kind::UseCase { "Requirements" } else { "Rules" } }
                    for part in requirements { {statement(model, state, part)} }
                }
            }
            {links_view(model, state, &own)}
            {linked_by_view(model, state, index, &own)}
            if todo_count > 0 {
                section {
                    h2 { "Open questions" span { class: "count", "{todo_count}" } }
                    ul { class: "plain",
                        for (position, (part, todo)) in todos.iter().enumerate() {
                            li { key: "{position}",
                                if *part != index { {chip(model, state, *part)} }
                                span { {rich(model, state, todo)} }
                            }
                        }
                    }
                }
            }
            if problem_count > 0 {
                section {
                    h2 { "Problems" span { class: "count", "{problem_count}" } }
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

/// A problem, where it is, the rule it breaks, and its message; on the page of the product, with the item that holds it.
fn problem_line(model: &Model, state: State, position: usize, with_item: bool) -> Element {
    let problem = &model.problems[position];
    let place = format!("{}:{}", problem.file, problem.line);
    let rule = problem.rule.clone();
    let message = problem.message.clone();
    let owner = model.problem_items[position].filter(|_| with_item).map(|owner| model.top(owner));
    rsx! {
        li { key: "{position}", class: "problem",
            if let Some(owner) = owner { {chip(model, state, owner)} }
            span { class: "file", "{place}" }
            span { class: "rule", "{rule}" }
            span { "{message}" }
        }
    }
}

fn fields_view(model: &Model, state: State, fields: &[uspecs_model::Field]) -> Element {
    if fields.is_empty() {
        return rsx! {};
    }
    rsx! {
        table { class: "fields",
            for field in fields.iter() {
                {field_row(model, state, field)}
            }
        }
    }
}

fn field_row(model: &Model, state: State, field: &uspecs_model::Field) -> Element {
    let key = field.key.clone();
    rsx! {
        tr { key: "{key}",
            th { "{key}" }
            td {
                {rich(model, state, &field.value)}
                {bullets_view(model, state, &field.children)}
            }
        }
    }
}

fn bullets_view(model: &Model, state: State, bullets: &[Bullet]) -> Element {
    if bullets.is_empty() {
        return rsx! {};
    }
    rsx! {
        ul { class: "bullets",
            for bullet in bullets.iter() {
                {bullet_view(model, state, bullet)}
            }
        }
    }
}

fn bullet_view(model: &Model, state: State, bullet: &Bullet) -> Element {
    let line = bullet.line;
    rsx! {
        li { key: "{line}",
            {rich(model, state, &bullet.text)}
            {bullets_view(model, state, &bullet.children)}
        }
    }
}

/// The states of an Entity, each with the use cases whose steps set it, and those whose precondition needs it.
fn states_view(model: &Model, state: State, index: usize) -> Element {
    let Some(rows) = model.states.get(&index).filter(|rows| !rows.is_empty()) else {
        return rsx! {};
    };
    rsx! {
        section {
            h2 { "States" }
            table { class: "states",
                tr { th { "State" } th { "Set by" } th { "Needed by" } }
                for row in rows.iter() {
                    {state_row(model, state, row)}
                }
            }
        }
    }
}

fn state_row(model: &Model, state: State, row: &uspecs_model::StateRow) -> Element {
    let name = row.state.clone();
    let declared = row.declared;
    rsx! {
        tr { key: "{name}",
            td {
                code { "{name}" }
                if !declared { span { class: "badge problem", title: "a step sets it, and the Entity does not declare it", "undeclared" } }
            }
            td { for &use_case in row.set_by.iter() { {chip(model, state, use_case)} } }
            td { for &use_case in row.needed_by.iter() { {chip(model, state, use_case)} } }
        }
    }
}

fn paths_view(model: &Model, state: State, use_case: usize) -> Element {
    let paths: Vec<usize> = model.parts(use_case).filter(|&part| model.items[part].kind == Kind::Path).collect();
    if paths.is_empty() {
        return rsx! {};
    }
    rsx! {
        section {
            h2 { "Paths" }
            for path in paths {
                {path_view(model, state, path)}
            }
        }
    }
}

fn path_view(model: &Model, state: State, path: usize) -> Element {
    let item = &model.items[path];
    let key = item.qid.clone();
    let open = item.qid.clone();
    let label = item.label.clone();
    let condition = item.name.clone().unwrap_or_default();
    let upstreams = labels_text(&item.upstreams);
    let steps: Vec<usize> = (0..model.items.len()).filter(|&step| model.items[step].path == Some(path)).collect();
    let ending: Vec<String> = ["ending", "back_to", "applies_in"].iter().filter_map(|key| item.field(key).map(|field| format!("{}: {}", field.key, field.value))).collect();
    rsx! {
        div { key: "{key}", class: "path",
            h3 {
                a { class: "label", onclick: move |_| state.open(Page::Item(open.clone())), "{label}" }
                if !condition.is_empty() { span { class: "condition", {rich(model, state, &condition)} } }
                if !upstreams.is_empty() { span { class: "upstreams", "(" {rich(model, state, &upstreams)} ")" } }
            }
            ol { class: "steps",
                for step in steps { {step_view(model, state, step)} }
            }
            for (position, line) in ending.iter().enumerate() {
                p { key: "{position}", class: "ending", {rich(model, state, line)} }
            }
        }
    }
}

fn step_view(model: &Model, state: State, step: usize) -> Element {
    let item = &model.items[step];
    let label = item.label.clone();
    let text = match (&item.kind, &item.target) {
        (Kind::ReferenceStep, Some(target)) => format!("[{target}] {}", item.name.clone().unwrap_or_default()),
        _ => item.name.clone().unwrap_or_default(),
    };
    let upstreams = labels_text(&item.upstreams);
    let outcomes: Vec<String> = item
        .outcomes
        .iter()
        .map(|outcome| match &outcome.state {
            Some(state) => format!("[{}] `{state}`", outcome.entity),
            None => format!("[{}]", outcome.entity),
        })
        .collect();
    let outcomes = outcomes.join(", ");
    rsx! {
        li { key: "{label}",
            span { class: "label", "{label}" }
            span { class: "text", {rich(model, state, &text)} }
            if !upstreams.is_empty() { span { class: "upstreams", "(" {rich(model, state, &upstreams)} ")" } }
            if !outcomes.is_empty() { div { class: "outcomes", "outcomes: " {rich(model, state, &outcomes)} } }
        }
    }
}

/// A UCRequirement or a rule of an element, as a statement with its status.
fn statement(model: &Model, state: State, part: usize) -> Element {
    let item = &model.items[part];
    let key = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let description = item.description.clone();
    let status = item.status().unwrap_or_default().to_string();
    rsx! {
        div { key: "{key}", class: "statement",
            {chip(model, state, part)}
            if !name.is_empty() { span { class: "title", "{name}" } }
            if !status.is_empty() { span { class: "status {status}", "{status}" } }
            if !description.is_empty() { p { {rich(model, state, &description)} } }
        }
    }
}

/// The context of an item in the tables of links: a Context is its own, and an item of the product has none.
fn context_of(model: &Model, index: usize) -> Option<usize> {
    if model.items[index].kind == Kind::Context { Some(index) } else { model.items[index].context }
}

/// The order of the tables of links: by context, the items of the product first, the Context itself first in its context, then by ID.
fn link_order(model: &Model, index: usize) -> (String, bool, Vec<(i128, String)>) {
    let context = context_of(model, index).map(|context| model.items[context].id.clone()).unwrap_or_default();
    (context, model.items[index].kind != Kind::Context, natural(&model.items[index].qid))
}

/// What the item and its parts link, one item per row, with whether it is an upstream.
fn links_view(model: &Model, state: State, own: &[usize]) -> Element {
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
        section {
            h2 { "Links" span { class: "count", "{count}" } }
            table { class: "links",
                tr { th { "Context" } th { "ID" } th { "Name" } th { "Upstream" } }
                for (target, upstream) in rows {
                    {link_row(model, state, target, Some(upstream), &[])}
                }
            }
        }
    }
}

/// What links the item or its parts, one item per row, with the steps of it that do, e.g. those of a use case.
fn linked_by_view(model: &Model, state: State, index: usize, own: &[usize]) -> Element {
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
        section {
            h2 { "Linked by" span { class: "count", "{count}" } }
            table { class: "links",
                tr { th { "Context" } th { "ID" } th { "Name" } th { "Steps" } }
                for (top, via) in rows {
                    {link_row(model, state, top, None, &via)}
                }
            }
        }
    }
}

/// A row of a table of links: the context, the ID, the name, then whether it is an upstream, or the steps that link.
fn link_row(model: &Model, state: State, index: usize, upstream: Option<bool>, steps: &[usize]) -> Element {
    let key = model.items[index].qid.clone();
    let name = model.items[index].name.clone().unwrap_or_default();
    let context = context_of(model, index);
    rsx! {
        tr { key: "{key}",
            td { if let Some(context) = context { {chip(model, state, context)} } }
            td { {chip(model, state, index)} }
            td { class: "name", "{name}" }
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

fn labels_text(labels: &[(String, usize)]) -> String {
    labels.iter().map(|(label, _)| format!("[{label}]")).collect::<Vec<_>>().join(", ")
}

/// A link to an item: its qualified ID, and its name as a tooltip.
fn chip(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let qid = item.qid.clone();
    let open = item.qid.clone();
    let name = item.name.clone().unwrap_or_default();
    let class = if item.kind.is_language() { "chip code" } else { "chip" };
    rsx! {
        a { class: "{class}", title: "{name}", onclick: move |_| state.open(Page::Item(open.clone())), "{qid}" }
    }
}

/// A link to a part, by its label within the item that holds it, e.g. `3a1` for a step.
fn part_chip(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let open = item.qid.clone();
    let label = if item.label.is_empty() { item.qid.clone() } else { item.label.clone() };
    let name = item.name.clone().unwrap_or_default();
    rsx! {
        a { key: "{open}", class: "part", title: "{name}", onclick: move |_| state.open(Page::Item(open.clone())), "{label}" }
    }
}

/// A text of the specification, with its links to items clickable, its code in code, and its broken links marked.
fn rich(model: &Model, state: State, text: &str) -> Element {
    let parts = segments(model, text);
    rsx! {
        for (position, segment) in parts.into_iter().enumerate() {
            {segment_view(model, state, position, segment)}
        }
    }
}

fn segment_view(model: &Model, state: State, position: usize, segment: Segment) -> Element {
    match segment {
        Segment::Text(text) => rsx! { span { key: "{position}", "{text}" } },
        Segment::Code(code) => rsx! { code { key: "{position}", "{code}" } },
        Segment::Link { text, code, target: Some(target) } => {
            let open = model.items[target].qid.clone();
            let title = model.items[target].name.clone().unwrap_or_default();
            rsx! {
                a { key: "{position}", class: if code { "ref code" } else { "ref" }, title: "{title}", onclick: move |_| state.open(Page::Item(open.clone())), "{text}" }
            }
        }
        Segment::Link { text, target: None, .. } => rsx! { span { key: "{position}", class: "broken", title: "names no item", "{text}" } },
        Segment::External { text, url } => rsx! { span { key: "{position}", class: "external", title: "{url}", "{text}" } },
    }
}
