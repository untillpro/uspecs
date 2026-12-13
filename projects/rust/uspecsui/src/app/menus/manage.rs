//! The Manage menu of the gear, with the settings it sets; and the notification at the bottom right, with the check for updates.

use super::*;

/// Sets the settings: on the page at once, and in `settings.json`.
pub(in crate::app) fn change_settings(mut settings: Signal<Settings>, next: Settings) {
    settings.set(next);
    settings::save(next);
    let _ = document::eval(&next.apply_script());
}

/// The Manage menu of the gear, as VS Code's: Themes, whose submenu opens to its right on hover or on a click, with the look, the
/// appearance, and the colours of the folder icons, each saved at once in `settings.json`; then Check for Updates.
#[component]
pub(in crate::app) fn ManageMenu() -> Element {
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
pub(in crate::app) fn open_log_folder() {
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
pub(in crate::app) fn open_url(url: &str) {
    tracing::info!("open {url}");
    if let Err(error) = webbrowser::open(url) {
        tracing::warn!("{url} not opened: {error}");
    }
}

/// What the notification at the bottom right says: that it asks npm, that this version is the latest, that a newer one is out, or
/// that npm could not be reached, and why.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::app) enum Notice {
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
pub(in crate::app) const UPDATE_COMMAND: &str = "npm install -g uspecsui@latest";
pub(in crate::app) const PACKAGE_PAGE: &str = "https://www.npmjs.com/package/uspecsui";

/// Asks npm for the latest uspecsui, as the page can, since the registry lets any page ask, and says what it answers.
pub(in crate::app) fn check_for_updates(state: State) {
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
pub(in crate::app) fn newer(version: &str, than: &str) -> bool {
    let numbers = |version: &str| version.split(['.', '-', '+']).take(3).map(|part| part.parse::<u64>().unwrap_or(0)).collect::<Vec<u64>>();
    numbers(version) > numbers(than)
}

/// The notification at the bottom right, as VS Code's: an icon, what it says, its actions, and a close button; it stays until it is
/// closed, or another takes its place.
#[component]
pub(in crate::app) fn Notification() -> Element {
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
pub(in crate::app) fn copy_text(text: &str) {
    let text = serde_json::to_string(text).unwrap_or_default();
    let _ = document::eval(&format!(
        "const area = document.createElement('textarea'); area.value = {text}; area.style.position = 'fixed'; area.style.opacity = '0'; \
         document.body.appendChild(area); area.select(); document.execCommand('copy'); area.remove();"
    ));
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
