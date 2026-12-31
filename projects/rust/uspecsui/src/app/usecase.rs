//! The page of a use case, its paths first among its sections: before the sections of every page of an item, Conditions, the precondition
//! and the guarantees, and Paths, the section that the page is about, under a thick rule, the main path a card, under each of its steps the
//! extensions that start at it, a chip each by how it ends, and those of any step in its head, then each extension a card, its rail by how
//! it ends, which a click on its head folds; its requirements, a card each, a step or a path that one cites going to it on the page. What
//! is folded is kept while the window is open, by the page, in `State::sections`.

use super::*;

/// The fields of a use case that its section Conditions shows, and not its head.
pub(super) const CONDITIONS: [&str; 3] = ["precondition", "success_guarantee", "minimal_guarantee"];

/// The id of the section Paths on the page, which a chip of an extension and a step of a requirement scroll in.
const PATHS: &str = "sec-paths";

/// The id of a path on the page of its use case, by its label, e.g. `path-2a`.
fn path_id(label: &str) -> String {
    format!("path-{label}")
}

/// The step where an extension starts, by its label, as `uspecs.py` reads it: `2` for `2a`, `2a1` for `2a1a`, and `*` for `*a`, which
/// starts at any step.
pub(super) fn anchor_of(label: &str) -> &str {
    label.char_indices().last().map_or("", |(at, _)| &label[..at])
}

/// The sections of the page of a use case before those of every page of an item: Conditions, its precondition and its guarantees, and
/// Paths, the section that the page is about, with Collapse extensions.
pub(super) fn use_case_sections(model: &Model, state: State, index: usize, page: &str) -> Vec<Section> {
    let item = &model.items[index];
    let conditions: Vec<&uspecs_model::Field> = CONDITIONS.iter().filter_map(|key| item.field(key)).collect();
    let paths: Vec<usize> = model.parts(index).filter(|&part| model.items[part].kind == Kind::Path).collect();
    let main = paths.iter().copied().find(|&path| model.items[path].label == "main");
    let extensions: Vec<usize> = paths.iter().copied().filter(|&path| model.items[path].label != "main").collect();
    let mut sections: Vec<Section> = Vec::new();
    if !conditions.is_empty() {
        let body = conditions_view(model, state, item.file, &conditions);
        sections.push(Section { id: "sec-conditions".to_string(), heading: "Conditions".to_string(), count: Some(conditions.len()), emphasis: false, action: None, body, folded_first: false, tally: None, groups: Vec::new() });
    }
    if !paths.is_empty() {
        let action = extensions_action(model, state, page, &extensions);
        let body = rsx! {
            if let Some(main) = main { {path_card(model, state, main, &extensions, Some(page))} }
            if !extensions.is_empty() {
                div { class: "sh-subhead",
                    h3 { "Extensions" }
                    span { class: "sh-count", "{extensions.len()}" }
                    span { class: "hint", "each at the step where it starts, by how it ends" }
                }
                for &path in extensions.iter() {
                    {path_card(model, state, path, &extensions, Some(page))}
                }
            }
        };
        sections.push(Section { id: PATHS.to_string(), heading: "Paths".to_string(), count: Some(paths.len()), emphasis: true, action, body, folded_first: false, tally: None, groups: Vec::new() });
    }
    sections
}

/// Collapse extensions, an icon at the right end of the head of Paths, which folds every extension, or Expand extensions, when every one
/// is folded, which opens them; none for a use case with no extension.
fn extensions_action(model: &Model, state: State, page: &str, extensions: &[usize]) -> Option<Element> {
    if extensions.is_empty() {
        return None;
    }
    let keys: Vec<String> = extensions.iter().map(|&path| fold_key(page, &path_id(&model.items[path].label))).collect();
    let folded = {
        let sections = state.sections.read();
        keys.iter().all(|key| sections.contains(key))
    };
    let (name, label) = if folded { ("expand-all", "Expand extensions") } else { ("collapse-all", "Collapse extensions") };
    Some(rsx! {
        button {
            class: "sh-iconbtn act",
            title: "{label}",
            aria_label: "{label}",
            onclick: move |event| {
                event.stop_propagation();
                for key in keys.iter() {
                    state.set_folded(key, !folded);
                }
            },
            {icon(name)}
        }
    })
}

