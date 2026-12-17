//! The panel under the page: the open questions, the problems, and Output, the log.

use super::*;

/// The panel under the page, the tree keeping the whole height, open on its tab: the open questions, or the problems.
#[component]
pub(super) fn Panel() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<Controls>();
    let Some(tab) = *state.panel.read() else {
        return rsx! {};
    };
    // The log needs no specification
    if tab == Tab::Output {
        return rsx! {
            SashHandle { sash: Sash::Panel }
            div { class: "panel", OutputPanel {} }
        };
    }
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! {};
    };
    // Those of every product of the hub, of the items that the tree shows, as its filter leaves it; of every item, when nothing
    // filters it
    let filter = tree_filter(state);
    let products: Vec<(Arc<Model>, Option<HashSet<usize>>)> = hub.products.iter().map(|model| (model.clone(), tree_items(model, &filter))).collect();
    let content = match tab {
        Tab::Todo => todo_panel(&products, state, controls),
        Tab::Problems => problems_panel(&products, state),
        Tab::Output => rsx! {},
    };
    rsx! {
        SashHandle { sash: Sash::Panel }
        div { class: "panel", {content} }
    }
}

/// The interval of Output: the lines of this run, of the last hour, of today, or of the 7 days that the log keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Interval {
    ThisRun,
    LastHour,
    Today,
    Week,
}

impl Interval {
    pub(super) const ALL: [(Interval, &'static str); 4] = [(Interval::ThisRun, "This run"), (Interval::LastHour, "Last hour"), (Interval::Today, "Today"), (Interval::Week, "7 days")];
}

/// The levels that Output shows: all, the warnings and the errors, or the errors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Levels {
    All,
    Warnings,
    Errors,
}

impl Levels {
    pub(super) const ALL: [(Levels, &'static str); 3] = [(Levels::All, "All"), (Levels::Warnings, "Warnings"), (Levels::Errors, "Errors")];

    pub(super) fn shows(self, level: &str) -> bool {
        match self {
            Levels::All => true,
            Levels::Warnings => level == "WARN" || level == "ERROR",
            Levels::Errors => level == "ERROR",
        }
    }
}

/// The most lines that Output shows, the newest.
pub(super) const OUTPUT_LINES: usize = 2000;

/// The lines of the log in an interval, the oldest first; those of this run are those of this process since it started.
pub(super) fn read_log(interval: Interval) -> Vec<crate::log::Entry> {
    let since = match interval {
        Interval::ThisRun => crate::log::started().to_string(),
        Interval::LastHour => crate::log::ago(3600),
        Interval::Today => format!("{} 00:00:00.000", crate::log::now().get(..10).unwrap_or_default()),
        Interval::Week => String::new(),
    };
    let mut entries = crate::log::entries(&since);
    if interval == Interval::ThisRun {
        let pid = std::process::id();
        entries.retain(|entry| entry.pid == pid);
    }
    entries
}

/// The tab Output: the log of uspecsui, live, read again every second, over an interval, by its levels, the newest at the end; Copy
/// copies the lines shown, the version and the folder first, for a report.
#[component]
pub(super) fn OutputPanel() -> Element {
    let mut interval = use_signal(|| Interval::ThisRun);
    let mut levels = use_signal(|| Levels::All);
    let mut entries = use_signal(|| read_log(Interval::ThisRun));
    let mut copied = use_signal(|| false);
    use_future(move || async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let read = read_log(*interval.peek());
            if *entries.peek() != read {
                entries.set(read);
            }
        }
    });
    // The end of the log in view, as it grows
    use_effect(move || {
        let _ = entries.read().len();
        let _ = document::eval("setTimeout(() => { const body = document.getElementById('output-body'); if (body) body.scrollTop = body.scrollHeight; }, 30);");
    });
    let this_run = *interval.read() == Interval::ThisRun;
    let shown_levels = *levels.read();
    let all = entries.read().clone();
    let shown: Vec<crate::log::Entry> = all.into_iter().filter(|entry| shown_levels.shows(&entry.level)).collect();
    let shown: Vec<crate::log::Entry> = shown[shown.len().saturating_sub(OUTPUT_LINES)..].to_vec();
    let count = shown.len();
    let text = {
        let root = crate::ROOT.get().map(|root| root.display().to_string()).unwrap_or_default();
        let lines: Vec<String> = shown.iter().map(crate::log::Entry::line).collect();
        format!("uspecsui {}, {root}\n{}", env!("CARGO_PKG_VERSION"), lines.join("\n"))
    };
    let current = *interval.read();
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Output" }
            span { class: "sh-count", title: "the lines shown", "{count}" }
            for (value, label) in Interval::ALL {
                button {
                    key: "{label}",
                    class: if current == value { "toggle on" } else { "toggle" },
                    onclick: move |_| {
                        interval.set(value);
                        entries.set(read_log(value));
                    },
                    "{label}"
                }
            }
            span { class: "panel-label", "Levels" }
            for (value, label) in Levels::ALL {
                button {
                    key: "{label}",
                    class: if shown_levels == value { "toggle on" } else { "toggle" },
                    onclick: move |_| levels.set(value),
                    "{label}"
                }
            }
            button {
                class: "sh-btn sm",
                title: "Copies the lines shown, the version and the folder first",
                onclick: move |_| {
                    copy_text(&text);
                    copied.set(true);
                },
                if *copied.read() { "Copied" } else { "Copy" }
            }
        }
        div { class: "panel-body output", id: "output-body",
            if shown.is_empty() { p { class: "status", "No line in this interval." } }
            for (at, entry) in shown.into_iter().enumerate() {
                div { key: "{at}", class: "line {entry.level.to_lowercase()}",
                    span { class: "time", "{entry.time}" }
                    if !this_run { span { class: "pid", "pid {entry.pid}" } }
                    span { class: "level", "{entry.level}" }
                    span { class: "msg", "{entry.message}" }
                }
            }
        }
    }
}

