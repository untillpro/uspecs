//! The tabs of the editor, and the breadcrumbs under them: how they close, pin, and move.

use super::*;

/// Which tabs a menu of a tab closes around it: every other one, or those to its right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Around {
    Others,
    Right,
}

/// What closing around the tab `at` leaves, of the tabs whose pins `pinned` gives, `active` the active one: the positions of the tabs
/// kept, in order, the tabs pinned among them, and the position among them of the active tab when it stays; none when the tab `at` is
/// no tab, or nothing would close.
pub(super) fn closing(pinned: &[bool], active: usize, at: usize, around: Around) -> Option<(Vec<usize>, Option<usize>)> {
    let count = pinned.len();
    let closes = |position: usize| position != at && !pinned[position] && (around == Around::Others || position > at);
    if at >= count || !(0..count).any(closes) {
        return None;
    }
    let kept: Vec<usize> = (0..count).filter(|&position| !closes(position)).collect();
    let stays = kept.iter().position(|&position| position == active);
    Some((kept, stays))
}

/// Pins the tab `at`, or unpins it: pinned, it is no preview, and goes after the tabs pinned; unpinned, first after them, so that the
/// tabs pinned stay together at the left.
pub(super) fn pin_tab(tabs: &mut Vec<state::EditorTab>, at: usize, pinned: bool) {
    if tabs.get(at).is_none_or(|tab| tab.pinned == pinned) {
        return;
    }
    let mut tab = tabs.remove(at);
    tab.pinned = pinned;
    tab.preview &= !pinned;
    let end = tabs.iter().take_while(|tab| tab.pinned).count();
    tabs.insert(end, tab);
}

/// Moves the tab `from` to the place of the tab `to`: before it when it moves left, after it when it moves right; pinned when the tab
/// `to` is, as a tab dropped among the tabs pinned is pinned, and unpinned among the others, so that the tabs pinned stay together.
pub(super) fn move_tab(tabs: &mut Vec<state::EditorTab>, from: usize, to: usize) {
    if from == to || from >= tabs.len() || to >= tabs.len() {
        return;
    }
    let pinned = tabs[to].pinned;
    let mut tab = tabs.remove(from);
    tab.pinned = pinned;
    tab.preview &= !pinned;
    tabs.insert(to, tab);
}

/// The tabs of the editor, one strip for every product, with the breadcrumbs of the page of the active tab under them.
#[component]
pub(super) fn EditorTabs() -> Element {
    let state = use_context::<State>();
    let Some(hub) = (*state.hub.read()).clone() else {
        return rsx! {};
    };
    let tabs = state.tabs.read().clone();
    let active = *state.active.read();
    let closable = tabs.len() > 1;
    let shown: Vec<Element> = tabs.iter().enumerate().map(|(at, tab)| tab_view(&hub, state, at, tab, at == active, closable)).collect();
    let page = state.page.read().clone();
    rsx! {
        div { class: "sh-tabs", role: "tablist", {shown.into_iter()} }
        {crumbs(&hub, state, &page)}
    }
}

/// What a tab names: the mark of its page, its label, and its title, which names its product too.
pub(super) fn tab_label(hub: &Hub, page: &Page) -> (Element, String, String) {
    if let Page::Hub(key) = page {
        return hub_label(hub, key);
    }
    let Some(model) = shown_product(hub, page) else {
        return (rsx! {}, "No product".to_string(), format!("{} has no product", hub_name(hub)));
    };
    let product = product_title(model);
    match page {
        Page::Product(_) => (rsx! { span { class: "sh-kind product", title: "Product", "PRD" } }, product.clone(), format!("{product}, its Product page")),
        Page::Hub(_) => (rsx! {}, String::new(), String::new()),
        Page::Item(key) => match hub.item(key) {
            Some((model, index)) => {
                let item = &model.items[index];
                let label = match &item.name {
                    Some(name) if *name != item.qid => format!("{} {name}", item.qid),
                    _ => item.qid.clone(),
                };
                (kind_tile(model, index, false), label.clone(), format!("{label}, of {product}"))
            }
            None => (rsx! {}, hub::split(key).1.to_string(), String::new()),
        },
        Page::Collection(key) if hub::split(key).1 == GLOSSARY => (glossary_tile(), "Glossary".to_string(), format!("Glossary, of {product}")),
        Page::Collection(key) => {
            let path = folder_shown(model, hub::split(key).1);
            let groups = groups(model);
            let group = find_group(&groups, path);
            let title = group.map_or_else(|| path.to_string(), |group| group.title.clone());
            let mark = match group.and_then(|group| group.feature) {
                Some(_) => feature_tile(),
                None => rsx! { span { class: "fi product", {icon(folder_icon(path))} } },
            };
            (mark, title.clone(), format!("{title}, of {product}"))
        }
    }
}

