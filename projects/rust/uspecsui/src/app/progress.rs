//! How far the product is implemented, from the flags of its Scenarios and from what an item with none writes itself, which the model
//! works out, see `uspecs_model::Progress`: a sign,
//! the same in the tree, on the head of a page, on a path, and in the tables of links; and the list of the goals on the Product page, of
//! the use cases on the page of a goal, and of the Scenarios on that of a use case, a row each, which a click opens to what is under it.

use uspecs_model::{Check, GoalProgress, Progress};

use super::*;

/// The sign of how far something is, its word its tooltip: a filled check, verified; a check in a ring, implemented; a half-filled ring,
/// partly; and an empty one, not implemented; nothing for what has no Scenarios and writes nothing, as nobody has said how far it is.
pub(super) fn sign(progress: Progress, title: &str) -> Element {
    let (name, class) = match progress {
        Progress::Verified => ("progress-verified", "sh-sign"),
        Progress::Implemented => ("progress-implemented", "sh-sign"),
        Progress::Partly => ("progress-partly", "sh-sign"),
        Progress::Open => ("progress-open", "sh-sign open"),
        Progress::Unknown => return rsx! {},
    };
    rsx! {
        span { class: "{class}", role: "img", title: "{title}", aria_label: "{title}", {icon(name)} }
    }
}

/// How far something is, in a word.
pub(super) fn progress_word(progress: Progress) -> &'static str {
    match progress {
        Progress::Verified => "verified",
        Progress::Implemented => "implemented",
        Progress::Partly => "partly implemented",
        Progress::Open => "not implemented",
        Progress::Unknown => "no Scenarios",
    }
}

/// The sign of an item, a goal, a use case, a Scenario, or one that writes how far it is; nothing for any other, and for a deferred or
/// a rejected one.
pub(super) fn item_sign(model: &Model, index: usize) -> Element {
    match model.progress_of(index) {
        Some(progress) => sign(progress, progress_word(progress)),
        None => rsx! {},
    }
}

/// How far an item is, on the head of its page after its status: its sign and its count, e.g. `2 of 3 Scenarios implemented`, or, of a
/// Scenario and of an item that writes it, its word; nothing for an item that has none.
pub(super) fn head_progress(model: &Model, index: usize) -> Element {
    let Some(progress) = model.progress_of(index) else { return rsx! {} };
    let text = match model.goals.get(&index).map(goal_tally).or_else(|| use_case_tally(model, index)) {
        Some((tally, true)) => format!("{tally} implemented"),
        Some((tally, false)) => tally,
        None => progress_word(progress).to_string(),
    };
    rsx! {
        span { class: "progress", {sign(progress, progress_word(progress))} "{text}" }
    }
}

/// The sign of a path on the head of its card, its tooltip the Scenarios that check it; nothing for a path with none.
pub(super) fn path_sign(model: &Model, path: usize) -> Element {
    let Some((progress, scenarios)) = model.path_progress(path) else { return rsx! {} };
    let title: Vec<String> = scenarios
        .iter()
        .map(|&scenario| {
            let item = &model.items[scenario];
            let word = model.progress_of(scenario).map_or("", progress_word);
            format!("{} {}: {word}", item.qid, item.name.as_deref().unwrap_or_default())
        })
        .collect();
    sign(progress, &title.join("\n"))
}

/// How many of the Scenarios of a use case, or of the use cases that a Journey goes through, are implemented, and whether it is a count,
/// and not that it has none, or, of a use case that writes how far it is, its word, e.g. `verified, no Scenarios`; none for an item that
/// is no use case.
fn use_case_tally(model: &Model, index: usize) -> Option<(String, bool)> {
    let use_case = model.use_cases.get(&index)?;
    let of = if model.items[index].journey { "use case" } else { "Scenario" };
    if use_case.total == 0 && use_case.progress.is_done() {
        return Some((format!("{}, no {of}s", progress_word(use_case.progress)), false));
    }
    Some(tally(use_case.done, use_case.total, of))
}

/// How many of the use cases of a goal, its own and those of the goals that refine it, are implemented, and whether it is a count.
fn goal_tally(goal: &GoalProgress) -> (String, bool) {
    tally(goal.done, goal.counted.len(), "use case")
}

fn tally(done: usize, total: usize, of: &str) -> (String, bool) {
    if total == 0 { (format!("no {of}s"), false) } else { (format!("{done} of {}", plural(total, of)), true) }
}

fn plural(count: usize, word: &str) -> String {
    format!("{count} {word}{}", if count == 1 { "" } else { "s" })
}

