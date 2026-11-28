//! The window: the model browser on the left, and the page of the selected item on the right, with what it links and what links it.
//!
//! The UI only reads snapshots of the model that `watch` sends; nothing here reads a file.

use std::collections::BTreeMap;
use std::sync::Arc;

use dioxus::prelude::*;
use uspecs_model::text::{segments, Segment};
use uspecs_model::{Bullet, Container, Item, Kind, Model};

const CSS: &str = include_str!("style.css");

#[derive(Clone, Copy)]
struct State {
    model: Signal<Option<Arc<Model>>>,
    /// The qualified ID of the item on the page; none for the page of the product.
    selected: Signal<Option<String>>,
    back: Signal<Vec<Option<String>>>,
    filter: Signal<String>,
}

impl State {
    fn open(mut self, qid: Option<String>) {
        let current = (*self.selected.peek()).clone();
        if current != qid {
            self.back.write().push(current);
            self.selected.set(qid);
        }
    }

    fn go_back(mut self) {
        let previous = self.back.write().pop();
        if let Some(previous) = previous {
            self.selected.set(previous);
        }
    }
}

#[component]
pub fn App() -> Element {
    let model = use_signal(|| None::<Arc<Model>>);
    let selected = use_signal(|| crate::OPEN.get().cloned());
    let back = use_signal(Vec::<Option<String>>::new);
    let filter = use_signal(String::new);
    use_context_provider(|| State { model, selected, back, filter });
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

    rsx! {
        style { {CSS} }
        div { class: "app",
            Header {}
            div { class: "body",
                nav { class: "browser", Browser {} }
                main { class: "page", Page {} }
            }
        }
    }
}

#[component]
fn Header() -> Element {
    let state = use_context::<State>();
    let model = (*state.model.read()).clone();
    let can_go_back = !state.back.read().is_empty();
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
    rsx! {
        header {
            button { class: "back", disabled: !can_go_back, title: "Back", onclick: move |_| state.go_back(), "←" }
            a { class: "product", title: "The product", onclick: move |_| state.open(None), "{title}" }
            input {
                class: "filter",
                r#type: "search",
                placeholder: "Filter by ID or name",
                value: "{filter}",
                oninput: move |event| filter.set(event.value()),
            }
            span { class: "summary", "{summary}" }
        }
    }
}

// --- the model browser

