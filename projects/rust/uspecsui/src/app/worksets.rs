//! The worksets of the tree: their bar, their menu, the menu of a right click on one, and the dialog of a new one or of a rename.

use super::*;

/// What the worksets of the tree have open: the menu Worksets, the menu of a right click on a workset, and the dialog of `+` and of
/// Rename; and the workset dragged, with where it would go.
#[derive(Clone, Copy)]
pub(super) struct WorksetControls {
    /// The menu Worksets, open at a point of the window.
    pub(super) menu: Signal<Option<(f64, f64)>>,
    /// The menu of a right click: the workset, and the point of the window clicked.
    pub(super) actions: Signal<Option<(At, f64, f64)>>,
    pub(super) dialog: Signal<Option<Dialog>>,
    /// The workset pressed, which a drag moves; it shows as dragged only once over another place.
    pub(super) dragged: Signal<Option<(Place, usize)>>,
    /// Where the workset dragged would go: before a workset, or at the end of a place.
    pub(super) over: Signal<Option<(Place, Option<usize>)>>,
    /// The Manage menu of the gear, open, and its submenu Themes, open.
    pub(super) manage: Signal<bool>,
    pub(super) themes: Signal<bool>,
    /// The menu of the switch of the product shown, open at a point of the window.
    pub(super) products: Signal<Option<(f64, f64)>>,
    /// The list of the history, Back or Forward, open under its button, at the left of the button.
    pub(super) history: Signal<Option<(Direction, f64)>>,
    /// The menu of a right click, on the page or on a row of the tree, and its submenu Open on Remote (Web), open.
    pub(super) context: Signal<Option<ContextMenu>>,
    pub(super) remote: Signal<bool>,
    /// The palette of Open on Remote From…, open.
    pub(super) picker: Signal<Option<Picker>>,
    /// The tab pressed, which a drag moves, and the tab it is over, by their positions.
    pub(super) tab_drag: Signal<Option<(usize, Option<usize>)>>,
}

/// A workset, by where it is: its place, and its position there.
pub(super) type At = (Place, usize);

/// The dialog of a workset: a new one, made of the starred items, or one renamed, with its name and its location as typed.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Dialog {
    pub(super) editing: Option<(Place, usize)>,
    pub(super) name: String,
    pub(super) place: Place,
}

impl WorksetControls {
    pub(super) fn close_menus(mut self) {
        if self.menu.peek().is_some() {
            self.menu.set(None);
        }
        if self.actions.peek().is_some() {
            self.actions.set(None);
        }
        if *self.manage.peek() {
            self.manage.set(false);
        }
        if *self.themes.peek() {
            self.themes.set(false);
        }
        if self.products.peek().is_some() {
            self.products.set(None);
        }
        if self.history.peek().is_some() {
            self.history.set(None);
        }
        if self.context.peek().is_some() {
            self.context.set(None);
        }
        if *self.remote.peek() {
            self.remote.set(false);
        }
    }

    pub(super) fn open_dialog(mut self, dialog: Dialog) {
        self.close_menus();
        self.dialog.set(Some(dialog));
        // The name ready to type, all of it selected
        let _ = document::eval("setTimeout(() => { const name = document.getElementById('workset-name'); name?.focus(); name?.select(); }, 30);");
    }

    pub(super) fn end_drag(mut self) {
        if self.tab_drag.peek().is_some() {
            self.tab_drag.set(None);
        }
        if self.dragged.peek().is_some() {
            self.dragged.set(None);
        }
        if self.over.peek().is_some() {
            self.over.set(None);
        }
    }

    /// Marks where the workset dragged would go, while one is dragged.
    pub(super) fn hover(mut self, place: Place, before: Option<usize>) {
        if self.dragged.peek().is_some() && *self.over.peek() != Some((place, before)) {
            self.over.set(Some((place, before)));
        }
    }

    /// Drops the workset dragged before a workset, or at the end of a place; dropped on itself, it stays, and the click shows it.
    pub(super) fn drop_at(self, state: State, place: Place, before: Option<usize>) {
        if let Some(from) = *self.dragged.peek()
            && Some(from) != before.map(|at| (place, at))
        {
            let mut worksets = state.worksets;
            worksets.write().move_to(from, place, before);
        }
        self.end_drag();
    }
}

/// Shows a workset, its items and groups, or, with none, the whole tree; showing one turns Starred only off, since the stars that made
/// it left Starred.
pub(super) fn show(state: State, name: Option<String>) {
    if name.is_some() {
        let mut only = state.starred_only;
        only.set(false);
    }
    let mut worksets = state.worksets;
    worksets.write().shown = name;
}

