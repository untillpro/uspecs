//! The menus and the notification: the menu of a right click, with Open on Remote (Web) and its palette, the Manage menu of the gear,
//! and the notification at the bottom right.

use super::*;

mod manage;
mod restart;

pub(super) use manage::*;
pub(super) use restart::*;

/// Opens the menu of a right click at a point of the window, for a page.
pub(super) fn open_context(controls: Controls, x: f64, y: f64, page: Page, on: MenuOn) {
    controls.close_menus();
    let mut context = controls.context;
    context.set(Some(ContextMenu { x, y, page, on }));
}

/// Places the submenu of the menu of a right click, whole in the window, then shows it: to the right of the menu; to the left when only
/// there it has room; and over the menu, as far as it must, in a window too narrow for both.
const PLACE_SUBMENU: &str = r#"(function () {
  var sub = document.querySelector('.sh-menu.context .sub');
  if (!sub) return;
  var menu = sub.parentElement.closest('.sh-menu.context').getBoundingClientRect(), box = sub.getBoundingClientRect();
  if (box.right > innerWidth && menu.left - (box.left - menu.right) - box.width >= 0) {
    sub.classList.add('left');
    box = sub.getBoundingClientRect();
  }
  var x = Math.max(-box.left, Math.min(0, innerWidth - box.right)), y = Math.max(-box.top, Math.min(0, innerHeight - box.bottom));
  sub.style.transform = 'translate(' + x + 'px, ' + y + 'px)';
  sub.classList.add('placed');
})();"#;

/// A right click on a row of the tree: its menu, Open on Remote (Web), where the specification has a remote it opens on, and Open in
/// Editor.
pub(super) fn row_context(controls: Controls, event: MouseEvent, page: Page) {
    event.stop_propagation();
    event.prevent_default();
    let point = event.client_coordinates();
    open_context(controls, point.x, point.y, page, MenuOn::Row);
}

/// Whether the specification is in a repo whose remote `origin` is on a host that Open on Remote knows.
pub(super) fn remote_known() -> bool {
    crate::REPO.get().cloned().flatten().is_some_and(|(remote, _)| crate::remote::Host::of(&remote).is_some())
}