/// A group of the browser: its rows, and the groups within it, such as the model and the use cases of a context.
struct Group {
    title: String,
    /// The item that the title opens, such as the Context of its folder.
    head: Option<usize>,
    rows: Vec<usize>,
    children: Vec<Group>,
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

/// The groups of the browser, in the order of the folders of a specification; the parts of an item, such as the steps of a use
/// case and the rules of an element, are on its page.
fn groups(model: &Model) -> Vec<Group> {
    let top: Vec<usize> = (0..model.items.len()).filter(|&index| !model.items[index].kind.is_part() && !model.items[index].is_element_rule()).collect();
    let pick = |belongs: &dyn Fn(&Item) -> bool| -> Vec<usize> { top.iter().copied().filter(|&index| belongs(&model.items[index])).collect() };
    let group = |title: &str, rows: Vec<usize>| Group { title: title.to_string(), head: None, rows, children: Vec::new() };

    let contexts: Vec<Group> = top
        .iter()
        .copied()
        .filter(|&index| model.items[index].kind == Kind::Context)
        .map(|context| {
            let mut elements = pick(&|item| item.kind == Kind::ModelElement && item.context == Some(context));
            elements.sort_by_key(|&index| (type_order(model.items[index].element_type()), index));
            let children = [
                group("Model", elements),
                group("Use cases", pick(&|item| item.kind == Kind::UseCase && item.context == Some(context))),
                group("Scenarios", pick(&|item| item.kind == Kind::Scenario && item.context == Some(context))),
            ];
            Group { title: model.items[context].id.clone(), head: Some(context), rows: Vec::new(), children: children.into_iter().filter(|child| !child.rows.is_empty()).collect() }
        })
        .collect();

    let mut groups = vec![
        group("Origins", pick(&|item| matches!(item.kind, Kind::Stakeholder | Kind::ExternalSpec | Kind::Origin))),
        group("Goals", pick(&|item| matches!(item.kind, Kind::ProductGoal | Kind::ProductNonGoal))),
        group("Actors", pick(&|item| matches!(item.kind, Kind::Role | Kind::ExternalSystem | Kind::Actor))),
        group("Channels", pick(&|item| item.kind == Kind::Channel)),
        group("Variations", pick(&|item| item.kind == Kind::Variation)),
        group("Model", pick(&|item| item.kind == Kind::ModelElement && item.container == Container::ProductModel)),
        group("Normative", pick(&|item| matches!(item.kind, Kind::BusinessRule | Kind::ProductRequirement | Kind::Knowledge))),
        group("Constraints", pick(&|item| matches!(item.kind, Kind::ArchitectureConstraint | Kind::UIUXConstraint))),
        group("Journeys", pick(&|item| item.kind == Kind::UseCase && item.journey)),
    ];
    groups.push(Group { title: "Contexts".to_string(), head: None, rows: Vec::new(), children: contexts });
    groups.push(group("Verification", pick(&|item| item.kind == Kind::Review || (item.kind == Kind::Scenario && item.product_level))));
    groups.into_iter().filter(|group| !group.rows.is_empty() || !group.children.is_empty()).collect()
}

fn type_order(element_type: Option<&str>) -> usize {
    ["Entity", "ValueObject", "Enum", "SimpleType"].iter().position(|known| Some(*known) == element_type).unwrap_or(4)
}

fn matches(item: &Item, filter: &str) -> bool {
    filter.is_empty() || item.qid.to_lowercase().contains(filter) || item.name.as_deref().is_some_and(|name| name.to_lowercase().contains(filter))
}

fn visible(model: &Model, group: &Group, filter: &str) -> usize {
    let head = usize::from(group.head.is_some_and(|head| !filter.is_empty() && matches(&model.items[head], filter)));
    head + group.rows.iter().filter(|&&index| matches(&model.items[index], filter)).count() + group.children.iter().map(|child| visible(model, child, filter)).sum::<usize>()
}

#[component]
fn Browser() -> Element {
    let state = use_context::<State>();
    let Some(model) = (*state.model.read()).clone() else {
        return rsx! { p { class: "status", "Reading..." } };
    };
    let filter = state.filter.read().to_lowercase();
    let selected = (*state.selected.read()).clone();
    let groups = groups(&model);
    let badges = badges(&model);
    rsx! {
        for group in groups.iter() {
            {group_view(&model, state, group, &filter, selected.as_deref(), &badges, 0)}
        }
    }
}

fn group_view(model: &Model, state: State, group: &Group, filter: &str, selected: Option<&str>, badges: &Badges, depth: usize) -> Element {
    let count = visible(model, group, filter);
    if count == 0 && !filter.is_empty() {
        return rsx! {};
    }
    let title = group.title.clone();
    let rows: Vec<usize> = group.rows.iter().copied().filter(|&index| matches(&model.items[index], filter)).collect();
    let class = format!("group depth-{depth}");
    let status = group.head.and_then(|head| model.items[head].status()).unwrap_or_default().to_string();
    let head = match group.head {
        Some(head) => {
            let qid = model.items[head].qid.clone();
            let class = if selected == Some(qid.as_str()) { "head selected" } else { "head" };
            rsx! {
                a { class: "{class}", onclick: move |_| state.open(Some(qid.clone())), "{title}" }
                if !status.is_empty() { span { class: "status {status}", "{status}" } }
            }
        }
        None => rsx! { span { class: "title", "{title}" } },
    };
    rsx! {
        details { key: "{title}", class: "{class}", open: true,
            summary {
                {head}
                span { class: "count", "{count}" }
            }
            if !rows.is_empty() {
                ul { class: "rows",
                    for index in rows {
                        {row(model, state, index, selected, badges)}
                    }
                }
            }
            for child in group.children.iter() {
                {group_view(model, state, child, filter, selected, badges, depth + 1)}
            }
        }
    }
}

fn row(model: &Model, state: State, index: usize, selected: Option<&str>, badges: &Badges) -> Element {
    let item = &model.items[index];
    let qid = item.qid.clone();
    let open = item.qid.clone();
    let class = if selected == Some(item.qid.as_str()) { "row selected" } else { "row" };
    let name = item.name.clone().unwrap_or_default();
    let detail = match item.kind {
        Kind::ModelElement => item.element_type().unwrap_or_default().to_string(),
        Kind::Role | Kind::ExternalSystem | Kind::Stakeholder | Kind::ExternalSpec | Kind::Scenario => item.kind.name().to_string(),
        _ => String::new(),
    };
    let status = item.status().unwrap_or_default().to_string();
    let problems = badges.problems[index];
    let todos = badges.todos[index];
    rsx! {
        li { key: "{qid}", class: "{class}", title: "{name}", onclick: move |_| state.open(Some(open.clone())),
            span { class: "id", "{qid}" }
            span { class: "name", "{name}" }
            if !detail.is_empty() { span { class: "detail", "{detail}" } }
            if problems > 0 { span { class: "badge problem", title: "problems", "{problems}" } }
            if todos > 0 { span { class: "badge todo", title: "// TODO marks", "{todos}" } }
            if !status.is_empty() { span { class: "status {status}", "{status}" } }
        }
    }
}

// --- the pages

#[component]
fn Page() -> Element {
    let state = use_context::<State>();
    let Some(model) = (*state.model.read()).clone() else {
        return rsx! { p { class: "status", "Reading the specification..." } };
    };
    let selected = (*state.selected.read()).clone();
    match selected.as_deref().map(|qid| model.by_qid.get(qid).copied()) {
        Some(Some(index)) => item_page(&model, state, index),
        Some(None) => home(&model, state, selected.as_deref()),
        None => home(&model, state, None),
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
            {links_view(model, state, index, &own)}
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
                a { class: "label", onclick: move |_| state.open(Some(open.clone())), "{label}" }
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

/// What the item and its parts link, by the kind of the target, the upstreams marked.
fn links_view(model: &Model, state: State, index: usize, own: &[usize]) -> Element {
    let mut targets: BTreeMap<(Kind, usize), bool> = BTreeMap::new();
    for &part in own {
        for &link in &model.links_out[part] {
            let link = &model.links[link];
            if !own.contains(&link.to) {
                *targets.entry((model.items[link.to].kind, link.to)).or_default() |= link.upstream;
            }
        }
    }
    let _ = index;
    if targets.is_empty() {
        return rsx! {};
    }
    let mut by_kind: BTreeMap<Kind, Vec<(usize, bool)>> = BTreeMap::new();
    for ((kind, target), upstream) in targets {
        by_kind.entry(kind).or_default().push((target, upstream));
    }
    let groups: Vec<(&'static str, Vec<(usize, bool)>)> = by_kind.into_iter().map(|(kind, targets)| (kind.name(), targets)).collect();
    rsx! {
        section {
            h2 { "Links" }
            for (kind, targets) in groups {
                div { key: "{kind}", class: "link-group",
                    span { class: "group-kind", "{kind}" }
                    for (target, upstream) in targets {
                        {link_chip(model, state, target, upstream)}
                    }
                }
            }
        }
    }
}

/// A target of a link, marked when it is an upstream.
fn link_chip(model: &Model, state: State, target: usize, upstream: bool) -> Element {
    let class = if upstream { "upstream" } else { "mention" };
    let title = if upstream { "upstream" } else { "named" };
    rsx! {
        span { key: "{target}", class: "{class}", title: "{title}", {chip(model, state, target)} }
    }
}

/// What links the item or its parts, by the item that holds the link, with the parts of it that do, e.g. the steps of a use case.
fn linked_by_view(model: &Model, state: State, index: usize, own: &[usize]) -> Element {
    let mut sources: BTreeMap<(Kind, usize), Vec<usize>> = BTreeMap::new();
    for &part in own {
        for &link in &model.links_in[part] {
            let from = model.links[link].from;
            let top = model.top(from);
            if top == index {
                continue;
            }
            let via = sources.entry((model.items[top].kind, top)).or_default();
            if from != top && !via.contains(&from) {
                via.push(from);
            }
        }
    }
    if sources.is_empty() {
        return rsx! {};
    }
    let count = sources.len();
    let sources: Vec<(&'static str, usize, Vec<usize>)> = sources.into_iter().map(|((kind, top), via)| (kind.name(), top, via)).collect();
    rsx! {
        section {
            h2 { "Linked by" span { class: "count", "{count}" } }
            ul { class: "plain",
                for (kind, top, via) in sources {
                    li { key: "{top}",
                        span { class: "group-kind", "{kind}" }
                        {chip(model, state, top)}
                        if !via.is_empty() {
                            span { class: "via",
                                for part in via {
                                    {part_chip(model, state, part)}
                                }
                            }
                        }
                    }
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
        a { class: "{class}", title: "{name}", onclick: move |_| state.open(Some(open.clone())), "{qid}" }
    }
}

/// A link to a part, by its label within the item that holds it, e.g. `3a1` for a step.
fn part_chip(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let open = item.qid.clone();
    let label = if item.label.is_empty() { item.qid.clone() } else { item.label.clone() };
    let name = item.name.clone().unwrap_or_default();
    rsx! {
        a { key: "{open}", class: "part", title: "{name}", onclick: move |_| state.open(Some(open.clone())), "{label}" }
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
                a { key: "{position}", class: if code { "ref code" } else { "ref" }, title: "{title}", onclick: move |_| state.open(Some(open.clone())), "{text}" }
            }
        }
        Segment::Link { text, target: None, .. } => rsx! { span { key: "{position}", class: "broken", title: "names no item", "{text}" } },
        Segment::External { text, url } => rsx! { span { key: "{position}", class: "external", title: "{url}", "{text}" } },
    }
}