/// What the page open puts into a workset: an item, by its key, or a group of the tree, by its key, which shows whole: a folder, a group
/// of its items, a Feature, or a Context; whether it is a group, its key, and its label, what is its own in its product; none for a
/// Product page.
pub(super) fn open_entry(hub: &Hub, page: &Page) -> Option<(bool, String, String)> {
    match page {
        Page::Item(key) => match hub.item(key) {
            Some((model, index)) if model.items[index].kind == Kind::Context => {
                Some((true, format!("{}:contexts/{}", name_of(model), model.items[index].id), model.items[index].qid.clone()))
            }
            Some((model, index)) => Some((false, key.clone(), model.items[index].qid.clone())),
            None => None,
        },
        Page::Collection(key) => Some((true, key.clone(), hub::split(key).1.to_string())),
        Page::Product(_) => None,
    }
}

/// The worksets on the bar of the tree, after L1, L2, and Starred only, the one shown marked; then the menu Worksets, with the number
/// of its worksets, and `+`.
#[component]
pub(super) fn WorksetBar() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let sets = state.worksets.read().clone();
    let shown = sets.shown.clone();
    let over = *controls.over.read();
    let menu_at = *controls.menu.read();
    let is_shown = |set: &state::Workset| shown.as_deref() == Some(set.name.as_str());
    let bar: Vec<Element> = sets.bar.iter().enumerate().map(|(at, set)| workset_button(state, controls, (Place::Bar, at), set, is_shown(set), over)).collect();
    let menu: Vec<Element> = sets.menu.iter().enumerate().map(|(at, set)| workset_button(state, controls, (Place::Menu, at), set, is_shown(set), over)).collect();
    let bar_end = if over == Some((Place::Bar, None)) { "separator drop over" } else { "separator drop" };
    let menu_end = if over == Some((Place::Menu, None)) { "view-item end over" } else { "view-item end" };
    // The workset shown from the menu names the menu's button, so that it is plain which one is shown
    let in_menu = sets.menu.iter().find(|set| is_shown(set)).map(|set| set.name.clone());
    let menu_class = if menu_at.is_some() || over == Some((Place::Menu, None)) || in_menu.is_some() { "toggle level on" } else { "toggle level" };
    let menu_count = sets.menu.len();
    let held = if menu_count == 1 { "1 workset".to_string() } else { format!("{menu_count} worksets") };
    let menu_title = match &in_menu {
        Some(name) => format!("{name} is shown; the menu holds {held}; drop a workset here to move it into the menu"),
        None => "The other worksets; drop a workset here to move it into the menu".to_string(),
    };
    let empty = sets.menu.is_empty();
    let mut menu_signal = controls.menu;
    // The menu opens under its button
    let below = |event: &MouseEvent| {
        let (client, inside) = (event.client_coordinates(), event.element_coordinates());
        (client.x - inside.x, client.y - inside.y + 24.0)
    };
    rsx! {
        if !sets.bar.is_empty() { span { class: "separator", "|" } }
        {bar.into_iter()}
        span {
            class: "{bar_end}",
            title: "Drop a workset here to put it at the end of the bar",
            onmouseenter: move |_| controls.hover(Place::Bar, None),
            onmouseup: move |event| {
                if controls.dragged.peek().is_some() {
                    event.stop_propagation();
                    controls.drop_at(state, Place::Bar, None);
                }
            },
            "|"
        }
        button {
            class: "{menu_class}",
            title: "{menu_title}",
            onclick: move |event| {
                event.stop_propagation();
                let open = menu_signal.peek().is_some();
                controls.close_menus();
                if !open {
                    menu_signal.set(Some(below(&event)));
                }
            },
            // Dragged over, the menu opens, so that the workset can go at its place in it
            onmouseenter: move |event| {
                if controls.dragged.peek().is_some() {
                    controls.hover(Place::Menu, None);
                    if menu_signal.peek().is_none() {
                        menu_signal.set(Some(below(&event)));
                    }
                }
            },
            onmouseup: move |event| {
                if controls.dragged.peek().is_some() {
                    event.stop_propagation();
                    controls.drop_at(state, Place::Menu, None);
                }
            },
            if let Some(name) = in_menu {
                "{name} ▾"
            } else {
                "Worksets "
                span { class: "sh-count", "{menu_count}" }
                " ▾"
            }
        }
        button {
            class: "toggle level",
            title: "A new workset, of the items starred",
            onclick: move |event| {
                event.stop_propagation();
                controls.open_dialog(Dialog { editing: None, name: String::new(), place: Place::Bar });
            },
            "+"
        }
        if let Some((x, y)) = menu_at {
            div {
                class: "views-menu",
                style: "left: {x}px; top: {y}px",
                onclick: move |event| event.stop_propagation(),
                {menu.into_iter()}
                div {
                    class: "{menu_end}",
                    onmouseenter: move |_| controls.hover(Place::Menu, None),
                    onmouseup: move |event| {
                        if controls.dragged.peek().is_some() {
                            event.stop_propagation();
                            controls.drop_at(state, Place::Menu, None);
                        }
                    },
                    if empty { "No worksets here: drag one here, or make one of the items starred with +" }
                }
            }
        }
    }
}

