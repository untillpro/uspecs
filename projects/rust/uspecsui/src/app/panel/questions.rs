//! The tab of the open questions of the panel: those of every product, then those of the specifications hub itself, high first, then by
//! their specification in the order of the tree, then by the number of their ID; never the decisions.

use super::*;
use uspecs_model::{Question as Asked, Severity};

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

/// An open question: what holds it, its place among the questions of that holder, where it lives, the line of its alert or its mark in
/// its file, and the question.
pub(super) struct TodoRow {
    pub(super) holder: Holder,
    pub(super) n: usize,
    pub(super) place: (u8, String),
    pub(super) line: usize,
    pub(super) question: Asked,
}

/// Where an item lives, in the order in which the panel lists the open questions: the Product, the model of the product, the Journeys,
/// each context, then the glossary, which holds no item, as the tree has it last.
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

/// Where the open questions of the terms of the glossary live, after those of the items.
fn glossary_place() -> (u8, String) {
    (5, "Glossary".to_string())
}

/// Whether an item is an origin of the Library, which the model of every product of a hub holds, and whose questions are of the Library.
fn of_library(item: &Item) -> bool {
    item.qid.starts_with("library/")
}

/// The open questions of a product, of its items and of the terms of its glossary, but the decisions.
pub(in crate::app) fn product_todos(model: &Model) -> usize {
    let library: usize = model.items.iter().filter(|item| of_library(item)).map(|item| item.questions.iter().filter(|question| !question.decided()).count()).sum();
    model.open_questions() - library
}

/// The open questions of the hub: of its products, then of its Library, its deliverables, and its projects.
pub(in crate::app) fn hub_todos(hub: &Hub) -> usize {
    hub.products.iter().map(|model| product_todos(model)).sum::<usize>() + hub.workspace.as_ref().map_or(0, |workspace| workspace.marks.len())
}

/// Who answers, one name across the hub: `library/JaneDoe`, as what is shared names a Stakeholder of the Library, is JaneDoe.
fn who_of(question: &Asked) -> &str {
    let who = question.owner().unwrap_or_default();
    who.strip_prefix("library/").unwrap_or(who)
}

/// Every open question of a product, of its items and of the terms of its glossary, but the decisions, in the order of the tree: by where
/// it lives, then in the order of the items, or of the terms.
pub(super) fn todo_rows(model: &Model) -> Vec<TodoRow> {
    let mut rows = Vec::new();
    for (item, held) in model.items.iter().enumerate().filter(|(_, item)| !of_library(item)) {
        for (n, question) in held.questions.iter().enumerate().filter(|(_, question)| !question.decided()) {
            let top = model.top(item);
            rows.push(TodoRow { holder: Holder::Item { item, top }, n, place: place_of(model, top), line: question.line, question: question.clone() });
        }
    }
    for (term, held) in model.glossary.iter().flat_map(|glossary| glossary.terms.iter().enumerate()) {
        for (n, question) in held.questions.iter().enumerate().filter(|(_, question)| !question.decided()) {
            rows.push(TodoRow { holder: Holder::Term(term), n, place: glossary_place(), line: question.line, question: question.clone() });
        }
    }
    rows.sort_by(|a, b| (a.place.0, &a.place.1, a.holder.order(), a.n).cmp(&(b.place.0, &b.place.1, b.holder.order(), b.n)));
    rows
}

/// The rank of a question by its severity, high first, then a mark of before 0.35, which has none.
fn severity_rank(question: &Asked) -> u8 {
    match question.severity() {
        Some(Severity::High) => 0,
        Some(Severity::Medium) => 1,
        Some(Severity::Low) => 2,
        None => 3,
    }
}

/// The columns of an open question, for the text filter: its ID, its severity, its kind, who answers it, its question, and its proposed
/// answer.
fn words_of(question: &Asked) -> String {
    format!(
        "{} {} {} {} {} {}",
        question.id_or_empty(),
        question.severity().map_or("", Severity::word),
        question.kind().unwrap_or_default(),
        who_of(question),
        question.text,
        question.proposed().unwrap_or_default()
    )
}

/// What the text filter of the open questions looks in: where it is, the kind of the problem, who answers it, the question, the proposed
/// answer, and the IDs and names of the items, or the name of the term.
pub(super) fn todo_haystack(model: &Model, row: &TodoRow) -> String {
    let mut text = format!("{} {}", row.place.1, words_of(&row.question));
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
                text.push(' ');
                text.push_str(&term.name);
            }
        }
    }
    text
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
    file_in_repo(&model.root.join(model.files.get(file).map(String::as_str).unwrap_or_default()))
}

/// A file relative to the root of its repository, with `/`; whole, outside a repository.
fn file_in_repo(path: &Path) -> String {
    // `.git` is a folder in a clone, and a file in a worktree
    let repository = path.ancestors().find(|folder| folder.join(".git").exists());
    repository.and_then(|repository| path.strip_prefix(repository).ok()).unwrap_or(path).display().to_string().replace('\\', "/")
}