/// The menu of a right click: on the page, Back and Forward, each with its key, as a browser has them; then, on the page and on a row
/// of the tree, Open on Remote (Web), as VS Code has it, with Open File on Remote, or Open Folder on Remote, and From…; of a project, Open
/// Specification on Remote, and From…, and Open Code on Remote; and of a repository, which it opens itself, with no submenu.
#[component]
pub(super) fn PageMenu() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<Controls>();
    let Some(menu) = controls.context.read().clone() else {
        return rsx! {};
    };
    if let MenuOn::Questions(questions) = &menu.on {
        return questions_menu(controls, &menu, questions);
    }
    let can_go_back = !state.reach(Direction::Back).is_empty();
    let can_go_forward = !state.reach(Direction::Forward).is_empty();
    let (back, forward) = (HISTORY_KEYS.back, HISTORY_KEYS.forward);
    // A tab closes, as its × does, but the last one; the others, or those to its right, close while any of them is not pinned
    let pins: Vec<bool> = state.tabs.read().iter().map(|tab| tab.pinned).collect();
    let active = *state.active.read();
    let tab = match menu.on {
        MenuOn::Tab(at) => Some(at),
        _ => None,
    };
    let (can_close, can_close_others, can_close_right) = tab.map_or((false, false, false), |at| {
        (pins.len() > 1, closing(&pins, active, at, Around::Others).is_some(), closing(&pins, active, at, Around::Right).is_some())
    });
    let pinned = tab.is_some_and(|at| pins.get(at).copied().unwrap_or(false));
    let mut remote = controls.remote;
    let remote_open = *remote.read();
    let known = remote_known();
    // A folder or a Product page opens a folder, and says so; anything else a file
    let hub = (*state.hub.read()).clone();
    let folder = hub.as_ref().and_then(|hub| remote_target(hub, &menu.page)).is_some_and(|target| matches!(target, crate::remote::Target::Folder(_)));
    // A project is in two places, its specification and its code; a repository has its URL alone, which its item opens at once
    let place = match (&menu.page, hub.as_ref().and_then(|hub| hub.workspace.as_ref())) {
        (Page::Hub(key), Some(workspace)) => workspace.place(key),
        _ => None,
    };
    let (code, repository) = match &place {
        Some(ws::Place::Project(project)) => (project.url.clone(), None),
        Some(ws::Place::Repository(repository)) => (None, Some(repository.url.clone())),
        _ => (None, None),
    };
    let thing = if matches!(place, Some(ws::Place::Project(_))) { "Specification" } else if folder { "Folder" } else { "File" };
    // A page opens where the specification is, but a repository where it is itself
    let repository_url = repository.clone().flatten();
    let known = known && repository.is_none();
    let submenu = known || code.is_some();
    let on_remote = submenu || repository_url.is_some();
    let local = hub.as_ref().and_then(|hub| remote_target(hub, &menu.page)).is_some();
    let (on_now, on_picked, on_editor) = (menu.page.clone(), menu.page.clone(), menu.page.clone());
    rsx! {
        // At the point clicked, or as near to it as leaves the menu whole in the window
        div {
            class: "sh-menu-place",
            style: "grid-template: minmax(0, {menu.y}px) auto 1fr / minmax(0, {menu.x}px) auto 1fr",
            div {
                class: "sh-menu context",
                role: "menu",
                onclick: move |event| event.stop_propagation(),
                if let Some(at) = tab {
                    div {
                        class: if can_close { "mi" } else { "mi off" },
                        role: "menuitem",
                        onmouseenter: move |_| remote.set(false),
                        onclick: move |_| {
                            if can_close {
                                controls.close_menus();
                                state.close_tab(at);
                            }
                        },
                        "Close"
                    }
                    div {
                        class: if can_close_others { "mi" } else { "mi off" },
                        role: "menuitem",
                        onmouseenter: move |_| remote.set(false),
                        onclick: move |_| {
                            if can_close_others {
                                controls.close_menus();
                                state.close_around(at, Around::Others);
                            }
                        },
                        "Close Others"
                    }
                    div {
                        class: if can_close_right { "mi" } else { "mi off" },
                        role: "menuitem",
                        onmouseenter: move |_| remote.set(false),
                        onclick: move |_| {
                            if can_close_right {
                                controls.close_menus();
                                state.close_around(at, Around::Right);
                            }
                        },
                        "Close to the Right"
                    }
                    hr {}
                    div {
                        class: "mi",
                        role: "menuitem",
                        onmouseenter: move |_| remote.set(false),
                        onclick: move |_| {
                            controls.close_menus();
                            state.set_pinned(at, !pinned);
                        },
                        if pinned { "Unpin" } else { "Pin" }
                    }
                    if on_remote { hr {} }
                }
                if menu.on == MenuOn::Page {
                    div {
                        class: if can_go_back { "mi" } else { "mi off" },
                        role: "menuitem",
                        onmouseenter: move |_| remote.set(false),
                        onclick: move |_| {
                            if can_go_back {
                                controls.close_menus();
                                state.go_back();
                            }
                        },
                        "Back"
                        span { class: "kbd", "{back}" }
                    }
                    div {
                        class: if can_go_forward { "mi" } else { "mi off" },
                        role: "menuitem",
                        onmouseenter: move |_| remote.set(false),
                        onclick: move |_| {
                            if can_go_forward {
                                controls.close_menus();
                                state.go_forward();
                            }
                        },
                        "Forward"
                        span { class: "kbd", "{forward}" }
                    }
                    if on_remote { hr {} }
                }
                if let Some(url) = repository_url {
                    div {
                        class: "mi",
                        role: "menuitem",
                        title: "{url}",
                        onclick: move |_| {
                            controls.close_menus();
                            open_url(&url);
                        },
                        "Open on Remote (Web)"
                    }
                }
                if submenu {
                    div {
                        class: if remote_open { "mi on" } else { "mi" },
                        role: "menuitem",
                        "aria-haspopup": "menu",
                        onmouseenter: move |_| remote.set(true),
                        onclick: move |_| remote.set(true),
                        "Open on Remote (Web)"
                        span { class: "chev", {icon("twisty")} }
                        if remote_open {
                            div { class: "sh-menu sub", role: "menu", onmounted: move |_| { let _ = document::eval(PLACE_SUBMENU); },
                                if known { div {
                                    class: "mi",
                                    role: "menuitem",
                                    title: "On the branch that the checkout tracks",
                                    onclick: move |event| {
                                        event.stop_propagation();
                                        controls.close_menus();
                                        open_on_remote(state, on_now.clone());
                                    },
                                    "Open {thing} on Remote"
                                } }
                                if known { div {
                                    class: "mi",
                                    role: "menuitem",
                                    title: "On a branch or a tag picked",
                                    onclick: move |event| {
                                        event.stop_propagation();
                                        controls.close_menus();
                                        pick_remote(state, controls, on_picked.clone());
                                    },
                                    "Open {thing} on Remote From…"
                                } }
                                if let Some(url) = code {
                                    div {
                                        class: "mi",
                                        role: "menuitem",
                                        title: "{url}",
                                        onclick: move |event| {
                                            event.stop_propagation();
                                            controls.close_menus();
                                            open_url(&url);
                                        },
                                        "Open Code on Remote"
                                    }
                                }
                            }
                        }
                    }
                }
                if local {
                    if !on_remote && menu.on != MenuOn::Row { hr {} }
                    div {
                        class: "mi",
                        role: "menuitem",
                        title: "In what the system opens it with",
                        onmouseenter: move |_| remote.set(false),
                        onclick: move |_| {
                            controls.close_menus();
                            open_in_editor(state, on_editor.clone());
                        },
                        "Open in Editor"
                    }
                }
            }
        }
    }
}