/// The section Goals of the Product page, the one that the page is about: what its use cases come to, each counted once; then its goals,
/// each opening to the goals that refine it, then to its own use cases, and a use case to its Scenarios; then the use cases of no goal, if
/// any. A goal that refines several is under each. None for a product with neither.
pub(super) fn goals_section(model: &Model, state: State, page: &str) -> Option<Section> {
    let mut goals: Vec<usize> = model.goals.keys().copied().collect();
    goals.sort_by_cached_key(|&goal| natural(&model.items[goal].qid));
    let other = model.use_cases_of_no_goal();
    let others = other.use_cases.len() + other.aside.len();
    if goals.is_empty() && others == 0 {
        return None;
    }
    let body = rsx! {
        div { class: "sh-plist",
            {summary(model, &model.counted_use_cases())}
            for &goal in goals.iter().filter(|goal| !model.under.contains_key(goal) && !model.shared.contains(goal)) { {goal_rows(model, state, page, "", 0, Some(goal), &model.goals[&goal])} }
            if others > 0 { {goal_rows(model, state, page, "", 0, None, &other)} }
        }
    };
    Some(Section { emphasis: true, ..Section::plain("sec-goals", "Goals", goals.len(), body) })
}

/// The section Sub-goals of the page of a goal, the goals that refine it, in place of their rows of Downstream, each opening as on the Product
/// page; none for a goal that no goal refines.
pub(super) fn sub_goals_section(model: &Model, state: State, goal: usize, page: &str) -> Option<Section> {
    let goal = model.goals.get(&goal)?;
    if goal.sub_goals.is_empty() {
        return None;
    }
    let body = rsx! {
        div { class: "sh-plist",
            {summary(model, &goal.counted)}
            for &sub in goal.sub_goals.iter() { {goal_rows(model, state, page, "", 0, Some(sub), &model.goals[&sub])} }
        }
    };
    Some(Section { emphasis: true, ..Section::plain("sec-sub-goals", "Sub-goals", goal.sub_goals.len(), body) })
}

/// The section Use cases of the page of a goal, its own, those of a requirement that has it upstream too, the one that the page is about, in place of their rows of Downstream.
pub(super) fn use_cases_section(model: &Model, state: State, goal: usize, page: &str) -> Option<Section> {
    let goal = model.goals.get(&goal)?;
    let all: Vec<usize> = goal.use_cases.iter().chain(&goal.aside).copied().collect();
    if all.is_empty() {
        return None;
    }
    let body = rsx! {
        div { class: "sh-plist",
            {summary(model, &goal.use_cases)}
            for &use_case in all.iter() { {use_case_rows(model, state, page, "", 0, use_case, goal.through.get(&use_case).copied())} }
        }
    };
    Some(Section { emphasis: true, ..Section::plain("sec-use-cases", "Use cases", all.len(), body) })
}

/// The section Scenarios of the page of a use case, by the paths and the requirements they check, in place of their rows of Downstream;
/// none for one with no Scenarios.
pub(super) fn scenarios_section(model: &Model, state: State, use_case: usize) -> Option<Section> {
    let checks = &model.use_cases.get(&use_case)?.checks;
    let count = checks.iter().filter(|check| check.scenario.is_some()).count();
    if count == 0 {
        return None;
    }
    let body = rsx! {
        div { class: "sh-plist", {check_rows(model, state, use_case, 0)} }
    };
    Some(Section::plain("sec-scenarios", "Scenarios", count, body))
}

/// What a number of use cases come to: how many are implemented, then how many of each sign, which says what the sign means.
fn summary(model: &Model, use_cases: &[usize]) -> Element {
    if use_cases.is_empty() {
        return rsx! {};
    }
    let count = |progress: Progress| use_cases.iter().filter(|use_case| model.use_cases[use_case].progress == progress).count();
    let (verified, implemented, bare) = (count(Progress::Verified), count(Progress::Implemented), count(Progress::Unknown));
    let keys = [
        (Progress::Verified, format!("{verified} verified")),
        (Progress::Implemented, format!("{implemented} not verified yet")),
        (Progress::Partly, format!("{} partly", count(Progress::Partly))),
        (Progress::Open, format!("{} not implemented", count(Progress::Open))),
    ];
    rsx! {
        div { class: "sum",
            b { "{verified + implemented} of {plural(use_cases.len(), \"use case\")} implemented" }
            for (progress, text) in keys {
                span { key: "{text}", class: "key", {sign(progress, progress_word(progress))} "{text}" }
            }
            span { class: "key", "{bare} with no Scenarios" }
        }
    }
}