/// An open question as its menu copies it, to paste to an agent: what it is, its specification named as its line starts, its item and its
/// ID, and the columns of its line, with the file and the line of its alert or its mark, then its evidence, its quotes, two a list, and
/// its problem, with the readings of an ambiguity a list under it; nothing of what it lacks.
fn copied(place: &str, item: &str, (file, line): (String, usize), question: &Asked, plain: impl Fn(&str) -> String) -> String {
    let named: String = [item, question.id_or_empty()].iter().filter(|part| !part.is_empty()).map(|part| format!(", {part}")).collect();
    let mut text = format!("Open question: {place}{named}");
    text.push_str(&format!("\n- File: {file}:{line}"));
    let quotes: Vec<String> = question.quotes().iter().map(|quote| plain(quote)).collect();
    let lists = |label: &str, value: Option<String>, entries: Vec<String>| -> String {
        let mut written = match value.filter(|value| !value.is_empty()) {
            Some(value) => format!("\n- {label}: {value}"),
            None if entries.is_empty() => String::new(),
            None => format!("\n- {label}:"),
        };
        for entry in entries {
            written.push_str(&format!("\n  - {entry}"));
        }
        written
    };
    for (label, value) in [
        ("Severity", question.severity().map(|severity| severity.word().to_string())),
        ("Kind", question.kind().map(str::to_string)),
        ("Who", Some(who_of(question).to_string())),
        ("Question", Some(plain(&question.text))),
    ] {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            text.push_str(&format!("\n- {label}: {value}"));
        }
    }
    match quotes.as_slice() {
        [one] => text.push_str(&format!("\n- Quote: {one}")),
        _ => text.push_str(&lists("Quote", None, quotes)),
    }
    text.push_str(&lists("Problem", question.problem().map(&plain), question.readings().iter().map(|reading| plain(reading)).collect()));
    if let Some(proposed) = question.proposed().map(&plain).filter(|value| !value.is_empty()) {
        text.push_str(&format!("\n- Proposed: {proposed}"));
    }
    text.push('\n');
    text
}

fn question_text(spec: &str, model: &Model, row: &TodoRow) -> String {
    let item = holder_name(model, row.holder).unwrap_or_default();
    copied(&format!("{spec} › {}", row.place.1), &item, (file_of(model, row.holder), row.line), &row.question, |text| plain(model, text))
}

/// An open question that the panel lists, and what its line starts with.
struct Question {
    spec: String,
    of: Of,
}

/// What an open question is of: a product, or the specifications hub itself, by its place among the marks of the hub.
enum Of {
    Product(Arc<Model>, TodoRow),
    Hub(Arc<Workspace>, usize),
}

impl Question {
    fn question(&self) -> &Asked {
        match &self.of {
            Of::Product(_, row) => &row.question,
            Of::Hub(workspace, at) => &workspace.marks[*at].question,
        }
    }

    /// What the text filter looks in.
    fn line(&self) -> String {
        match &self.of {
            Of::Product(model, row) => todo_haystack(model, row),
            Of::Hub(workspace, at) => {
                let mark = &workspace.marks[*at];
                format!("{} {} {}", mark.place, mark.item, words_of(&mark.question))
            }
        }
    }

    /// What its menu copies.
    fn text(&self) -> String {
        match &self.of {
            Of::Product(model, row) => question_text(&self.spec, model, row),
            Of::Hub(workspace, at) => {
                let mark = &workspace.marks[*at];
                let file = file_in_repo(&workspace.root.join(&mark.file));
                copied(&format!("{} › {}", self.spec, mark.place), &mark.item, (file, mark.line), &mark.question, hub_plain)
            }
        }
    }
}

/// The open questions that the panel shows, in its order.
type ShownTodos = Arc<Vec<Question>>;