/// The menu of a right click on a line of the open questions: Copy, its question, and Copy All Shown, all that the filters of the panel
/// leave, with how many they are.
fn questions_menu(controls: Controls, menu: &ContextMenu, questions: &Questions) -> Element {
    let Questions { one, shown, count } = questions.clone();
    rsx! {
        div {
            class: "sh-menu-place",
            style: "grid-template: minmax(0, {menu.y}px) auto 1fr / minmax(0, {menu.x}px) auto 1fr",
            div {
                class: "sh-menu context",
                role: "menu",
                onclick: move |event| event.stop_propagation(),
                div {
                    class: "mi",
                    role: "menuitem",
                    title: "This open question, with its file and line, to paste to an agent",
                    onclick: move |_| {
                        copy_text(&one);
                        controls.close_menus();
                    },
                    "Copy"
                }
                div {
                    class: "mi",
                    role: "menuitem",
                    title: "Every open question that the filters of the panel leave, to paste to an agent",
                    onclick: move |_| {
                        copy_text(&shown);
                        controls.close_menus();
                    },
                    "Copy All Shown ({count})"
                }
            }
        }
    }
}

/// What a page opens on the remote: an item, its file, at its line; a group, the index of its folder, at its header; a Feature, its
/// file; a folder, and a Product, the folder.
pub(super) fn remote_target(hub: &Hub, page: &Page) -> Option<crate::remote::Target> {
    use crate::remote::Target;
    match page {
        Page::Product(name) => Some(Target::Folder(hub.product(name)?.root.clone())),
        Page::Hub(key) => {
            let workspace = hub.workspace.as_ref()?;
            // A folder of a project, and its Scope, the root of its files, open as folders
            match workspace.place(key)? {
                ws::Place::Dir(project, path) => return Some(Target::Folder(full_path(workspace, project, &path))),
                ws::Place::Part(project, "scope") => return Some(Target::Folder(full_path(workspace, project, ""))),
                _ => {}
            }
            let (path, line) = hub_file(workspace, key)?;
            Some(Target::File { path: ws::join(&workspace.root, &path), line })
        }
        Page::Item(key) => {
            let (model, index) = hub.item(key)?;
            let item = &model.items[index];
            Some(Target::File { path: model.root.join(&model.files[item.file]), line: item.line })
        }
        Page::Collection(key) => {
            let (model, path) = hub.resolve(key)?;
            if path == GLOSSARY {
                return Some(Target::File { path: model.root.join("glossary.md"), line: 1 });
            }
            if let Some((index, group)) = model.group(path) {
                return Some(Target::File { path: model.root.join(&model.files[readme_of(model, &index.path)]), line: group.line });
            }
            if let Some(feature) = (0..model.features.len()).find(|&at| feature_key(model, at) == path) {
                return Some(Target::File { path: model.root.join(&model.files[model.features[feature].file]), line: 1 });
            }
            // A shared folder is of the tree alone, in its collection
            Some(Target::Folder(model.root.join(shared_folder(path).map_or(path, |shared| shared.collection))))
        }
    }
}