/// The filter of the tree, as its search, Starred only, and the workset shown set it; the panel lists what it leaves too.
pub(super) fn tree_filter(state: State) -> Filter {
    let by = *state.search_by.read();
    // By contents, the text last searched, so that a key typed builds the tree again only once its search ends
    let typed = if by == SearchBy::Names { state.filter.read().clone() } else { state.found_for.read().clone() };
    let starred = (*state.starred_only.read()).then(|| (state.stars.read().clone(), state.star_groups.read().clone()));
    let workset = state.worksets.read().shown().map(|set| (set.items.iter().cloned().collect(), set.groups.iter().cloned().collect()));
    Filter { text: typed.to_lowercase(), by, found: state.found.read().clone(), starred, workset }
}

/// The items of a product that the tree shows, Contexts too, as its filter leaves it; none when nothing filters it, and it shows all.
pub(super) fn tree_items(model: &Model, filter: &Filter) -> Option<HashSet<usize>> {
    fn walk(model: &Model, product: &str, filter: &Filter, group: &Group, within: Within, items: &mut HashSet<usize>) {
        let within = filter.inner(group, within);
        for index in group.rows.iter().copied().chain(group.head) {
            if filter.matches(model, product, index, within) {
                items.insert(index);
            }
        }
        for child in &group.children {
            walk(model, product, filter, child, within, items);
        }
    }
    if !filter.active() {
        return None;
    }
    let mut items = HashSet::new();
    walk(model, &name_of(model), filter, &product_group(model), Within::default(), &mut items);
    Some(items)
}

/// What holds the mark of an open question: an item, with the item whose page shows it, or a term of the glossary, by its place among
/// the terms, which is no item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Holder {
    Item { item: usize, top: usize },
    Term(usize),
}

impl Holder {
    /// Its order among the marks of the same place: by the item whose page shows it, then by the item that holds it; or by the term.
    fn order(self) -> (usize, usize) {
        match self {
            Holder::Item { item, top } => (top, item),
            Holder::Term(term) => (term, 0),
        }
    }
}

/// An open question: what holds its mark, its place among the marks of that holder, where it lives, the line of the mark in its file,
/// and the parts of the mark.
pub(super) struct TodoRow {
    pub(super) holder: Holder,
    pub(super) n: usize,
    pub(super) place: (u8, String),
    pub(super) line: usize,
    pub(super) todo: Todo,
}

