//! The tab Code issues of the panel: the known problems of the code of the projects, each a file `issues/I-<n>.md` of its project, high
//! first, then project by project in the order of the tree, then by the number of their ID; who fixes each, and how.

use super::*;
use uspecs_model::Severity;
use ws::CodeIssue;

/// The rank of an issue by its severity, high first, then one with no severity that is known.
fn severity_rank(issue: &CodeIssue) -> u8 {
    match issue.severity {
        Some(Severity::High) => 0,
        Some(Severity::Medium) => 1,
        Some(Severity::Low) => 2,
        None => 3,
    }
}

/// The tone of the severity of an issue, as the colour of its alert: `high`, or `warning` for medium and low.
fn issue_tone(issue: &CodeIssue) -> &'static str {
    if issue.severity == Some(Severity::High) { "high" } else { "warning" }
}

/// Who fixes an issue, one name across the hub: `[library/JaneDoe]` is JaneDoe.
fn owner_of(issue: &CodeIssue) -> String {
    let owner = issue.owner.trim().trim_start_matches('[').trim_end_matches(']');
    owner.strip_prefix("library/").unwrap_or(owner).to_string()
}

/// The issues of the projects of the hub, high first, then by their project in the order of the tree, then by the number of their ID,
/// filtered by a text; its count says how many of all it shows.
pub(super) fn issues_panel(hub: &Hub, state: State) -> Element {
    let text = state.issue_text.read().clone();
    let needle = text.to_lowercase();
    let mut shown: Vec<(String, CodeIssue)> = hub
        .workspace
        .as_ref()
        .map(|workspace| workspace.issues.iter().map(|issue| (spec_name(hub, "project", &issue.project), issue.clone())).collect())
        .unwrap_or_default();
    let total = shown.len();
    shown.retain(|(spec, issue)| {
        let severity = issue.severity.map_or("", Severity::word);
        spec_matches(spec, &format!("{} {severity} {} {} {} {}", issue.id, issue.name, owner_of(issue), issue.consequence, issue.fix), &needle)
    });
    let order = spec_order(shown.iter().map(|(spec, _)| spec.as_str()));
    shown.sort_by_key(|(spec, issue)| (severity_rank(issue), order[spec], id_number(&issue.id)));
    let shown_count = shown.len();
    let mut text_signal = state.issue_text;
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Code issues" }
            span { class: "sh-count", title: "of all of the hub", "{shown_count} of {total}" }
            span { class: "panel-label", "the known problems of the code of the projects: who fixes each, and how; high first" }
            input {
                class: "filter",
                r#type: "search",
                placeholder: "Filter, e.g. backend › I-1",
                value: "{text}",
                oninput: move |event| text_signal.set(event.value()),
            }
        }
        div { class: "panel-body",
            if total == 0 { p { class: "status", "None." } }
            table { class: "links panel-table",
                tr {
                    th { "Where" }
                    th { "ID" }
                    th { "Severity" }
                    th { "What is wrong" }
                    th { "Owner" }
                    th { "Consequence" }
                    th { "Fix" }
                }
                for (spec, issue) in shown.into_iter() {
                    {issue_row(state, spec, issue)}
                }
            }
        }
    }
}

/// A row of the issues, its ID in mono and its severity in the colour of its alert; a click opens the page of its project, the tree down
/// to it.
fn issue_row(state: State, spec: String, issue: CodeIssue) -> Element {
    let severity = issue.severity.map_or("", Severity::word);
    let (tone, owner) = (issue_tone(&issue), owner_of(&issue));
    let page = Page::Hub(issue.page.clone());
    let key = issue.file.clone();
    rsx! {
        tr {
            key: "{key}",
            onclick: move |_| {
                state.unfold_page(&page);
                state.open(page.clone());
            },
            td { class: "where", "{spec}" }
            td { class: "mono", "{issue.id}" }
            td { class: "q-severity {tone}", "{severity}" }
            td { "{issue.name}" }
            td { "{owner}" }
            td { "{issue.consequence}" }
            td { "{issue.fix}" }
        }
    }
}