/// Opens the file or the folder of a page in what the system opens it with, an editor or a file manager, off the window; or says why
/// it does not.
pub(super) fn open_in_editor(state: State, page: Page) {
    let Some(target) = (*state.hub.peek()).clone().and_then(|hub| remote_target(&hub, &page)) else { return };
    let path = match target {
        crate::remote::Target::File { path, .. } | crate::remote::Target::Folder(path) => path,
    };
    let mut notice = state.notice;
    spawn(async move {
        let shown = path.display().to_string();
        let opened = tokio::task::spawn_blocking(move || {
            #[cfg(windows)]
            let mut command = {
                let mut command = std::process::Command::new("explorer.exe");
                command.arg(&path);
                command
            };
            #[cfg(target_os = "macos")]
            let mut command = {
                let mut command = std::process::Command::new("open");
                command.arg(&path);
                command
            };
            #[cfg(all(unix, not(target_os = "macos")))]
            let mut command = {
                let mut command = std::process::Command::new("xdg-open");
                command.arg(&path);
                command
            };
            command.spawn().map(|_| ())
        })
        .await;
        if let Ok(Err(error)) = opened {
            tracing::warn!("Open in Editor: {shown}: {error}");
            notice.set(Some(Notice::Remote(format!("{shown} did not open: {error}"))));
        }
    });
}

/// Opens a page on its remote, on the branch that the checkout tracks, git asked off the window; or says why it does not.
pub(super) fn open_on_remote(state: State, page: Page) {
    let Some(target) = (*state.hub.peek()).clone().and_then(|hub| remote_target(&hub, &page)) else { return };
    let mut notice = state.notice;
    spawn(async move {
        let found = tokio::task::spawn_blocking(move || {
            let placed = crate::remote::place(&target)?;
            Ok::<String, String>(crate::remote::url(&placed, &crate::remote::tracked(&placed)))
        })
        .await;
        match found {
            Ok(Ok(url)) => open_url(&url),
            Ok(Err(why)) => {
                tracing::warn!("Open on Remote: {why}");
                notice.set(Some(Notice::Remote(why)));
            }
            Err(error) => tracing::warn!("Open on Remote: {error}"),
        }
    });
}

/// Opens the palette of Open on Remote From…, with the branches and the tags of the remote of a page, git asked off the window; or says
/// why it does not.
pub(super) fn pick_remote(state: State, controls: Controls, page: Page) {
    let Some(target) = (*state.hub.peek()).clone().and_then(|hub| remote_target(&hub, &page)) else { return };
    let mut notice = state.notice;
    let mut picker = controls.picker;
    spawn(async move {
        let found = tokio::task::spawn_blocking(move || {
            let placed = crate::remote::place(&target)?;
            let refs = crate::remote::refs(&placed);
            let tracked = crate::remote::tracked(&placed);
            Ok::<Picker, String>(Picker { placed, refs, tracked, query: String::new(), chosen: 0 })
        })
        .await;
        match found {
            Ok(Ok(found)) => {
                picker.set(Some(found));
                let _ = document::eval("setTimeout(() => document.getElementById('remote-pick')?.focus(), 30);");
            }
            Ok(Err(why)) => {
                tracing::warn!("Open on Remote From…: {why}");
                notice.set(Some(Notice::Remote(why)));
            }
            Err(error) => tracing::warn!("Open on Remote From…: {error}"),
        }
    });
}

