//! The menus and the notification: the menu of a right click, with Open on Remote (Web) and its palette, the Manage menu of the gear,
//! and the notification at the bottom right.

use super::*;

/// Opens the menu of a right click at a point of the window, for a page; its submenu to the left when it would run off the window.
pub(super) fn open_context(controls: Controls, x: f64, y: f64, page: Page, on: MenuOn) {
    controls.close_menus();
    let window = dioxus::desktop::window();
    let width = window.inner_size().to_logical::<f64>(window.scale_factor()).width;
    let mut context = controls.context;
    context.set(Some(ContextMenu { x, y, page, on, flip: x + 480.0 > width }));
}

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
/// of the tree, Open on Remote (Web), as VS Code has it, with Open File on Remote, or Open Folder on Remote, and From….
#[component]
pub(super) fn PageMenu() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<Controls>();
    let Some(menu) = controls.context.read().clone() else {
        return rsx! {};
    };
    let can_go_back = !state.back.read().is_empty();
    let can_go_forward = !state.forward.read().is_empty();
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
    let thing = if folder { "Folder" } else { "File" };
    let local = hub.as_ref().and_then(|hub| remote_target(hub, &menu.page)).is_some();
    let (on_now, on_picked, on_editor) = (menu.page.clone(), menu.page.clone(), menu.page.clone());
    let sub_class = if menu.flip { "sh-menu sub left" } else { "sh-menu sub" };
    rsx! {
        div {
            class: "sh-menu context",
            role: "menu",
            style: "left: {menu.x}px; top: {menu.y}px",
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
                if known { hr {} }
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
                if known { hr {} }
            }
            if known {
                div {
                    class: if remote_open { "mi on" } else { "mi" },
                    role: "menuitem",
                    "aria-haspopup": "menu",
                    onmouseenter: move |_| remote.set(true),
                    onclick: move |_| remote.set(true),
                    "Open on Remote (Web)"
                    span { class: "chev", {icon("twisty")} }
                    if remote_open {
                        div { class: "{sub_class}", role: "menu",
                            div {
                                class: "mi",
                                role: "menuitem",
                                title: "On the branch that the checkout tracks",
                                onclick: move |event| {
                                    event.stop_propagation();
                                    controls.close_menus();
                                    open_on_remote(state, on_now.clone());
                                },
                                "Open {thing} on Remote"
                            }
                            div {
                                class: "mi",
                                role: "menuitem",
                                title: "On a branch or a tag picked",
                                onclick: move |event| {
                                    event.stop_propagation();
                                    controls.close_menus();
                                    pick_remote(state, controls, on_picked.clone());
                                },
                                "Open {thing} on Remote From…"
                            }
                        }
                    }
                }
            }
            if local {
                if !known && menu.on != MenuOn::Row { hr {} }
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

/// What a page opens on the remote: an item, its file, at its line; a group, the README.md of its folder, at its header; a Feature, its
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
                return Some(Target::File { path: model.root.join(&index.path).join("README.md"), line: group.line });
            }
            if let Some(feature) = (0..model.features.len()).find(|&at| feature_key(model, at) == path) {
                return Some(Target::File { path: model.root.join(&model.files[model.features[feature].file]), line: 1 });
            }
            Some(Target::Folder(model.root.join(path)))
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

/// Sets the settings: on the page at once, and in `settings.json`.
pub(super) fn change_settings(mut settings: Signal<Settings>, next: Settings) {
    settings.set(next);
    settings::save(next);
    let _ = document::eval(&next.apply_script());
}

/// The Manage menu of the gear, as VS Code's: Themes, whose submenu opens to its right on hover or on a click, with the look, the
/// appearance, and the colours of the folder icons, each saved at once in `settings.json`; then Check for Updates.
#[component]
pub(super) fn ManageMenu() -> Element {
    let state = use_context::<State>();
    let controls = use_context::<Controls>();
    if !*controls.manage.read() {
        return rsx! {};
    }
    let mut themes = controls.themes;
    let themes_open = *themes.read();
    let current = *state.settings.read();
    let settings = state.settings;
    let option = move |label: &'static str, on: bool, next: Settings| {
        rsx! {
            div { class: "mi", role: "menuitemradio", "aria-checked": "{on}", onclick: move |_| change_settings(settings, next),
                span { class: "check", if on { {icon("check")} } }
                "{label}"
            }
        }
    };
    rsx! {
        div { class: "sh-menu sh-manage", role: "menu", onclick: move |event| event.stop_propagation(),
            div {
                class: if themes_open { "mi on" } else { "mi" },
                role: "menuitem",
                "aria-haspopup": "menu",
                onmouseenter: move |_| themes.set(true),
                onclick: move |_| themes.set(true),
                "Themes"
                span { class: "chev", {icon("twisty")} }
            }
            if themes_open {
                div { class: "sh-menu sub", role: "menu",
                    div { class: "grp", "Look" }
                    for look in Look::ALL {
                        {option(look.label(), current.look == look, Settings { look, ..current })}
                    }
                    hr {}
                    div { class: "grp", "Appearance" }
                    for appearance in Appearance::ALL {
                        {option(appearance.label(), current.appearance == appearance, Settings { appearance, ..current })}
                    }
                    hr {}
                    div { class: "grp", "Folder icons" }
                    for folder_icons in FolderIcons::ALL {
                        {option(folder_icons.label(), current.folder_icons == folder_icons, Settings { folder_icons, ..current })}
                    }
                }
            }
            hr {}
            div {
                class: "mi update",
                role: "menuitem",
                onmouseenter: move |_| themes.set(false),
                onclick: move |_| {
                    controls.close_menus();
                    check_for_updates(state);
                },
                "Check for Updates…"
            }
            // The log: the panel on Output, and the folder of its files
            div {
                class: "mi",
                role: "menuitem",
                onmouseenter: move |_| themes.set(false),
                onclick: move |_| {
                    controls.close_menus();
                    let mut panel = state.panel;
                    panel.set(Some(Tab::Output));
                },
                "Output"
            }
            div {
                class: "mi",
                role: "menuitem",
                onmouseenter: move |_| themes.set(false),
                onclick: move |_| {
                    controls.close_menus();
                    open_log_folder();
                },
                "Open Log Folder"
            }
        }
    }
}