/// Where an item lives, in the order in which the overview lists the open questions: the Product, the glossary, which holds no item,
/// the model of the product, the Journeys, then each context.
pub(super) fn place_of(model: &Model, top: usize) -> (u8, String) {
    let item = &model.items[top];
    if let Some(context) = context_of(model, top) {
        (4, model.items[context].id.clone())
    } else if item.kind == Kind::UseCase && item.journey {
        (3, "Journeys".to_string())
    } else if item.container == Container::ProductModel {
        (2, "Model".to_string())
    } else {
        (0, "Product".to_string())
    }
}

/// Where the open questions of the terms of the glossary live, between the Product and the model of the product, as the overview has it.
fn glossary_place() -> (u8, String) {
    (1, "Glossary".to_string())
}

/// Every `// TODO` mark of a product, of its items and of the terms of its glossary, sorted as the overview sorts them: by where it
/// lives, then in the order of the items, or of the terms.
pub(super) fn todo_rows(model: &Model) -> Vec<TodoRow> {
    let mut rows = Vec::new();
    for (item, held) in model.items.iter().enumerate() {
        for (n, mark) in held.todos.iter().enumerate() {
            let top = model.top(item);
            rows.push(TodoRow { holder: Holder::Item { item, top }, n, place: place_of(model, top), line: mark.line, todo: parse_todo(&mark.text) });
        }
    }
    for (term, held) in model.glossary.iter().flat_map(|glossary| glossary.terms.iter().enumerate()) {
        for (n, mark) in held.todos.iter().enumerate() {
            rows.push(TodoRow { holder: Holder::Term(term), n, place: glossary_place(), line: mark.line, todo: parse_todo(&mark.text) });
        }
    }
    rows.sort_by(|a, b| (a.place.0, &a.place.1, a.holder.order(), a.n).cmp(&(b.place.0, &b.place.1, b.holder.order(), b.n)));
    rows
}

/// What the text filter of the open questions looks in: the kind of the problem, the question, the proposed answer, and the IDs and names of the items, or the
/// name of the term and the word Glossary.
pub(super) fn todo_haystack(model: &Model, row: &TodoRow) -> String {
    let mut text = format!("{} {} {}", row.todo.kind.as_deref().unwrap_or_default(), row.todo.question, row.todo.proposed.as_deref().unwrap_or_default());
    match row.holder {
        Holder::Item { item, top } => {
            for index in [item, top] {
                text.push(' ');
                text.push_str(&model.items[index].qid);
                text.push(' ');
                text.push_str(model.items[index].name.as_deref().unwrap_or_default());
            }
        }
        Holder::Term(term) => {
            if let Some(term) = model.glossary.as_ref().and_then(|glossary| glossary.terms.get(term)) {
                text.push_str(" Glossary ");
                text.push_str(&term.name);
            }
        }
    }
    text.to_lowercase()
}

/// What holds an open question, as its line in the panel names it: the ID of the item, after that of the item whose page shows it when
/// it is a part with a label, or the name of the term.
fn holder_name(model: &Model, holder: Holder) -> Option<String> {
    match holder {
        Holder::Item { item, top } => {
            let (part, page) = (&model.items[item], &model.items[top]);
            Some(if item == top {
                page.qid.clone()
            } else if part.label.is_empty() {
                part.qid.clone()
            } else {
                format!("{} {}", page.qid, part.label)
            })
        }
        Holder::Term(term) => model.glossary.as_ref()?.terms.get(term).map(|term| term.name.clone()),
    }
}

/// The file of an open question, relative to the root of its repository, with `/`; whole, outside a repository.
fn file_of(model: &Model, holder: Holder) -> String {
    let file = match holder {
        Holder::Item { item, .. } => model.items[item].file,
        Holder::Term(_) => model.glossary.as_ref().map_or(0, |glossary| glossary.file),
    };
    let path = model.root.join(model.files.get(file).map(String::as_str).unwrap_or_default());
    // `.git` is a folder in a clone, and a file in a worktree
    let repository = model.root.ancestors().find(|folder| folder.join(".git").exists());
    repository.and_then(|repository| path.strip_prefix(repository).ok()).unwrap_or(&path).display().to_string().replace('\\', "/")
}