/// A tab: a click shows its page, a double click makes a preview tab a regular tab, and its ×, or a middle click, closes it, but the
/// last tab, which has no ×.
pub(super) fn tab_view(hub: &Hub, state: State, at: usize, tab: &state::EditorTab, on: bool, closable: bool) -> Element {
    let (mark, label, title) = tab_label(hub, &tab.page);
    let controls = consume_context::<Controls>();
    let pointed = tab.page.clone();
    let pinned = tab.pinned;
    // A tab dragged is dimmed, and the tab it is over shows the edge it would go to: its left, from its right, or its right
    let mut dragging = controls.tab_drag;
    let drag = match *dragging.read() {
        Some((from, _)) if from == at => " dragged",
        Some((from, Some(over))) if over == at && from > at => " drop-before",
        Some((from, Some(over))) if over == at && from < at => " drop-after",
        _ => "",
    };
    let state_class = match (on, tab.preview) {
        (true, true) => "sh-tab on preview",
        (true, false) => "sh-tab on",
        (false, true) => "sh-tab preview",
        (false, false) => "sh-tab",
    };
    let class = format!("{state_class}{}{drag}", if pinned { " pinned" } else { "" });
    let page = tab.page.clone();
    rsx! {
        div {
            key: "{at}",
            class: "{class}",
            role: "tab",
            "aria-selected": "{on}",
            title: "{title}",
            onclick: move |_| state.open_as(page.clone(), 0.0, Opening::Show),
            ondoubleclick: move |_| state.keep(at),
            // A right click opens its menu: Close, Close Others, and Close to the Right
            oncontextmenu: move |event| {
                event.prevent_default();
                event.stop_propagation();
                let point = event.client_coordinates();
                open_context(controls, point.x, point.y, pointed.clone(), MenuOn::Tab(at));
            },
            // A middle click closes it, but a tab pinned, as in VS Code, with no scrolling of the page that a middle button starts; the
            // primary button presses it to drag it
            onmousedown: move |event| match event.trigger_button() {
                Some(MouseButton::Auxiliary) => event.prevent_default(),
                Some(MouseButton::Primary) => dragging.set(Some((at, None))),
                _ => {}
            },
            // A tab pressed and taken over another goes there once it is let go of
            onmouseenter: move |event| {
                let Some((from, _)) = *dragging.peek() else { return };
                if event.held_buttons().contains(MouseButton::Primary) {
                    dragging.set(Some((from, (from != at).then_some(at))));
                } else {
                    dragging.set(None);
                }
            },
            onmouseup: move |event| {
                let dragged = *dragging.peek();
                if let Some((from, Some(over))) = dragged {
                    dragging.set(None);
                    state.move_tab(from, over);
                    return;
                }
                if closable && !pinned && event.trigger_button() == Some(MouseButton::Auxiliary) {
                    event.stop_propagation();
                    state.close_tab(at);
                }
            },
            {mark}
            span { class: "lbl", "{label}" }
            // A tab pinned has its pin where the × is, which unpins it
            if pinned {
                span {
                    class: "x pin",
                    role: "button",
                    title: "Unpin",
                    onclick: move |event| {
                        event.stop_propagation();
                        state.set_pinned(at, false);
                    },
                    {icon("pin")}
                }
            } else if closable {
                span {
                    class: "x",
                    role: "button",
                    title: "Close",
                    onclick: move |event| {
                        event.stop_propagation();
                        state.close_tab(at);
                    },
                    {icon("close")}
                }
            }
        }
    }
}