/// A workset on the bar, or in the menu: a click shows it, and a click on the one shown shows the whole tree again; pressing drags
/// it, and a right click opens its menu.
pub(super) fn workset_button(state: State, controls: WorksetControls, at: (Place, usize), set: &state::Workset, shown: bool, over: Option<(Place, Option<usize>)>) -> Element {
    let name = set.name.clone();
    let chosen = set.name.clone();
    let dragged = *controls.dragged.peek() == Some(at);
    let mut class = String::from(if at.0 == Place::Bar { "toggle level view" } else { "view-item" });
    if shown {
        class.push_str(" on");
    }
    if over == Some((at.0, Some(at.1))) && !dragged {
        class.push_str(" over");
    }
    let title = if shown { "Shown: a click shows the whole tree; drag to move it; right click to add the item open, and more" } else { "A click shows its items; drag to move it; right click to add the item open, and more" };
    rsx! {
        button {
            key: "{name}",
            class: "{class}",
            title: "{title}",
            onmousedown: move |event| {
                if event.trigger_button() == Some(MouseButton::Primary) {
                    // No text is selected as it is dragged
                    event.prevent_default();
                    let mut dragged = controls.dragged;
                    dragged.set(Some(at));
                }
            },
            onmouseenter: move |_| controls.hover(at.0, Some(at.1)),
            onmouseup: move |event| {
                if controls.dragged.peek().is_some() {
                    event.stop_propagation();
                    controls.drop_at(state, at.0, Some(at.1));
                }
            },
            onclick: move |_| {
                show(state, if shown { None } else { Some(chosen.clone()) });
                controls.close_menus();
            },
            oncontextmenu: move |event| {
                event.prevent_default();
                event.stop_propagation();
                let point = event.client_coordinates();
                let mut actions = controls.actions;
                actions.set(Some((at, point.x, point.y)));
            },
            "{name}"
        }
    }
}

/// The menu of a right click on a workset: Add or Remove the item open, then Rename, Move, and Delete; deleting it removes its list,
/// never the items.
#[component]
pub(super) fn WorksetActions() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let Some((at, x, y)) = *controls.actions.read() else {
        return rsx! {};
    };
    let other = if at.0 == Place::Bar { Place::Menu } else { Place::Bar };
    let move_label = if other == Place::Menu { "Move to the menu" } else { "Move to the bar" };
    let mut worksets = state.worksets;
    // The item open, or its folder, group, Feature, or Context, and whether the workset holds it
    let entry = (*state.hub.read()).clone().and_then(|hub| open_entry(&hub, &state.page.read()));
    let held = entry.as_ref().is_some_and(|(group, key, _)| {
        worksets.read().get(at).is_some_and(|set| if *group { set.groups.contains(key) } else { set.items.contains(key) })
    });
    rsx! {
        div {
            class: "actions",
            style: "left: {x}px; top: {y}px",
            onclick: move |event| event.stop_propagation(),
            if let Some((group, key, label)) = entry {
                button {
                    onclick: move |_| {
                        if let Some(set) = worksets.write().get_mut(at) {
                            let list = if group { &mut set.groups } else { &mut set.items };
                            if held {
                                list.retain(|other| *other != key);
                            } else {
                                list.push(key.clone());
                            }
                        }
                        controls.close_menus();
                    },
                    if held { "Remove {label}" } else { "Add {label}" }
                }
            }
            button {
                onclick: move |_| {
                    let name = worksets.peek().get(at).map(|set| set.name.clone());
                    if let Some(name) = name {
                        controls.open_dialog(Dialog { editing: Some(at), name, place: at.0 });
                    }
                },
                "Rename"
            }
            button {
                onclick: move |_| {
                    worksets.write().move_to(at, other, None);
                    controls.close_menus();
                },
                "{move_label}"
            }
            button {
                class: "delete",
                onclick: move |_| {
                    let mut sets = worksets.write();
                    let shown = sets.get(at).is_some_and(|set| sets.shown.as_deref() == Some(set.name.as_str()));
                    sets.remove(at);
                    if shown {
                        sets.shown = None;
                    }
                    drop(sets);
                    controls.close_menus();
                },
                "Delete"
            }
        }
    }
}