/// The precondition and the guarantees of a use case, each its label after a dot, the success guarantee's in the colour of the ending
/// success, and its text.
fn conditions_view(model: &Model, state: State, from: usize, conditions: &[&uspecs_model::Field]) -> Element {
    rsx! {
        dl { class: "sh-conds",
            for field in conditions.iter() {
                dt { key: "{field.key}-term", class: if field.key == "success_guarantee" { "success" } else { "" }, "{spell_key(&field.key)}" }
                dd {
                    {rich(model, state, from, &field.value)}
                    {bullets_view(model, state, from, &field.children)}
                }
            }
        }
    }
}

/// A path of a use case as a card, its rail in the colour of how it ends: its head, its label, the main one a dark pill, its condition,
/// its upstreams, the extensions of any step for the main path, how far it is implemented, where it starts, or the number of steps of the
/// main path, and how it ends, back to a step, fail, or success; where it applies, its variants and its settings; and its steps, each its
/// number, its text, the channels it names, the interaction contexts that support it, its outcomes, and the extensions that start at it, a chip each; then its
/// open questions and decisions, a box each. On the page
/// of its use case, `page`, a click on its head folds it, and a chip goes to its extension; elsewhere, on the page of the path, a chip
/// opens the page of its extension.
pub(super) fn path_card(model: &Model, state: State, path: usize, extensions: &[usize], page: Option<&str>) -> Element {
    let item = &model.items[path];
    let label = item.label.clone();
    let main = label == "main";
    let id = path_id(&label);
    let fold = page.map(|page| fold_key(page, &id));
    let folded = fold.as_ref().is_some_and(|fold| state.sections.read().contains(fold));
    let condition = item.name.clone().unwrap_or_default();
    let upstreams = labels_text(&item.upstreams);
    let steps: Vec<usize> = model.parts(model.top(path)).filter(|&step| model.items[step].path == Some(path)).collect();
    let ending = item.field("ending").map(|field| field.value.clone()).unwrap_or_default();
    let back_to = item.field("back_to").map(|field| field.value.clone()).unwrap_or_default();
    let tone = tone(&ending);
    let ending_text = if ending == "back" && !back_to.is_empty() { format!("back to {back_to}") } else { ending.clone() };
    let applies = item.field("applies_in").map(|field| field.value.clone()).unwrap_or_default();
    // The settings where the extension runs, its one condition or a sub-bullet each, which all hold
    let when = item
        .field("applies_when")
        .map(|field| if field.value.is_empty() { field.children.iter().map(|child| child.text.clone()).collect::<Vec<_>>().join(", and ") } else { field.value.clone() })
        .unwrap_or_default();
    let anchor = anchor_of(&label);
    let at = match (main, anchor) {
        (true, _) => format!("{} {}", steps.len(), if steps.len() == 1 { "step" } else { "steps" }),
        (false, "*") => "at any step".to_string(),
        (false, step) => format!("at step {step}"),
    };
    let any: Vec<usize> = if main { extensions.iter().copied().filter(|&extension| anchor_of(&model.items[extension].label) == "*").collect() } else { Vec::new() };
    let from = item.file;
    // Its open questions and decisions, alerts after its steps, the one picked in the panel marked; its marks are in the text of its steps
    let focus = focused_question(model, state, path);
    let class = format!("sh-ucpath {tone}{}{}", if main { " main" } else { "" }, if folded { " folded" } else { "" });
    let foldable = fold.is_some();
    let data_fold = fold.clone().unwrap_or_default();
    let (twisty, action) = if folded { ("twisty", "Expand") } else { ("twisty-open", "Collapse") };
    rsx! {
        div { key: "{id}", id: "{id}", class: "{class}", "data-fold": "{data_fold}",
            div {
                class: if foldable { "head fold" } else { "head" },
                title: if foldable { "{action} the path" } else { "" },
                onclick: move |_| {
                    if let Some(fold) = &fold {
                        state.toggle_folded(fold);
                    }
                },
                if foldable { span { class: "tw", {icon(twisty)} } }
                span { class: "label", "{label}" }
                if !condition.is_empty() { span { class: "cond", {head_text(model, state, from, &condition)} } }
                if !upstreams.is_empty() { span { class: "ups", "(" {head_text(model, state, from, &upstreams)} ")" } }
                if !any.is_empty() {
                    span { class: "anystep",
                        "at any step"
                        for &extension in any.iter() { {branch_chip(model, state, extension, page)} }
                    }
                }
                {path_sign(model, path)}
                span { class: "at", "{at}" }
                if !ending.is_empty() { span { class: "sh-badge {tone}", "{ending_text}" } }
            }
            // Folded, its steps are drawn hidden, so that Find in the page counts them, and unfolds the path when it steps there
            div { style: if folded { "display: none" } else { "display: contents" },
                if !applies.is_empty() { div { class: "applies", "applies in " {rich(model, state, from, &applies)} } }
                if !when.is_empty() { div { class: "applies", "applies when " {rich(model, state, from, &when)} } }
                ol { class: "steps",
                    for step in steps { {step_card(model, state, step, &label, extensions, page)} }
                }
                for (n, question) in item.questions.iter().enumerate().filter(|(_, question)| !question.is_mark()) {
                    {question_box(question, &format!("q-{n}"), focus == Some(n), &|text: &str| rich(model, state, from, text))}
                }
            }
        }
    }
}