/// The breadcrumbs of a page: its product, then the folders, the groups, the Context, and the Feature down to it, then its item, the
/// part of an item after the item; each opens its page, as a link does.
pub(super) fn crumbs(hub: &Hub, state: State, page: &Page) -> Element {
    if let Page::Hub(key) = page {
        return hub_crumbs(hub, state, key);
    }
    // An origin of the Library, which is of no product, though it opens as an item of one
    if let Page::Item(key) = page
        && let Some(id) = hub::split(key).1.strip_prefix("library/")
    {
        return hub_crumbs(hub, state, &format!("library/origins/{id}"));
    }
    let Some(model) = shown_product(hub, page) else {
        return rsx! {};
    };
    let name = name_of(model);
    let mut parts: Vec<(String, Page)> = vec![(product_title(model), Page::Product(name.clone()))];
    let (path, items) = match page {
        Page::Product(_) => (String::new(), Vec::new()),
        Page::Item(key) => match hub.item(key) {
            Some((model, index)) => {
                let top = model.top(index);
                let items = if top == index { vec![index] } else { vec![top, index] };
                (tree_place(model, top), items)
            }
            None => (String::new(), Vec::new()),
        },
        Page::Collection(key) => (hub::split(key).1.to_string(), Vec::new()),
        Page::Hub(_) => (String::new(), Vec::new()),
    };
    let groups = groups(model);
    let mut prefix = String::new();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(part);
        if let Some(group) = find_group(&groups, &prefix) {
            let target = group.head.map_or_else(|| collection_page_of(model, &prefix), |head| page_of(model, head));
            parts.push((group.title.clone(), target));
        }
    }
    if path == GLOSSARY {
        parts.push(("Glossary".to_string(), page.clone()));
    }
    for index in items {
        let item = &model.items[index];
        let label = if item.label.is_empty() || index == model.top(index) { item.qid.clone() } else { item.label.clone() };
        parts.push((label, page_of(model, index)));
    }
    let last = parts.len() - 1;
    rsx! {
        div { class: "sh-crumbs",
            for (at, (label, target)) in parts.into_iter().enumerate() {
                if at > 0 { span { class: "sep", {icon("twisty")} } }
                if at == last {
                    span { class: "cur", "{label}" }
                } else {
                    a { class: "crumb", onclick: move |event| state.click(&event, target.clone()), "{label}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_around() {
        let none = [false; 5];
        // Five tabs, the third active: Close Others from the fifth closes the active one too, and the fifth shows
        assert_eq!(closing(&none, 2, 4, Around::Others), Some((vec![4], None)));
        // From the third itself, it stays active, alone
        assert_eq!(closing(&none, 2, 2, Around::Others), Some((vec![2], Some(0))));
        // Close to the Right from the second: the third, the active one, goes, and the second shows
        assert_eq!(closing(&none, 2, 1, Around::Right), Some((vec![0, 1], None)));
        // From the fourth: the fifth goes, and the third stays active where it was
        assert_eq!(closing(&none, 2, 3, Around::Right), Some((vec![0, 1, 2, 3], Some(2))));
        // Close Others from the first, the fourth active: it moves to the front
        assert_eq!(closing(&none, 3, 0, Around::Others), Some((vec![0], None)));
        // Nothing to close: from the last tab to its right, a tab alone, or no such tab
        assert_eq!(closing(&none, 2, 4, Around::Right), None);
        assert_eq!(closing(&[false], 0, 0, Around::Others), None);
        assert_eq!(closing(&none[..3], 0, 3, Around::Others), None);
        // The tabs pinned stay: Close Others from the fourth keeps the first two, pinned, and the active second with them
        let two = [true, true, false, false, false];
        assert_eq!(closing(&two, 1, 3, Around::Others), Some((vec![0, 1, 3], Some(1))));
        // Nothing but pinned tabs besides it: nothing to close
        assert_eq!(closing(&[true, true, false], 2, 2, Around::Others), None);
    }

    #[test]
    fn pinned_and_moved() {
        let tab = |name: &str| state::EditorTab { page: Page::Item(format!("shop:{name}")), ..Default::default() };
        let order = |tabs: &[state::EditorTab]| tabs.iter().map(|tab| format!("{}{}", hub::split(match &tab.page {
            Page::Item(key) => key,
            _ => "",
        }).1, if tab.pinned { "*" } else { "" })).collect::<Vec<_>>().join(" ");
        let mut tabs: Vec<state::EditorTab> = ["A", "B", "C", "D"].iter().map(|name| tab(name)).collect();
        tabs[2].preview = true;
        // C pinned goes first, and is no preview; then A, after it
        pin_tab(&mut tabs, 2, true);
        assert_eq!(order(&tabs), "C* A B D");
        assert!(!tabs[0].preview);
        pin_tab(&mut tabs, 1, true);
        assert_eq!(order(&tabs), "C* A* B D");
        // C unpinned goes first after the tabs pinned
        pin_tab(&mut tabs, 0, false);
        assert_eq!(order(&tabs), "A* C B D");
        // D dropped on A is pinned, before it; A dropped on B is unpinned, after it
        move_tab(&mut tabs, 3, 0);
        assert_eq!(order(&tabs), "D* A* C B");
        move_tab(&mut tabs, 1, 3);
        assert_eq!(order(&tabs), "D* C B A");
        // Among the others, moved left before the tab dropped on, and right after it
        move_tab(&mut tabs, 3, 1);
        assert_eq!(order(&tabs), "D* A C B");
        move_tab(&mut tabs, 1, 2);
        assert_eq!(order(&tabs), "D* C A B");
    }
}
