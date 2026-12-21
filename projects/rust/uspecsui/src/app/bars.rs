//! The header of the window, with Back and Forward, the name of the hub, the buttons of the panel, and the counts of the hub; and the activity bar at its left.

use super::*;

/// The keys of Back and Forward, as they are named, and as a keydown of the page is tested for them.
pub(super) struct HistoryKeys {
    pub(super) back: &'static str,
    pub(super) forward: &'static str,
    pub(super) back_test: &'static str,
    pub(super) forward_test: &'static str,
}

/// On macOS, ⌘[ and ⌘], as Safari and Chrome have them there, where Alt+Left moves the caret by a word; the key by where it is, so that
/// a layout that types another character there keeps it.
#[cfg(target_os = "macos")]
pub(super) const HISTORY_KEYS: HistoryKeys = HistoryKeys {
    back: "⌘[",
    forward: "⌘]",
    back_test: "event.metaKey && !event.altKey && !event.ctrlKey && event.code === 'BracketLeft'",
    forward_test: "event.metaKey && !event.altKey && !event.ctrlKey && event.code === 'BracketRight'",
};

/// Elsewhere, Alt+Left and Alt+Right, as Windows and its browsers have them.
#[cfg(not(target_os = "macos"))]
pub(super) const HISTORY_KEYS: HistoryKeys = HistoryKeys {
    back: "Alt+Left",
    forward: "Alt+Right",
    back_test: "event.altKey && event.key === 'ArrowLeft'",
    forward_test: "event.altKey && event.key === 'ArrowRight'",
};

/// How long the button Back or Forward is held before it shows the list of the history, as in Chrome.
pub(super) const HOLD: Duration = Duration::from_millis(500);

/// The button Back or Forward of the header: a click goes one step, and a hold, or a right click, shows the list of the history that
/// way, as in Chrome; its tip names its key and says so.
#[component]
pub(super) fn HistoryButton(direction: Direction) -> Element {
    let state = use_context::<State>();
    let controls = use_context::<Controls>();
    let empty = state.reach(direction).is_empty();
    let (name, key, way) = match direction {
        Direction::Back => ("Back", HISTORY_KEYS.back, "back"),
        Direction::Forward => ("Forward", HISTORY_KEYS.forward, "forward"),
    };
    // The press that a hold counts, by its number, which a press let go of, or left, ends; and whether the hold showed the list, so that
    // the click that ends the press does not step too
    let mut press = use_signal(|| 0u64);
    let mut held = use_signal(|| false);
    let show = move |left: f64| {
        controls.close_menus();
        let mut history = controls.history;
        history.set(Some((direction, left)));
    };
    let mut release = move || {
        let next = *press.peek() + 1;
        press.set(next);
    };
    rsx! {
        button {
            class: "sh-iconbtn",
            disabled: empty,
            title: "{name} ({key})\nClick to go {way}, hold to see history",
            onmousedown: move |event| {
                if event.trigger_button() != Some(MouseButton::Primary) {
                    return;
                }
                held.set(false);
                let token = *press.peek() + 1;
                press.set(token);
                let left = event.client_coordinates().x;
                spawn(async move {
                    tokio::time::sleep(HOLD).await;
                    if *press.peek() == token {
                        held.set(true);
                        show(left);
                    }
                });
            },
            onmouseup: move |_| release(),
            onmouseleave: move |_| release(),
            onclick: move |event| {
                if *held.peek() {
                    held.set(false);
                    event.stop_propagation();
                    return;
                }
                state.step(direction);
            },
            oncontextmenu: move |event| {
                event.prevent_default();
                event.stop_propagation();
                show(event.client_coordinates().x);
            },
            {icon(way)}
        }
    }
}

/// The list of the history, Back or Forward, under its button: the pages that way, the nearest first, each with its mark and its label,
/// as its tab names it, but those that are gone; a click goes there in one move.
#[component]
pub(super) fn HistoryMenu() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<Controls>();
    let Some((direction, left)) = *controls.history.read() else {
        return rsx! {};
    };
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! {};
    };
    let stack = match direction {
        Direction::Back => state.back,
        Direction::Forward => state.forward,
    };
    let stack = stack.read();
    let entries: Vec<Element> = state
        .reach(direction)
        .into_iter()
        .map(|steps| {
            let entry = &stack[stack.len() - steps];
            let (mark, label, title) = tab_label(&hub, &entry.page);
            // A page with no label of its own is named by its key
            let label = if label.is_empty() {
                let (Page::Product(key) | Page::Item(key) | Page::Collection(key) | Page::Hub(key)) = &entry.page;
                key.clone()
            } else {
                label
            };
            rsx! {
                button {
                    key: "{steps}",
                    title: "{title}",
                    onclick: move |_| {
                        controls.close_menus();
                        state.go(direction, steps);
                    },
                    {mark}
                    span { "{label}" }
                }
            }
        })
        .collect();
    rsx! {
        div {
            class: "actions history",
            style: "left: {left}px; top: var(--titlebar-h)",
            onclick: move |event| event.stop_propagation(),
            {entries.into_iter()}
        }
    }
}

