//! The header of the window, with Back and Forward, the product shown, and the buttons of the panel; and the activity bar at its left.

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
    let stack = match direction {
        Direction::Back => state.back,
        Direction::Forward => state.forward,
    };
    let empty = stack.read().is_empty();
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
                state.go(direction, 1);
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
/// as its tab names it; a click goes there in one move.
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
    let entries: Vec<Element> = stack
        .read()
        .iter()
        .rev()
        .enumerate()
        .map(|(at, entry)| {
            let (mark, label, title) = tab_label(&hub, &entry.page);
            // A page whose product went is named by its key
            let label = if label.is_empty() {
                let (Page::Product(key) | Page::Item(key) | Page::Collection(key) | Page::Hub(key)) = &entry.page;
                key.clone()
            } else {
                label
            };
            rsx! {
                button {
                    key: "{at}",
                    title: "{title}",
                    onclick: move |_| {
                        controls.close_menus();
                        state.go(direction, at + 1);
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

#[component]
pub(super) fn Header() -> Element {
    let state = use_context::<State>();
    let hub = (*state.hub.read()).clone();
    // The product shown names the header, and its title opens its Product page; the counts are its own
    let page = state.page.read().clone();
    let shown = hub.as_ref().and_then(|hub| shown_product(hub, &page));
    let title = shown.and_then(|model| model.product.as_ref()).map_or("uspecsui".to_string(), |product| product.title.clone());
    let product = shown.map(|model| name_of(model)).unwrap_or_default();
    let summary = match shown {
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
    // The counts of the panel are of the hub whole, as the panel lists every product
    let (todos, problems) = hub.as_ref().map_or((0, 0), |hub| {
        (hub.products.iter().map(|model| model.todo_count()).sum(), hub.products.iter().map(|model| model.problems.len()).sum())
    });
    let mut panel = state.panel;
    let open = *panel.read();
    let todo_class = if open == Some(Tab::Todo) { "sh-btn sm on" } else { "sh-btn sm" };
    let problems_class = if open == Some(Tab::Problems) { "sh-btn sm on" } else { "sh-btn sm" };
    let todo_count = if todos > 0 { "sh-count warning" } else { "sh-count" };
    let problem_count = if problems > 0 { "sh-count danger" } else { "sh-count" };
    rsx! {
        header {
            HistoryButton { direction: Direction::Back }
            HistoryButton { direction: Direction::Forward }
            a { class: "product", title: "The product of the page open", onclick: move |event| state.click(&event, Page::Product(product.clone())), "{title}" }
            button {
                class: "{todo_class}",
                title: "The open questions, the // TODO marks, in the panel at the bottom",
                onclick: move |_| {
                    let current = *panel.peek();
                    panel.set(if current == Some(Tab::Todo) { None } else { Some(Tab::Todo) });
                },
                "Open questions"
                span { class: "{todo_count}", "{todos}" }
            }
            button {
                class: "{problems_class}",
                title: "The problems in the files, in the panel at the bottom",
                onclick: move |_| {
                    let current = *panel.peek();
                    panel.set(if current == Some(Tab::Problems) { None } else { Some(Tab::Problems) });
                },
                "Problems"
                span { class: "{problem_count}", "{problems}" }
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