/// An open question as its menu copies it, to paste to an agent: what it is, and the columns of its line, with the file and the line of
/// its mark; nothing of what the mark lacks.
fn question_text(model: &Model, row: &TodoRow) -> String {
    let mut text = format!("Open question: {} › {}, {}", name_of(model), row.place.1, holder_name(model, row.holder).unwrap_or_default());
    text.push_str(&format!("\n- File: {}:{}", file_of(model, row.holder), row.line));
    for (label, value) in [
        ("Kind", row.todo.kind.clone()),
        ("Who", row.todo.who.clone()),
        ("Question", Some(plain(model, &row.todo.question))),
        ("Proposed", row.todo.proposed.as_deref().map(|text| plain(model, text))),
    ] {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            text.push_str(&format!("\n- {label}: {value}"));
        }
    }
    text.push('\n');
    text
}

/// The open questions that the panel shows, each with its product, in its order.
type ShownTodos = Arc<Vec<(Arc<Model>, TodoRow)>>;

/// The open questions of the product shown, of the items that the tree shows, and of the terms of the glossary while the tree shows its
/// row, as nothing filters it; filtered by who answers them and by a text; its count says how many of all it shows.
pub(super) fn todo_panel(products: &[(Arc<Model>, Option<HashSet<usize>>)], state: State, controls: Controls) -> Element {
    let mut total = 0;
    let mut rows: Vec<(usize, TodoRow)> = Vec::new();
    for (at, (model, tree)) in products.iter().enumerate() {
        let all = todo_rows(model);
        total += all.len();
        rows.extend(
            all.into_iter()
                .filter(|row| match row.holder {
                    Holder::Item { top, .. } => tree.as_ref().is_none_or(|items| items.contains(&top)),
                    Holder::Term(_) => tree.is_none(),
                })
                .map(|row| (at, row)),
        );
    }
    let mut whos: BTreeMap<String, usize> = BTreeMap::new();
    for (_, row) in &rows {
        *whos.entry(row.todo.who.clone().unwrap_or_default()).or_default() += 1;
    }
    let whos: Vec<(String, usize)> = whos.into_iter().collect();
    let who = state.todo_who.read().clone();
    let text = state.todo_text.read().clone();
    let needle = text.to_lowercase();
    let shown: Vec<(Arc<Model>, TodoRow)> = rows
        .into_iter()
        .filter(|(_, row)| who.as_deref().is_none_or(|who| row.todo.who.as_deref().unwrap_or_default() == who))
        .filter(|(at, row)| spec_matches(&name_of(&products[*at].0), &todo_haystack(&products[*at].0, row), &needle))
        .map(|(at, row)| (products[at].0.clone(), row))
        .collect();
    let shown: ShownTodos = Arc::new(shown);
    let shown_count = shown.len();
    let all_class = if who.is_none() { "toggle on" } else { "toggle" };
    let mut who_signal = state.todo_who;
    let mut text_signal = state.todo_text;
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Open questions" }
            span { class: "sh-count", title: "of all, in the items that the tree shows", "{shown_count} of {total}" }
            span { class: "panel-label", "Who" }
            button { class: "{all_class}", onclick: move |_| who_signal.set(None), "All" }
            for (name, count) in whos {
                {who_button(state, name, count, who.as_deref())}
            }
            input {
                class: "filter",
                r#type: "search",
                placeholder: "Filter, e.g. shop › payment",
                value: "{text}",
                oninput: move |event| text_signal.set(event.value()),
            }
        }
        div { class: "panel-body",
            table { class: "links panel-table",
                tr {
                    th { "Where" }
                    th { "Item" }
                    th { "Kind" }
                    th { "Who" }
                    th { "Question" }
                    th { "Proposed" }
                }
                for at in 0..shown_count {
                    {todo_row(state, controls, &shown, at)}
                }
            }
        }
    }
}

/// A button of the filter Who: a Stakeholder, or nobody for the marks that name none, with the number of questions.
pub(super) fn who_button(state: State, name: String, count: usize, selected: Option<&str>) -> Element {
    let class = if selected == Some(name.as_str()) { "toggle on" } else { "toggle" };
    let label = if name.is_empty() { "nobody".to_string() } else { name.clone() };
    let mut who = state.todo_who;
    rsx! {
        button { key: "{label}", class: "{class}", onclick: move |_| who.set(Some(name.clone())),
            "{label} "
            span { class: "sh-count", "{count}" }
        }
    }
}