/// The counts of the hub, at the right of the header: its products, with their items, and, in a specifications hub, its deliverables and
/// its projects, then its problems and its open questions, and what the last read of its products took.
fn totals(hub: &Hub, problems: usize, todos: usize) -> String {
    let counted = |count: usize, one: &str| if count == 1 { format!("1 {one}") } else { format!("{count} {one}s") };
    let mut parts = vec![counted(hub.products.len(), "product"), counted(hub.products.iter().map(|model| model.items.len()).sum(), "item")];
    if let Some(workspace) = &hub.workspace {
        parts.push(counted(workspace.deliverables.len(), "deliverable"));
        parts.push(counted(workspace.projects.len(), "project"));
    }
    parts.push(counted(problems, "format error"));
    parts.push(format!("{todos} open {}", if todos == 1 { "question" } else { "questions" }));
    let (files, parsed): (usize, usize) = hub.products.iter().fold((0, 0), |(files, parsed), model| (files + model.stats.files, parsed + model.stats.parsed));
    let millis = hub.products.iter().map(|model| model.stats.millis).fold(0.0, |sum, millis| sum + millis);
    parts.push(format!("{}, {parsed} read in {millis:.0} ms", counted(files, "file")));
    parts.join(" · ")
}

#[component]
pub(super) fn Header() -> Element {
    let state = use_context::<State>();
    let hub = (*state.hub.read()).clone();
    // The hub names the header, whatever page is open, and every count is of the hub whole, as the panel lists it
    let name = hub.as_ref().map(|hub| hub_name(hub)).unwrap_or_default();
    let (todos, problems) = hub.as_ref().map_or((0, 0), |hub| (hub_todos(hub), hub_problems(hub)));
    let summary = hub.as_ref().map_or_else(|| "Reading...".to_string(), |hub| totals(hub, problems, todos));
    let mut panel = state.panel;
    let open = *panel.read();
    let todo_class = if open == Some(Tab::Todo) { "sh-btn sm on" } else { "sh-btn sm" };
    let problems_class = if open == Some(Tab::Problems) { "sh-btn sm on" } else { "sh-btn sm" };
    let todo_count = if todos > 0 { "sh-count warning" } else { "sh-count" };
    let problem_count = if problems > 0 { "sh-count danger" } else { "sh-count" };
    let issues = hub.as_ref().and_then(|hub| hub.workspace.as_ref()).map_or(0, |workspace| workspace.issues.len());
    let issue_count = if issues > 0 { "sh-count warning" } else { "sh-count" };
    rsx! {
        header {
            HistoryButton { direction: Direction::Back }
            HistoryButton { direction: Direction::Forward }
            span { class: "product", title: "The hub: the folder of its repository", "{name}" }
            button {
                class: "{todo_class}",
                title: "The open questions, but the decisions, in the panel at the bottom",
                onclick: move |_| {
                    let current = *panel.peek();
                    panel.set(if current == Some(Tab::Todo) { None } else { Some(Tab::Todo) });
                },
                "Open questions"
                span { class: "{todo_count}", "{todos}" }
            }
            button {
                class: "{problems_class}",
                title: "The format errors, what uspecs.py reports wrong in the files, in the panel at the bottom",
                onclick: move |_| {
                    let current = *panel.peek();
                    panel.set(if current == Some(Tab::Problems) { None } else { Some(Tab::Problems) });
                },
                "Format errors"
                span { class: "{problem_count}", "{problems}" }
            }
            button {
                class: if open == Some(Tab::Issues) { "sh-btn sm on" } else { "sh-btn sm" },
                title: "The code issues, the known problems of the code of the projects, in the panel at the bottom",
                onclick: move |_| {
                    let current = *panel.peek();
                    panel.set(if current == Some(Tab::Issues) { None } else { Some(Tab::Issues) });
                },
                "Code issues"
                span { class: "{issue_count}", "{issues}" }
            }
            button {
                class: if open == Some(Tab::Output) { "sh-btn sm on" } else { "sh-btn sm" },
                title: "The log of uspecsui, in the panel at the bottom",
                onclick: move |_| {
                    let current = *panel.peek();
                    panel.set(if current == Some(Tab::Output) { None } else { Some(Tab::Output) });
                },
                "Output"
            }
            span { class: "summary", "{summary}" }
        }
    }
}

/// The Activity Bar, as VS Code's: Specifications Hub at its top, a click on which hides and shows the side bar, and the gear at its bottom,
/// which opens the Manage menu.
#[component]
pub(super) fn ActivityBar() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<Controls>();
    let hidden = state.layout.read().sidebar_hidden;
    let mut layout = state.layout;
    let mut manage = controls.manage;
    let open = *manage.read();
    rsx! {
        nav { class: "sh-activity",
            div {
                class: if hidden { "act" } else { "act on" },
                role: "button",
                title: if hidden { "Specifications Hub: show the side bar" } else { "Specifications Hub: hide the side bar" },
                onclick: move |_| {
                    let hidden = layout.peek().sidebar_hidden;
                    layout.write().sidebar_hidden = !hidden;
                },
                {large_icon("spec-hub")}
            }
            div { class: "spacer" }
            div {
                class: if open { "act open" } else { "act" },
                role: "button",
                title: "Manage",
                onclick: move |event| {
                    event.stop_propagation();
                    let was = *manage.peek();
                    controls.close_menus();
                    manage.set(!was);
                },
                {large_icon("gear")}
            }
        }
    }
}