/// A text in the head of a path, its links opening their items, a click on one not folding the path.
fn head_text(model: &Model, state: State, from: usize, text: &str) -> Element {
    rsx! {
        for (position, segment) in segments(model, text).into_iter().enumerate() {
            match segment {
                Segment::Text(_) | Segment::Code(_) => segment_view(model, state, from, position, segment),
                link => rsx! {
                    span { key: "{position}", onclick: move |event| event.stop_propagation(), {segment_view(model, state, from, position, link)} }
                },
            }
        }
    }
}

/// A step of a path: its number in a circle, its label as its tooltip; its text, its `// TODO` marked, and its upstreams; the channels
/// it names, the interaction contexts that support it, and its outcomes; and the extensions that start at it, a chip each.
fn step_card(model: &Model, state: State, step: usize, path_label: &str, extensions: &[usize], page: Option<&str>) -> Element {
    let item = &model.items[step];
    let label = item.label.clone();
    let number = label.strip_prefix(path_label).filter(|number| !number.is_empty()).unwrap_or(&label).to_string();
    let text = match (&item.kind, &item.target) {
        (Kind::ReferenceStep, Some(target)) => format!("[{target}] {}", item.name.clone().unwrap_or_default()),
        _ => item.name.clone().unwrap_or_default(),
    };
    let upstreams = labels_text(&item.upstreams);
    let channels = channels_text(item);
    let outcomes = outcomes_text(item);
    let outcome_word = if item.outcomes.len() == 1 { "outcome" } else { "outcomes" };
    // The interaction contexts of the design in which the step is done, by their `supports` and their parts
    let mut supported: Vec<usize> =
        model.links_in[step].iter().map(|&link| model.links[link].from).filter(|&from| model.items[from].kind == Kind::InteractionContext).collect();
    supported.sort_unstable();
    supported.dedup();
    let starting: Vec<usize> = extensions.iter().copied().filter(|&extension| anchor_of(&model.items[extension].label) == label).collect();
    let from = item.file;
    rsx! {
        li { key: "{label}", id: "step-{label}",
            span { class: "n", title: "{label}", "{number}" }
            div { class: "text",
                {inline(model, state, from, &text)}
                if !upstreams.is_empty() { span { class: "upstreams", " (" {rich(model, state, from, &upstreams)} ")" } }
            }
            if !channels.is_empty() || !supported.is_empty() || !outcomes.is_empty() {
                div { class: "meta",
                    if !channels.is_empty() { span { "on " {rich(model, state, from, &channels)} } }
                    if !supported.is_empty() {
                        span {
                            "in"
                            for context in supported { {chip(model, state, context)} }
                        }
                    }
                    if !outcomes.is_empty() { span { "{outcome_word} " {rich(model, state, from, &outcomes)} } }
                }
            }
            if !starting.is_empty() {
                div { class: "branches",
                    for &extension in starting.iter() { {branch_chip(model, state, extension, page)} }
                }
            }
        }
    }
}