/// A row of the open questions; a click opens the page of its item, the tree down to it, and the page at its mark; or the glossary at
/// the mark of its term, the section of the term open. A right click opens its menu, and with Shift that of the browser, as on a page.
fn todo_row(state: State, controls: Controls, shown: &ShownTodos, at: usize) -> Element {
    let (model, row) = &shown[at];
    let item = holder_name(model, row.holder).unwrap_or_default();
    let (holder, page, item_class) = match row.holder {
        Holder::Item { item, top } => (key_of(model, item), Page::Item(key_of(model, top)), "mono"),
        Holder::Term(term) => {
            let Some(term) = model.glossary.as_ref().and_then(|glossary| glossary.terms.get(term)) else {
                return rsx! {};
            };
            (term_holder(model, term), collection_page_of(model, GLOSSARY), "")
        }
    };
    let n = row.n;
    let key = format!("{holder}#{n}");
    let place = format!("{} › {}", name_of(model), row.place.1);
    let who = row.todo.who.clone().unwrap_or_default();
    let kind = row.todo.kind.clone().unwrap_or_default();
    let question = plain(model, &row.todo.question);
    let proposed = row.todo.proposed.as_deref().map(|text| plain(model, text)).unwrap_or_default();
    let focused = state.todo_focus.read().as_ref().is_some_and(|(focus, m)| *focus == holder && *m == n);
    let class = if focused { "selected" } else { "" };
    let mut focus = state.todo_focus;
    let (questions, menu_page) = (shown.clone(), page.clone());
    rsx! {
        tr {
            key: "{key}",
            class: "{class}",
            oncontextmenu: move |event| {
                if event.modifiers().shift() {
                    return;
                }
                event.prevent_default();
                let texts: Vec<String> = questions.iter().map(|(model, row)| question_text(model, row)).collect();
                let on = MenuOn::Questions(Questions { one: texts[at].clone(), shown: texts.join("\n"), count: texts.len() });
                let point = event.client_coordinates();
                open_context(controls, point.x, point.y, menu_page.clone(), on);
            },
            onclick: move |_| {
                focus.set(Some((holder.clone(), n)));
                state.unfold_page(&page);
                state.open(page.clone());
                scroll_to("todo-focus");
            },
            td { "{place}" }
            td { class: "{item_class}", "{item}" }
            td { "{kind}" }
            td { "{who}" }
            td { "{question}" }
            td { "{proposed}" }
        }
    }
}

/// The problems of the product shown: of the items that the tree shows, and, when nothing filters the tree, those of no item too;
/// filtered by a text; its count says how many of all it shows.
pub(super) fn problems_panel(products: &[(Arc<Model>, Option<HashSet<usize>>)], state: State) -> Element {
    let text = state.problem_text.read().clone();
    let needle = text.to_lowercase();
    let total: usize = products.iter().map(|(model, _)| model.problems.len()).sum();
    let mut shown: Vec<(usize, usize)> = Vec::new();
    for (at, (model, tree)) in products.iter().enumerate() {
        let name = name_of(model);
        shown.extend((0..model.problems.len()).filter(|&position| {
            let problem = &model.problems[position];
            let owner = model.problem_items[position].map(|owner| model.top(owner));
            let in_tree = tree.as_ref().is_none_or(|items| owner.is_some_and(|owner| items.contains(&owner)));
            let qid = owner.map(|owner| model.items[owner].qid.as_str()).unwrap_or_default();
            in_tree && spec_matches(&name, &format!("{}:{} {} {} {qid}", problem.file, problem.line, problem.rule, problem.message).to_lowercase(), &needle)
        }).map(|position| (at, position)));
    }
    let shown_count = shown.len();
    let mut text_signal = state.problem_text;
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Problems" }
            span { class: "sh-count", title: "of all, in the items that the tree shows", "{shown_count} of {total}" }
            span { class: "panel-label", "what the parser finds wrong in the files: links, the places of the format, unique IDs" }
            input {
                class: "filter",
                r#type: "search",
                placeholder: "Filter, e.g. shop › BR-11",
                value: "{text}",
                oninput: move |event| text_signal.set(event.value()),
            }
        }
        div { class: "panel-body",
            if total == 0 { p { class: "status", "None." } }
            table { class: "links panel-table",
                tr {
                    th { "File" }
                    th { "Rule" }
                    th { "Message" }
                    th { "Item" }
                }
                for (at, position) in shown {
                    {problem_row(&products[at].0, state, position)}
                }
            }
        }
    }
}