/// Opens the folder of the log in the file manager, made first if no line is written yet.
pub(super) fn open_log_folder() {
    let Some(dir) = crate::log::dir() else { return };
    let _ = std::fs::create_dir_all(&dir);
    // The file manager of the system: Finder on macOS, Explorer on Windows, and what xdg-open names elsewhere
    let manager = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    if let Err(error) = std::process::Command::new(manager).arg(&dir).spawn() {
        tracing::warn!("{} not opened: {error}", dir.display());
    }
}

/// Opens a page of the web in the browser of the system, its `#` kept.
pub(super) fn open_url(url: &str) {
    tracing::info!("open {url}");
    if let Err(error) = webbrowser::open(url) {
        tracing::warn!("{url} not opened: {error}");
    }
}

/// What the notification at the bottom right says: that it asks npm, that this version is the latest, that a newer one is out, or
/// that npm could not be reached, and why.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Notice {
    Checking,
    Latest(String),
    Newer { latest: String, current: String },
    Failed(String),
    /// A product written in a version of the format newer than uspecsui reads: its title, and its version.
    Format { product: String, version: String },
    /// Open on Remote that opened nothing, and why.
    Remote(String),
}

/// The command that updates uspecsui, and the page of its package.
pub(super) const UPDATE_COMMAND: &str = "npm install -g uspecsui@latest";
pub(super) const PACKAGE_PAGE: &str = "https://www.npmjs.com/package/uspecsui";

/// Asks npm for the latest uspecsui, as the page can, since the registry lets any page ask, and says what it answers.
pub(super) fn check_for_updates(state: State) {
    let mut notice = state.notice;
    notice.set(Some(Notice::Checking));
    spawn(async move {
        let answer = document::eval(
            r#"try {
                const response = await fetch('https://registry.npmjs.org/uspecsui/latest', { cache: 'no-store' });
                if (!response.ok) return { error: 'npm answered ' + response.status };
                return { version: (await response.json()).version };
            } catch (error) {
                return { error: String(error && error.message || error) };
            }"#,
        )
        .join::<serde_json::Value>()
        .await;
        let current = env!("CARGO_PKG_VERSION").to_string();
        let said = match answer {
            Ok(value) => match (value.get("version").and_then(|version| version.as_str()), value.get("error").and_then(|error| error.as_str())) {
                (Some(latest), _) if newer(latest, &current) => Notice::Newer { latest: latest.to_string(), current },
                (Some(_), _) => Notice::Latest(current),
                (None, error) => Notice::Failed(error.unwrap_or("no version in its answer").to_string()),
            },
            Err(error) => Notice::Failed(error.to_string()),
        };
        match &said {
            Notice::Newer { latest, current } => tracing::info!("Check for Updates: uspecsui {latest} is out; this is {current}"),
            Notice::Latest(current) => tracing::info!("Check for Updates: uspecsui {current} is the latest"),
            Notice::Failed(why) => tracing::warn!("Check for Updates: npm could not be reached: {why}"),
            _ => {}
        }
        notice.set(Some(said));
    });
}