/// A row of the list with the rows under it, if any, drawn hidden while it is folded, so that Find in the page counts them, and unfolds it
/// when it steps there; a click on the row, or Enter or Space on its twisty, opens it, or folds it; folded until it is opened.
fn node(state: State, page: &str, id: &str, kind: &str, depth: usize, cells: Element, under: Option<Element>) -> Element {
    let opens = under.is_some();
    let fold = fold_key(page, &format!("{id}+"));
    let folded = opens && state.is_folded(&fold);
    let (twisty, action) = if folded { ("twisty", "Expand") } else { ("twisty-open", "Collapse") };
    let (keyed, data_fold) = (fold.clone(), if opens { fold.clone() } else { String::new() });
    rsx! {
        div { key: "{id}", class: if folded { "node folded" } else { "node" }, "data-fold": "{data_fold}",
            div {
                class: if opens { "row {kind} opens" } else { "row {kind}" },
                style: "--depth: {depth}",
                onclick: move |_| {
                    if opens {
                        state.toggle_folded(&fold);
                    }
                },
                if opens {
                    span {
                        class: "tw",
                        role: "button",
                        tabindex: "0",
                        title: "{action}",
                        "aria-expanded": "{!folded}",
                        onkeydown: move |event| {
                            if event.key() == Key::Enter || event.key() == Key::Character(" ".to_string()) {
                                event.prevent_default();
                                state.toggle_folded(&keyed);
                            }
                        },
                        {icon(twisty)}
                    }
                } else {
                    span { class: "tw" }
                }
                {cells}
            }
            if let Some(under) = under { div { hidden: folded, {under} } }
        }
    }
}

/// The chip of an item in a row, which opens its page, the row staying as it is.
fn row_chip(model: &Model, state: State, index: usize) -> Element {
    rsx! {
        span { class: "to", onclick: move |event| event.stop_propagation(), {chip(model, state, index)} }
    }
}

/// The place of the sign of a row, kept when it has none, so that the rows stand in line.
fn slot(model: &Model, index: Option<usize>) -> Element {
    rsx! {
        span { class: "slot", if let Some(index) = index { {item_sign(model, index)} } }
    }
}

/// A goal, or, for none, the use cases of no goal: its sign, its chip and its name, a bar of a segment per use case that counts, its own and
/// those of the goals that refine it, full when it is implemented and half when partly, and its count; under it, those goals, then its own
/// use cases. `within` is the goals it is under, as [`use_case_rows`] has it.
fn goal_rows(model: &Model, state: State, page: &str, within: &str, depth: usize, goal: Option<usize>, held: &GoalProgress) -> Element {
    let id = format!("{within}{}", goal.map_or("no-goal", |goal| model.items[goal].qid.as_str()));
    let name = goal.map_or("Use cases of no goal", |goal| model.items[goal].name.as_deref().unwrap_or_default());
    let status = goal.and_then(|goal| model.items[goal].status()).filter(|&status| status != "approved").unwrap_or_default();
    let (count, counts) = goal_tally(held);
    let segments: Vec<(&str, String)> = held
        .counted
        .iter()
        .map(|use_case| {
            let (item, progress) = (&model.items[*use_case], model.use_cases[use_case].progress);
            let class = match progress {
                Progress::Verified | Progress::Implemented => "done",
                Progress::Partly => "partly",
                Progress::Open | Progress::Unknown => "",
            };
            (class, format!("{} {}: {}", item.qid, item.name.as_deref().unwrap_or_default(), progress_word(progress)))
        })
        .collect();
    let cells = rsx! {
        {slot(model, goal)}
        if let Some(goal) = goal { {row_chip(model, state, goal)} }
        span { class: "name", title: "{name}", "{name}" }
        if !status.is_empty() { span { class: "note", "{status}" } }
        span { class: "bar",
            for (at, (class, title)) in segments.into_iter().enumerate() { i { key: "{at}", class: "{class}", title: "{title}" } }
        }
        span { class: if counts { "tally" } else { "tally none" }, "{count}" }
    };
    let all: Vec<usize> = held.use_cases.iter().chain(&held.aside).copied().collect();
    // Not one that it is under itself, as goals in a circle would never end
    let sub_goals: Vec<usize> = held.sub_goals.iter().copied().filter(|&sub| !id.split('/').any(|over| over == model.items[sub].qid)).collect();
    let under = (!all.is_empty() || !sub_goals.is_empty()).then(|| {
        rsx! {
            for &sub in sub_goals.iter() { {goal_rows(model, state, page, &format!("{id}/"), depth + 1, Some(sub), &model.goals[&sub])} }
            for &use_case in all.iter() { {use_case_rows(model, state, page, &format!("{id}/"), depth + 1, use_case, held.through.get(&use_case).copied())} }
        }
    });
    node(state, page, &id, "goal", depth, cells, under)
}