/// A row of the problems; a click opens the page of the item that holds it, at its problems.
pub(super) fn problem_row(model: &Model, state: State, position: usize) -> Element {
    let problem = &model.problems[position];
    let place = format!("{} › {}:{}", name_of(model), problem.file, problem.line);
    let rule = problem.rule.clone();
    let message = problem.message.clone();
    let owner = model.problem_items[position].map(|owner| model.top(owner));
    let item = owner.map(|owner| model.items[owner].qid.clone()).unwrap_or_default();
    let open = owner.map(|owner| key_of(model, owner));
    rsx! {
        tr {
            key: "{position}",
            onclick: move |_| {
                if let Some(open) = &open {
                    let page = Page::Item(open.clone());
                    state.unfold_page(&page);
                    state.open(page);
                    scroll_to("problems");
                }
            },
            td { class: "mono", "{place}" }
            td { "{rule}" }
            td { "{message}" }
            td { class: "mono", "{item}" }
        }
    }
}

/// Whether a line of a product, in lower case, matches the filter of the panel, in lower case: a filter `shop › BR-11` names the
/// product before `›`, and the rest is a text of the line; a filter with no `›` is a text of the line of any product.
pub(super) fn spec_matches(product: &str, haystack: &str, filter: &str) -> bool {
    let (spec, rest) = match filter.split_once('›') {
        Some((spec, rest)) => (spec.trim(), rest.trim()),
        None => ("", filter.trim()),
    };
    (spec.is_empty() || spec == product.to_lowercase()) && (rest.is_empty() || haystack.contains(rest))
}

/// Opens the panel on a tab, its filter naming a product, as a click on a count of a row of the tree does.
pub(super) fn show_in_panel(state: State, tab: Tab, product: &str) {
    let filter = format!("{product} › ");
    let (mut text, mut panel) = (if tab == Tab::Todo { state.todo_text } else { state.problem_text }, state.panel);
    text.set(filter);
    if tab == Tab::Todo {
        let mut who = state.todo_who;
        who.set(None);
    }
    panel.set(Some(tab));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_filter() {
        assert!(spec_matches("shop", "uc-3.md:4 br-11 the outcome", "shop › br-11"));
        assert!(!spec_matches("crm", "uc-3.md:4 br-11 the outcome", "shop › br-11"));
        assert!(spec_matches("crm", "uc-3.md:4 br-11 the outcome", "br-11"));
        assert!(spec_matches("shop", "anything", "shop › "));
        assert!(spec_matches("shop", "anything", ""));
    }

    #[test]
    fn a_question_copied() {
        let home = std::env::temp_dir().join(format!("uspecsui-copied-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let root = home.join("specs/products/shop");
        for (path, text) in [
            (".git", "gitdir: elsewhere\n"),
            ("specs/products/shop/README.md", "---\nspecshub: 0.32\n---\n\n# shop\n\nA shop.\n\n- status: proposed\n"),
            ("specs/products/shop/glossary.md", "# Glossary\n\n## Product\n\n### Course\n\nA part of a meal.\n\n// TODO([Maxim]): ambiguity: a group or a moment?\n"),
            ("specs/products/shop/normative/README.md", "# Rules and requirements\n\nThe rules.\n"),
            (
                "specs/products/shop/normative/R-1.md",
                "# R-1: Tips\n\nA tip is shared.\n\n- status: proposed\n\nAs [R-1] says. // TODO([Maxim]): gap: is [R-1] shared evenly? Proposed: yes\n\n[R-1]: R-1.md\n",
            ),
        ] {
            let file = home.join(path);
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("folder created");
            std::fs::write(file, text).expect("file written");
        }
        let model = uspecs_model::Loader::new(&root).load();
        let texts: Vec<String> = todo_rows(&model).iter().map(|row| question_text(&model, row)).collect();
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(
            texts,
            [
                "Open question: shop › Product, R-1\n- File: specs/products/shop/normative/R-1.md:7\n- Kind: gap\n- Who: Maxim\n- Question: is R-1 shared evenly?\n- Proposed: yes\n",
                "Open question: shop › Glossary, Course\n- File: specs/products/shop/glossary.md:9\n- Kind: ambiguity\n- Who: Maxim\n- Question: a group or a moment?\n",
            ]
        );
    }
}