/// Whether a version is newer than another, by their numbers, major first.
pub(super) fn newer(version: &str, than: &str) -> bool {
    let numbers = |version: &str| version.split(['.', '-', '+']).take(3).map(|part| part.parse::<u64>().unwrap_or(0)).collect::<Vec<u64>>();
    numbers(version) > numbers(than)
}

/// The notification at the bottom right, as VS Code's: an icon, what it says, its actions, and a close button; it stays until it is
/// closed, or another takes its place.
#[component]
pub(super) fn Notification() -> Element {
    let state = use_context::<State>();
    let mut copied = use_signal(|| false);
    let mut notice = state.notice;
    let Some(said) = notice.read().clone() else {
        return rsx! {};
    };
    let (tone, shape) = if matches!(said, Notice::Failed(_) | Notice::Format { .. } | Notice::Remote(_)) { ("ic warning", "error") } else { ("ic", "info") };
    rsx! {
        div { class: "sh-notice", role: "status",
            span { class: "{tone}", {icon(shape)} }
            div { class: "msg",
                match said {
                    Notice::Checking => rsx! { div { "Checking for updates…" } },
                    Notice::Latest(current) => rsx! { div { "uspecsui {current} is the latest." } },
                    Notice::Failed(why) => rsx! { div { "npm could not be reached: {why}" } },
                    Notice::Remote(why) => rsx! { div { "Open on Remote: {why}" } },
                    Notice::Format { product, version } => rsx! {
                        div { "{product} is written in SpecsHub {version}; uspecsui reads {SPECSHUB}, and may miss what is new." }
                        div { class: "sub",
                            span { class: "sh-mono", "{UPDATE_COMMAND}" }
                            " updates uspecsui."
                        }
                        div { class: "acts",
                            button {
                                class: "sh-btn sm primary",
                                onclick: move |_| {
                                    copy_text(UPDATE_COMMAND);
                                    copied.set(true);
                                },
                                if *copied.read() { "Copied" } else { "Copy command" }
                            }
                            button {
                                class: "sh-btn sm",
                                onclick: move |_| open_url(PACKAGE_PAGE),
                                "npm page"
                            }
                        }
                    },
                    Notice::Newer { latest, current } => rsx! {
                        div { "uspecsui {latest} is out; this is {current}." }
                        div { class: "sub",
                            span { class: "sh-mono", "{UPDATE_COMMAND}" }
                            " updates it, or "
                            span { class: "sh-mono", "npx uspecsui@latest" }
                            " runs it."
                        }
                        div { class: "acts",
                            button {
                                class: "sh-btn sm primary",
                                onclick: move |_| {
                                    copy_text(UPDATE_COMMAND);
                                    copied.set(true);
                                },
                                if *copied.read() { "Copied" } else { "Copy command" }
                            }
                            button {
                                class: "sh-btn sm",
                                onclick: move |_| open_url(PACKAGE_PAGE),
                                "npm page"
                            }
                        }
                    },
                }
            }
            span {
                class: "sh-iconbtn x",
                role: "button",
                title: "Close",
                onclick: move |_| {
                    copied.set(false);
                    notice.set(None);
                },
                {icon("close")}
            }
        }
    }
}

/// Copies a text to the clipboard, as the page can.
pub(super) fn copy_text(text: &str) {
    let text = serde_json::to_string(text).unwrap_or_default();
    let _ = document::eval(&format!(
        "const area = document.createElement('textarea'); area.value = {text}; area.style.position = 'fixed'; area.style.opacity = '0'; \
         document.body.appendChild(area); area.select(); document.execCommand('copy'); area.remove();"
    ));
}

/// A menu of a right click: at a point of the window, for a page, on what it was opened on; its submenu to the left when the window has
/// no room to its right.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ContextMenu {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) page: Page,
    pub(super) on: MenuOn,
    pub(super) flip: bool,
}

/// What a menu of a right click was opened on: the page, which has Back and Forward; a row of the tree; or a tab, by its position, which
/// has Close, Close Others, and Close to the Right, as VS Code has them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum MenuOn {
    Page,
    Row,
    Tab(usize),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(newer("0.4.0", "0.3.0"));
        assert!(newer("0.10.0", "0.9.3"));
        assert!(newer("1.0.0", "0.99.0"));
        assert!(!newer("0.3.0", "0.3.0"));
        assert!(!newer("0.2.9", "0.3.0"));
        assert!(!newer("0.3.0-beta.1", "0.3.0"));
    }
}