/// The palette of Open on Remote From…, as VS Code's quick pick: the branches of the remote, then its tags, filtered by what is typed;
/// the arrows move the choice, Enter or a click opens the page there, and Escape, or a click beside it, closes it.
#[component]
pub(super) fn RemotePicker() -> Element {
    let controls = use_context::<Controls>();
    let mut picker = controls.picker;
    let Some(open) = picker.read().clone() else {
        return rsx! {};
    };
    let query = open.query.trim().to_lowercase();
    let matches: Vec<crate::remote::Ref> = open.refs.iter().filter(|found| found.name.to_lowercase().contains(&query)).cloned().collect();
    let chosen = open.chosen.min(matches.len().saturating_sub(1));
    let what = open.placed.path.rsplit('/').next().filter(|name| !name.is_empty()).unwrap_or("the repo").to_string();
    let host = match open.placed.host {
        crate::remote::Host::GitHub => "GitHub",
        crate::remote::Host::GitLab => "GitLab",
    };
    let mut choose = move |reference: String| {
        let placed = picker.peek().as_ref().map(|open| open.placed.clone());
        picker.set(None);
        if let Some(placed) = placed {
            open_url(&crate::remote::url(&placed, &reference));
        }
    };
    let names: Vec<String> = matches.iter().map(|found| found.name.clone()).collect();
    let count = names.len();
    let mut rows: Vec<Element> = Vec::new();
    for (at, found) in matches.iter().enumerate() {
        // A heading before the first branch and the first tag
        if at == 0 || matches[at - 1].tag != found.tag {
            rows.push(rsx! { div { key: "grp-{found.tag}", class: "grp", if found.tag { "Tags" } else { "Branches" } } });
        }
        let name = found.name.clone();
        let tracked = !found.tag && found.name == open.tracked;
        rows.push(rsx! {
            div {
                key: "{found.tag}-{found.name}",
                class: if at == chosen { "opt on" } else { "opt" },
                onmouseenter: move |_| {
                    if let Some(open) = picker.write().as_mut() {
                        open.chosen = at;
                    }
                },
                onclick: move |_| choose(name.clone()),
                span { {icon(if found.tag { "tag" } else { "branch" })} }
                span { {highlighted(&found.name, &query)} }
                if tracked { span { class: "where", "tracked" } }
            }
        });
    }
    rsx! {
        div { class: "overlay", onclick: move |_| picker.set(None),
            div { class: "sh-palette remote-pick", onclick: move |event| event.stop_propagation(),
                div { class: "q",
                    input {
                        id: "remote-pick",
                        r#type: "text",
                        placeholder: "Choose a branch or tag to open {what} on {host}",
                        value: "{open.query}",
                        oninput: move |event| {
                            if let Some(open) = picker.write().as_mut() {
                                open.query = event.value();
                                open.chosen = 0;
                            }
                        },
                        onkeydown: move |event| {
                            let step = match event.key() {
                                Key::ArrowDown => 1,
                                Key::ArrowUp => -1,
                                Key::Enter => {
                                    if let Some(name) = names.get(chosen) {
                                        choose(name.clone());
                                    }
                                    return;
                                }
                                _ => return,
                            };
                            event.prevent_default();
                            if let Some(open) = picker.write().as_mut() {
                                open.chosen = chosen.saturating_add_signed(step).min(count.saturating_sub(1));
                            }
                            let _ = document::eval("setTimeout(() => document.querySelector('.remote-pick .opt.on')?.scrollIntoView({ block: 'nearest' }), 0);");
                        },
                    }
                }
                div { class: "list",
                    if rows.is_empty() {
                        div { class: "opt none", "No branch or tag of origin matches" }
                    }
                    {rows.into_iter()}
                }
                div { class: "foot",
                    span { "↑↓ to choose" }
                    span { "Enter to open" }
                    span { "Esc to close" }
                }
            }
        }
    }
}

/// A menu of a right click: at a point of the window, for a page, on what it was opened on.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ContextMenu {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) page: Page,
    pub(super) on: MenuOn,
}

/// What a menu of a right click was opened on: the page, which has Back and Forward; a row of the tree; or a tab, by its position, which
/// has Close, Close Others, and Close to the Right, as VS Code has them; or a line of the open questions, which has Copy and Copy All
/// Shown.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum MenuOn {
    Page,
    Row,
    Tab(usize),
    Questions(Questions),
}

/// What the menu of a line of the open questions copies, as the panel showed it at the click: its question, all those shown, and how
/// many they are.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Questions {
    pub(super) one: String,
    pub(super) shown: String,
    pub(super) count: usize,
}

/// The palette of Open on Remote From…, as VS Code's quick pick: what it opens, placed in its repo; the branches and the tags of the
/// remote, and the branch that the checkout tracks; what is typed; and the choice, among those that match.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Picker {
    pub(super) placed: crate::remote::Placed,
    pub(super) refs: Vec<crate::remote::Ref>,
    pub(super) tracked: String,
    pub(super) query: String,
    pub(super) chosen: usize,
}