/// A use case: its sign, its chip, the sign of what it contradicts in its sources, and its name, what is of note, its status when it is not approved, that it is a Journey, how many of its
/// Scenarios are verified, and how many of its paths have none, and its count; under it, its Scenarios. `within` is the goal it is under,
/// as one of two goals is a row under each, and `through` the requirement by which it is of that goal, when it does not name it itself.
fn use_case_rows(model: &Model, state: State, page: &str, within: &str, depth: usize, use_case: usize, through: Option<usize>) -> Element {
    let item = &model.items[use_case];
    let measured = &model.use_cases[&use_case];
    let counted = model.is_counted(use_case);
    let name = item.name.clone().unwrap_or_default();
    let mut notes: Vec<String> = Vec::new();
    match item.status() {
        Some("approved") | None => {}
        Some(status) if counted => notes.push(status.to_string()),
        Some(status) => notes.push(format!("{status}, not counted")),
    }
    if item.journey {
        notes.push("journey".to_string());
    }
    if let Some(through) = through {
        notes.push(format!("through {}", model.items[through].qid));
    }
    let checked = measured.checks.iter().any(|check| check.scenario.is_some());
    if counted && measured.verified > 0 && measured.progress != Progress::Verified {
        notes.push(format!("{} verified", measured.verified));
    }
    if counted && checked && measured.bare_paths() > 0 {
        notes.push(format!("{} without a Scenario", plural(measured.bare_paths(), "path")));
    }
    let note = notes.join(" · ");
    let (count, counts) = use_case_tally(model, use_case).filter(|_| counted).unwrap_or_default();
    let cells = rsx! {
        {slot(model, Some(use_case))}
        {row_chip(model, state, use_case)}
        {contradicts_sign(model, use_case)}
        span { class: "name", title: "{name}", "{name}" }
        span { class: "note", "{note}" }
        span { class: if counts { "tally" } else { "tally none" }, "{count}" }
    };
    let under = checked.then(|| check_rows(model, state, use_case, depth + 1));
    node(state, page, &format!("{within}{}", item.qid), if counted { "use-case" } else { "use-case aside" }, depth, cells, under)
}

/// The Scenarios of a use case, each with the paths and the requirements that it checks, and its flag in a word; and its paths with no
/// Scenario, in the order of its page.
fn check_rows(model: &Model, state: State, use_case: usize, depth: usize) -> Element {
    let checks = model.use_cases.get(&use_case).map(|measured| measured.checks.as_slice()).unwrap_or_default();
    rsx! {
        for (at, check) in checks.iter().enumerate() { {check_row(model, state, use_case, depth, at, checks, check)} }
    }
}

fn check_row(model: &Model, state: State, use_case: usize, depth: usize, at: usize, checks: &[Check], check: &Check) -> Element {
    let prefix = format!("{}-", model.items[use_case].qid);
    // A path by its label, e.g. `2a`, and a requirement by its ID within the use case, e.g. `R1`
    let labels: Vec<String> = check
        .parts
        .iter()
        .map(|&part| {
            let item = &model.items[part];
            if item.label.is_empty() { item.qid.strip_prefix(&prefix).unwrap_or(&item.qid).to_string() } else { item.label.clone() }
        })
        .collect();
    let (name, note, aside) = match check.scenario {
        Some(scenario) => {
            let item = &model.items[scenario];
            let note = match model.progress_of(scenario) {
                Some(progress) => progress_word(progress).to_string(),
                None => format!("{}, not counted", item.status().unwrap_or_default()),
            };
            (item.name.clone().unwrap_or_default(), note, !model.is_counted(scenario))
        }
        None => {
            let name = check.parts.first().and_then(|&path| model.items[path].name.as_deref()).map_or("The main path".to_string(), |name| plain(model, name));
            // A Scenario of a step of the path is listed before it, and does not run the path
            let steps = checks.iter().any(|other| other.scenario.is_some() && other.parts.iter().any(|part| check.parts.contains(part)));
            (name, if steps { "no Scenario of the whole path" } else { "no Scenario" }.to_string(), true)
        }
    };
    rsx! {
        div { key: "{at}", class: if aside { "row check aside" } else { "row check" }, style: "--depth: {depth}",
            span { class: "tw" }
            {slot(model, check.scenario)}
            for label in labels.iter() { span { key: "{label}", class: "label", title: "What it checks of the use case", "{label}" } }
            if let Some(scenario) = check.scenario { {row_chip(model, state, scenario)} }
            span { class: "name", title: "{name}", "{name}" }
            span { class: "note", "{note}" }
        }
    }
}