/// The dialog of `+`, and of Rename: the name of the workset and its location; a new one takes the items starred, and says how many;
/// a name that another workset has says so, and replaces it.
#[component]
pub(super) fn WorksetDialog() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<WorksetControls>();
    let Some(dialog) = controls.dialog.read().clone() else {
        return rsx! {};
    };
    let name = dialog.name.trim().to_string();
    let taken = state.worksets.read().find(&name).is_some_and(|at| Some(at) != dialog.editing);
    let title = if dialog.editing.is_some() { "Rename workset" } else { "New workset" };
    let save_label = if taken { "Replace" } else { "Save" };
    let place = dialog.place;
    let starred = state.stars.read().len() + state.star_groups.read().len();
    let takes = match starred {
        0 => "Nothing is starred: it starts empty, and the right click on its chip adds the item open".to_string(),
        1 => "It takes the one row starred, which leaves Starred".to_string(),
        count => format!("It takes the {count} rows starred, which leave Starred"),
    };
    let mut typed = controls.dialog;
    rsx! {
        div { class: "overlay",
            div { class: "dialog",
                h3 { "{title}" }
                label { class: "field",
                    span { class: "field-label", "Name" }
                    input {
                        id: "workset-name",
                        r#type: "text",
                        value: "{dialog.name}",
                        oninput: move |event| {
                            if let Some(dialog) = typed.write().as_mut() {
                                dialog.name = event.value();
                            }
                        },
                        onkeydown: move |event| {
                            if event.key() == Key::Enter {
                                save_workset(state, controls);
                            }
                        },
                    }
                }
                div { class: "field",
                    span { class: "field-label", "Location" }
                    label {
                        input {
                            r#type: "radio",
                            name: "workset-place",
                            checked: place == Place::Bar,
                            onchange: move |_| {
                                if let Some(dialog) = typed.write().as_mut() {
                                    dialog.place = Place::Bar;
                                }
                            },
                        }
                        "Bar"
                    }
                    label {
                        input {
                            r#type: "radio",
                            name: "workset-place",
                            checked: place == Place::Menu,
                            onchange: move |_| {
                                if let Some(dialog) = typed.write().as_mut() {
                                    dialog.place = Place::Menu;
                                }
                            },
                        }
                        "Menu Worksets"
                    }
                }
                if dialog.editing.is_none() { p { class: "note", "{takes}" } }
                if taken { p { class: "warning", "A workset named {name} exists" } }
                div { class: "dialog-buttons",
                    button { class: "toggle", onclick: move |_| typed.set(None), "Cancel" }
                    button { class: "toggle on", disabled: name.is_empty(), onclick: move |_| save_workset(state, controls), "{save_label}" }
                }
            }
        }
    }
}

/// Saves the workset of the dialog: a new one, of the items and groups starred, which leave Starred, at the end of its location, and
/// shown; or the one renamed, where it was, shown still if it was.
pub(super) fn save_workset(state: State, controls: WorksetControls) {
    let mut dialog = controls.dialog;
    let Some(typed) = dialog.peek().clone() else { return };
    let name = typed.name.trim().to_string();
    if name.is_empty() {
        return;
    }
    let mut worksets = state.worksets;
    match typed.editing {
        Some(at) => {
            let mut sets = worksets.write();
            let Some(old) = sets.get(at).cloned() else { return };
            let shown = sets.shown.as_deref() == Some(old.name.as_str());
            sets.store(Some(at), typed.place, state::Workset { name: name.clone(), ..old });
            if shown {
                sets.shown = Some(name);
            }
        }
        None => {
            let (mut stars, mut star_groups) = (state.stars, state.star_groups);
            let set = state::Workset { name: name.clone(), items: stars.peek().iter().cloned().collect(), groups: star_groups.peek().iter().cloned().collect() };
            worksets.write().store(None, typed.place, set);
            stars.set(BTreeSet::new());
            star_groups.set(BTreeSet::new());
            show(state, Some(name));
        }
    }
    dialog.set(None);
}