/// The channels that a step names, a link each; none when it happens on all those of its use case, which the head of the page lists.
fn channels_text(item: &Item) -> String {
    item.channels.iter().map(|channel| format!("[{channel}]")).collect::<Vec<_>>().join(", ")
}

/// The outcomes of a step as the step writes them: `new` or `deleted`, the Entity, the fields it writes, and its state.
fn outcomes_text(item: &Item) -> String {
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
    outcomes.join(", ")
}

/// An extension as a chip under the step where it starts, or in the head of the main path: its label and how it ends, `↩ 3` back to
/// step 3, `✕` fail, or `✓` success, in the colour of its ending, its condition as its tooltip; a click goes to its card, open, on the
/// page of its use case, `page`, and opens its page elsewhere, or with Ctrl.
fn branch_chip(model: &Model, state: State, extension: usize, page: Option<&str>) -> Element {
    let item = &model.items[extension];
    let label = item.label.clone();
    let ending = item.field("ending").map(|field| field.value.clone()).unwrap_or_default();
    let back_to = item.field("back_to").map(|field| field.value.clone()).unwrap_or_default();
    let how = match ending.as_str() {
        "back" => format!("↩ {back_to}"),
        "fail" => "✕".to_string(),
        "success" => "✓".to_string(),
        _ => String::new(),
    };
    let ends = if ending == "back" { format!("back to step {back_to}") } else { ending.clone() };
    let condition = plain(model, item.name.as_deref().unwrap_or_default());
    let tip = format!("{label} {condition}: {ends}");
    let tone = tone(&ending);
    let id = path_id(&label);
    let fold = page.map(|page| fold_key(page, &id));
    let open = page_of(model, extension);
    rsx! {
        a {
            key: "{label}",
            class: "sh-branch {tone}",
            title: "{tip}",
            onclick: move |event| {
                event.stop_propagation();
                match &fold {
                    Some(fold) if !with_ctrl(&event) => {
                        state.set_folded(fold, false);
                        go_to(&id, PATHS, true);
                    }
                    _ => state.click(&event, open.clone()),
                }
            },
            b { "{label}" }
            if !how.is_empty() { span { "{how}" } }
        }
    }
}

/// A step or a path that cites a requirement, in the head of its card on the page of its use case, `page`: a click goes to it on the
/// page, its path and the section Paths open, and opens its own page with Ctrl.
pub(super) fn cited_chip(model: &Model, state: State, part: usize, page: &str) -> Element {
    let item = &model.items[part];
    let label = item.label.clone();
    let name = item.name.clone().unwrap_or_default();
    let open = page_of(model, part);
    let (id, path) = match item.path {
        Some(path) => (format!("step-{label}"), path_id(&model.items[path].label)),
        None => (path_id(&label), path_id(&label)),
    };
    let folds = [fold_key(page, PATHS), fold_key(page, &path)];
    rsx! {
        a {
            key: "{id}",
            class: "part",
            title: "{name}",
            onclick: move |event| {
                if with_ctrl(&event) {
                    state.click(&event, open.clone());
                    return;
                }
                for fold in folds.iter() {
                    state.set_folded(fold, false);
                }
                go_to(&id, PATHS, true);
            },
            "{label}"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchors() {
        assert_eq!(anchor_of("2a"), "2");
        assert_eq!(anchor_of("12b"), "12");
        assert_eq!(anchor_of("2a1a"), "2a1");
        assert_eq!(anchor_of("*a"), "*");
        assert_eq!(anchor_of(""), "");
    }

    /// test:uspecs:SC-150: a step on one channel of several shows it, and a step that names none shows none
    #[test]
    fn a_step_shows_the_channels_it_names() {
        let product = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.claude/skills/uspecs-specshub/examples/shop/specs/products/ordering");
        let model = uspecs_model::Loader::new(&product).load();
        let shown = |step: &str| channels_text(&model.items[model.by_qid[step]]);
        assert_eq!(shown("UC-ORD-1-1a1"), "[`Kiosk`]");
        assert_eq!(shown("UC-ORD-1-1"), "");
        // The step itself links its channel, whose page a click opens
        let kiosk = model.resolve("`Kiosk`").expect("the channel");
        let step = model.by_qid["UC-ORD-1-1a1"];
        assert!(model.links_out[step].iter().any(|&link| model.links[link].to == kiosk));
    }
}