/// The open questions of the hub whole, but the decisions: by their severity, high first, then the marks of before 0.35, which have none;
/// within a severity by their specification, in the order of the tree, of every product, then of the Library, the deliverables, and the
/// projects; then by the number of their ID, the series of their specification, those with none in the order of the tree; filtered by who
/// answers them and by a text; its count says how many of all it shows.
pub(super) fn todo_panel(hub: &Hub, state: State, controls: Controls) -> Element {
    let mut rows: Vec<Question> = Vec::new();
    for model in &hub.products {
        let spec = spec_name(hub, "product", &name_of(model));
        rows.extend(todo_rows(model).into_iter().map(|row| Question { spec: spec.clone(), of: Of::Product(model.clone(), row) }));
    }
    if let Some(workspace) = &hub.workspace {
        rows.extend(workspace.marks.iter().enumerate().map(|(at, mark)| Question { spec: of_spec(hub, &mark.spec), of: Of::Hub(workspace.clone(), at) }));
    }
    let total = rows.len();
    let order = spec_order(rows.iter().map(|row| row.spec.as_str()));
    // A stable sort, which keeps the order of the tree among the marks with no ID
    rows.sort_by_key(|row| (severity_rank(row.question()), order[&row.spec], id_number(row.question().id_or_empty())));
    let mut whos: BTreeMap<String, usize> = BTreeMap::new();
    for row in &rows {
        *whos.entry(who_of(row.question()).to_string()).or_default() += 1;
    }
    let whos: Vec<(String, usize)> = whos.into_iter().collect();
    let who = state.todo_who.read().clone();
    let text = state.todo_text.read().clone();
    let needle = text.to_lowercase();
    rows.retain(|row| who.as_deref().is_none_or(|who| who_of(row.question()) == who) && spec_matches(&row.spec, &row.line(), &needle));
    let shown: ShownTodos = Arc::new(rows);
    let shown_count = shown.len();
    let all_class = if who.is_none() { "toggle on" } else { "toggle" };
    let mut who_signal = state.todo_who;
    let mut text_signal = state.todo_text;
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Open questions" }
            span { class: "sh-count", title: "of all of the hub", "{shown_count} of {total}" }
            span { class: "panel-label", "Who" }
            button { class: "{all_class}", onclick: move |_| who_signal.set(None), "All" }
            for (name, count) in whos {
                {who_button(state, name, count, who.as_deref())}
            }
            span { class: "panel-label", "high first" }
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
                    th { "ID" }
                    th { "Item" }
                    th { "Severity" }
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

/// A row of the open questions, its ID in mono, and its severity in the colour of its alert; a click opens the page of its item, the tree
/// down to it, and the page at the question; or the glossary at the question of its term, the section of the term open; or the page of the
/// specifications hub that has it. A right click opens its menu, and
/// with Shift that of the browser, as on a page.
fn todo_row(state: State, controls: Controls, shown: &ShownTodos, at: usize) -> Element {
    let row = &shown[at];
    let todo = row.question();
    // What holds the question, its place among the questions there, the page that shows it, and the columns of its line
    let (holder, n, page, place, item, question, proposed) = match &row.of {
        Of::Product(model, held) => {
            let (holder, page) = match held.holder {
                Holder::Item { item, top } => (key_of(model, item), Page::Item(key_of(model, top))),
                Holder::Term(term) => {
                    let Some(term) = model.glossary.as_ref().and_then(|glossary| glossary.terms.get(term)) else {
                        return rsx! {};
                    };
                    (term_holder(model, term), collection_page_of(model, GLOSSARY))
                }
            };
            let proposed = todo.proposed().map(|text| plain(model, text));
            (holder, held.n, page, held.place.1.clone(), holder_name(model, held.holder).unwrap_or_default(), plain(model, &todo.text), proposed)
        }
        Of::Hub(workspace, at) => {
            let mark = &workspace.marks[*at];
            let page = page_of_mark(&mark.page, workspace.library.as_ref().and_then(|library| library.taker.as_deref()));
            (mark.page.clone(), mark.n, page, mark.place.clone(), mark.item.clone(), hub_plain(&todo.text), todo.proposed().map(hub_plain))
        }
    };
    let of_hub = matches!(row.of, Of::Hub(..));
    // Its question up to its first code or link, which the page of the specifications hub draws as one text
    let words = todo.text.split(['`', '[']).next().unwrap_or_default().trim().to_lowercase();
    let term = matches!(&row.of, Of::Product(_, held) if matches!(held.holder, Holder::Term(_)));
    let item_class = if term { "" } else { "mono" };
    let place = format!("{} › {place}", row.spec);
    let (who, kind, proposed) = (who_of(todo).to_string(), todo.kind().unwrap_or_default().to_string(), proposed.unwrap_or_default());
    let (id, severity, tone) = (todo.id_or_empty().to_string(), todo.severity().map_or("", Severity::word), question_tone(todo));
    let focused = state.todo_focus.read().as_ref().is_some_and(|(focus, m)| *focus == holder && *m == n);
    let class = if focused { "selected" } else { "" };
    let mut focus = state.todo_focus;
    let (questions, menu_page, key) = (shown.clone(), page.clone(), format!("{holder}#{n}"));
    rsx! {
        tr {
            key: "{key}",
            class: "{class}",
            oncontextmenu: move |event| {
                if event.modifiers().shift() {
                    return;
                }
                event.prevent_default();
                let texts: Vec<String> = questions.iter().map(Question::text).collect();
                let on = MenuOn::Questions(Questions { one: texts[at].clone(), shown: texts.join("\n"), count: texts.len() });
                let point = event.client_coordinates();
                open_context(controls, point.x, point.y, menu_page.clone(), on);
            },
            onclick: move |_| {
                focus.set(Some((holder.clone(), n)));
                state.unfold_page(&page);
                state.open(page.clone());
                if of_hub {
                    select_on_page(&words, 0);
                } else {
                    scroll_to("todo-focus");
                }
            },
            td { class: "where", title: "{place}", "{row.spec}" }
            td { class: "mono", "{id}" }
            td { class: "{item_class}", "{item}" }
            td { class: "q-severity {tone}", "{severity}" }
            td { "{kind}" }
            td { "{who}" }
            td { "{question}" }
            td { "{proposed}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let texts: Vec<String> = todo_rows(&model).iter().map(|row| question_text("shop", &model, row)).collect();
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
