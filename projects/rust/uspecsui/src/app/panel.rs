//! The panel under the page: the open questions, the format errors, the code issues, and Output, the log.

use super::*;

mod issues;
mod output;
mod problems;
mod questions;

use output::OutputPanel;
use issues::issues_panel;
pub(super) use problems::*;
pub(super) use questions::*;

/// The panel under the page, the tree keeping the whole height, open on its tab: the open questions, the format errors, or the code issues.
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
    // Those of the hub whole, whatever the tree shows: the filter of the panel narrows it alone
    let content = match tab {
        Tab::Todo => todo_panel(&hub, state, controls),
        Tab::Problems => problems_panel(&hub, state),
        Tab::Issues => issues_panel(&hub, state),
        Tab::Output => rsx! {},
    };
    rsx! {
        SashHandle { sash: Sash::Panel }
        div { class: "panel", {content} }
    }
}

/// Whether a line of a specification, named `spec` as the line starts, matches the filter of the panel, in lower case: a filter
/// `shop › BR-11` names the specification before `›`, and the rest is a text of the line; a filter with no `›` is a text of the line whole.
pub(super) fn spec_matches(spec: &str, line: &str, filter: &str) -> bool {
    let line = line.to_lowercase();
    match filter.split_once('›') {
        Some((named, rest)) => (named.trim().is_empty() || named.trim() == spec.to_lowercase()) && line.contains(rest.trim()),
        None => format!("{} › {line}", spec.to_lowercase()).contains(filter.trim()),
    }
}

/// The number of an ID of a series, `Q-12` or `I-4` 12 or 4, so that `Q-2` comes before `Q-10`; none, after every number.
pub(super) fn id_number(id: &str) -> u32 {
    id.rsplit('-').next().and_then(|number| number.parse().ok()).unwrap_or(u32::MAX)
}

/// The place of each specification of the lines of a tab in the order of the tree, as the lines come in it, by its name as they show it.
pub(super) fn spec_order<'a>(specs: impl Iterator<Item = &'a str>) -> std::collections::HashMap<String, usize> {
    let mut order = std::collections::HashMap::new();
    for spec in specs {
        let next = order.len();
        order.entry(spec.to_string()).or_insert(next);
    }
    order
}

/// What the lines of the problems of `hub.yml` and of its paths start with.
const HUB_YML: &str = "hub.yml";

/// What the lines of the Library itself start with, those of no rule set.
const LIBRARY: &str = "Library";

/// What the lines of a specification of the hub start with in the panel, before `›`, which a click on its count writes into the filter: the
/// name of a product, a deliverable, or a project, with its kind before it when another one, or the Library, has the same name.
pub(super) fn spec_name(hub: &Hub, kind: &str, name: &str) -> String {
    let mut names: Vec<String> = hub.products.iter().map(|model| name_of(model)).collect();
    if let Some(workspace) = &hub.workspace {
        names.extend(workspace.deliverables.iter().map(|doc| ws::doc_name(doc).to_string()));
        names.extend(workspace.projects.iter().map(|project| project.name.clone()));
        names.extend(workspace.library.iter().map(|_| LIBRARY.to_string()));
    }
    if names.iter().filter(|other| other.eq_ignore_ascii_case(name)).count() > 1 { format!("{kind} {name}") } else { name.to_string() }
}

/// What a line of a mark or a problem of the specifications hub starts with: `hub.yml`, a rule set by its path, anything else by its name.
pub(super) fn of_spec(hub: &Hub, spec: &ws::Spec) -> String {
    match spec {
        ws::Spec::Hub => HUB_YML.to_string(),
        ws::Spec::Library => LIBRARY.to_string(),
        ws::Spec::RuleSet(path) => path.clone(),
        ws::Spec::Deliverable(name) => spec_name(hub, "deliverable", name),
        ws::Spec::Project(name) => spec_name(hub, "project", name),
    }
}

/// The page of a mark or a problem of the specifications hub, by its key: an origin of the Library opens as an item of the product whose
/// model holds it, `taker`.
fn page_of_mark(page: &str, taker: Option<&str>) -> Page {
    match (page.strip_prefix("library/origins/"), taker) {
        (Some(id), Some(product)) => Page::Item(format!("{product}:library/{id}")),
        _ => Page::Hub(page.to_string()),
    }
}

/// The counts of rows of the tree, by the keys of their pages, each with what the lines of the panel that it counts start with.
pub(super) type Counts = BTreeMap<String, (usize, String)>;

/// How many of the marks or the problems of the specifications hub each rule set and each project has, as their rows in the tree show and
/// open them.
pub(super) fn spec_counts<'a>(hub: &Hub, specs: impl IntoIterator<Item = &'a ws::Spec>) -> Counts {
    let mut found = Counts::new();
    for spec in specs {
        let page = match spec {
            ws::Spec::RuleSet(path) => format!("library/{path}"),
            ws::Spec::Project(name) => format!("project/{name}"),
            _ => continue,
        };
        found.entry(page).or_insert_with(|| (0, of_spec(hub, spec))).0 += 1;
    }
    found
}

/// Opens the panel on a tab, its filter naming a specification, as its lines start, as a click on a count of a row of the tree does.
pub(super) fn show_in_panel(state: State, tab: Tab, spec: &str) {
    let filter = format!("{spec} › ");
    let text = match tab {
        Tab::Todo => state.todo_text,
        Tab::Issues => state.issue_text,
        _ => state.problem_text,
    };
    let (mut text, mut panel) = (text, state.panel);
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
}
