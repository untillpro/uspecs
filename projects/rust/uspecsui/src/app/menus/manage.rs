//! The Manage menu of the gear, with the settings it sets; and the notification at the bottom right, with the check for updates.

use super::*;

/// Sets the settings: on the page at once, and in `settings.json`.
pub(in crate::app) fn change_settings(mut settings: Signal<Settings>, next: Settings) {
    let before = *settings.peek();
    settings.set(next);
    settings::save(before, next);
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

/// What the notification at the bottom right says: that it asks, that this version is the latest, that a newer one is out, the same of
/// an alpha build, that a local build has nothing to check, or that npm or GitHub could not be reached, and why, or did not answer.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::app) enum Notice {
    Checking,
    Latest(String),
    Newer { latest: String, current: String },
    /// This alpha, by the short commit it was built from, is the newest.
    AlphaLatest(String),
    /// A newer alpha is out: the short commits of both.
    AlphaNewer { latest: String, current: String },
    /// Update and Restart installs the alpha built from `latest`: the step it does now.
    Updating { latest: String, current: String, step: String },
    /// Update and Restart installed nothing: what it says, the lines of what failed, and whether it offers the alpha again, after a
    /// cancel or a time out, or Try Again.
    UpdateFailed { latest: String, current: String, said: String, lines: Vec<String>, offer: bool },
    /// The alpha built from it is installed, and the app starts again.
    Restarting(String),
    /// An alpha built on the machine, of no commit, with nothing to check: its version.
    Local(String),
    /// What could not be reached, npm or GitHub, and why.
    Failed { from: &'static str, why: String },
    /// What answered with no version or commit, npm or GitHub, and the status of its answer: 404 from GitHub while no alpha is
    /// published, as between two builds; 403 or 429 when it limits how often it is asked.
    Refused { from: &'static str, status: u16 },
    /// A product written in a version of the format newer than uspecsui reads: its title, and its version.
    Format { product: String, version: String },
    /// Open on Remote that opened nothing, and why.
    Remote(String),
    /// The ID that --open named, which the specification does not have.
    Unknown(String),
}

/// The command that updates a release of uspecsui, and the page of its package.
pub(in crate::app) const UPDATE_COMMAND: &str = "npm install -g uspecsui@latest";
pub(in crate::app) const PACKAGE_PAGE: &str = "https://www.npmjs.com/package/uspecsui";
/// The command that installs the newest alpha, and the page of its release.
pub(in crate::app) const ALPHA_COMMAND: &str = "curl -fsSL https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha/install.sh | sh";
pub(in crate::app) const ALPHA_PAGE: &str = "https://github.com/untillpro/uspecs/releases/tag/uspecsui-alpha";
/// Where npm says the latest version, and GitHub the commit of the tag of the newest alpha.
const NPM_LATEST: &str = "https://registry.npmjs.org/uspecsui/latest";
const ALPHA_TAG: &str = "https://api.github.com/repos/untillpro/uspecs/git/ref/tags/uspecsui-alpha";

/// What this uspecsui is: a release, from npm; an alpha, a version with a `-`, and the commit it was built from, which the workflow
/// `uspecsui` sets in `USPECSUI_COMMIT`, 7 to 40 hex digits; or an alpha built on the machine, of no commit, or of a value that is none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::app) enum Channel {
    Release,
    Alpha(&'static str),
    Local,
}

/// What this uspecsui is.
pub(in crate::app) fn channel() -> Channel {
    channel_of(env!("CARGO_PKG_VERSION"), option_env!("USPECSUI_COMMIT"))
}

fn channel_of(version: &str, commit: Option<&'static str>) -> Channel {
    if !version.contains('-') {
        return Channel::Release;
    }
    match commit.map(str::trim).filter(|commit| (7..=40).contains(&commit.len()) && commit.bytes().all(|byte| byte.is_ascii_hexdigit())) {
        Some(commit) => Channel::Alpha(commit),
        None => Channel::Local,
    }
}

/// The command that updates this uspecsui, what it does, the page it comes from, and the name of the button that opens the page.
pub(in crate::app) fn update_offer() -> (&'static str, &'static str, &'static str, &'static str) {
    match channel() {
        Channel::Release => (UPDATE_COMMAND, " updates uspecsui.", PACKAGE_PAGE, "npm page"),
        Channel::Alpha(_) | Channel::Local => (ALPHA_COMMAND, " installs the newest alpha.", ALPHA_PAGE, "Release page"),
    }
}

/// A commit as the notification shows it, its first 7 digits.
fn short(commit: &str) -> String {
    commit.chars().take(7).collect()
}

/// Whether the commit of the tag is the one this alpha was built from, which may be given shorter.
fn same_commit(tag: &str, built: &str) -> bool {
    built.len() >= 7 && tag.to_ascii_lowercase().starts_with(&built.to_ascii_lowercase())
}

/// Why a page of the web gave no JSON: the status it answered with, or why it could not be reached.
enum Fault {
    Status(u16),
    Unreached(String),
}

/// Asks a page of the web for its JSON, as the page of the window can, since npm and GitHub let any page ask: its body, or why not.
async fn fetch_json(url: &str) -> Result<serde_json::Value, Fault> {
    let url = serde_json::to_string(url).unwrap_or_default();
    let script = format!(
        r#"try {{
            const response = await fetch({url}, {{ cache: 'no-store' }});
            if (!response.ok) return {{ status: response.status }};
            return {{ body: await response.json() }};
        }} catch (error) {{
            return {{ error: String(error && error.message || error) }};
        }}"#
    );
    match document::eval(&script).join::<serde_json::Value>().await {
        Ok(mut value) => {
            if let Some(status) = value.get("status").and_then(|status| status.as_u64()) {
                Err(Fault::Status(u16::try_from(status).unwrap_or(0)))
            } else if let Some(error) = value.get("error").and_then(|error| error.as_str()) {
                Err(Fault::Unreached(error.to_string()))
            } else {
                Ok(value["body"].take())
            }
        }
        Err(error) => Err(Fault::Unreached(error.to_string())),
    }
}

/// The notice of a fault of npm or GitHub.
fn fault_notice(from: &'static str, fault: Fault) -> Notice {
    match fault {
        Fault::Status(status) => Notice::Refused { from, status },
        Fault::Unreached(why) => Notice::Failed { from, why },
    }
}

/// Checks for a newer uspecsui, and says what it finds: a release asks npm for the latest version; an alpha asks GitHub for the commit
/// of the tag `uspecsui-alpha`, which the workflow moves to each build; an alpha built on the machine asks nothing.
pub(in crate::app) fn check_for_updates(state: State) {
    let mut notice = state.notice;
    let current = env!("CARGO_PKG_VERSION").to_string();
    let built = match channel() {
        Channel::Local => {
            tracing::info!("Check for Updates: uspecsui {current} is a local build, of no alpha; nothing to check");
            notice.set(Some(Notice::Local(current)));
            return;
        }
        Channel::Alpha(commit) => Some(commit),
        Channel::Release => None,
    };
    notice.set(Some(Notice::Checking));
    spawn(async move {
        let said = match built {
            None => match fetch_json(NPM_LATEST).await {
                Ok(body) => match body.get("version").and_then(|version| version.as_str()) {
                    Some(latest) if newer(latest, &current) => Notice::Newer { latest: latest.to_string(), current },
                    Some(_) => Notice::Latest(current),
                    None => Notice::Failed { from: "npm", why: "no version in its answer".to_string() },
                },
                Err(fault) => fault_notice("npm", fault),
            },
            // The tag is of the commit, as `gh release create` makes it; an annotated tag would name a tag object, not a commit
            Some(built) => match fetch_json(ALPHA_TAG).await {
                Ok(body) => match body.pointer("/object/sha").and_then(|sha| sha.as_str()).filter(|_| body.pointer("/object/type").and_then(|kind| kind.as_str()) == Some("commit")) {
                    Some(latest) if same_commit(latest, built) => Notice::AlphaLatest(short(built)),
                    Some(latest) => Notice::AlphaNewer { latest: short(latest), current: short(built) },
                    None => Notice::Failed { from: "GitHub", why: "no commit in its answer".to_string() },
                },
                Err(fault) => fault_notice("GitHub", fault),
            },
        };
        match &said {
            Notice::Newer { latest, current } => tracing::info!("Check for Updates: uspecsui {latest} is out; this is {current}"),
            Notice::Latest(current) => tracing::info!("Check for Updates: uspecsui {current} is the latest"),
            Notice::AlphaNewer { latest, current } => tracing::info!("Check for Updates: a newer alpha is out, built from {latest}; this one is built from {current}"),
            Notice::AlphaLatest(built) => tracing::info!("Check for Updates: this alpha, built from {built}, is the newest"),
            Notice::Failed { from, why } => tracing::warn!("Check for Updates: {from} could not be reached: {why}"),
            Notice::Refused { from, status } => tracing::warn!("Check for Updates: {from} answered {status}"),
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

/// What a status that npm or GitHub answered with says.
fn refusal(from: &str, status: u16) -> String {
    match (from, status) {
        ("GitHub", 404) => "No alpha of uspecsui is published now, as between two builds; check again later.".to_string(),
        (_, 403 | 429) => format!("{from} limits how often it is asked, and answered {status}; check again later."),
        _ => format!("{from} answered {status}."),
    }
}

/// The notification at the bottom right, as VS Code's: an icon, what it says, its actions, and a close button; it stays until it is
/// closed, or another takes its place.
#[component]
pub(in crate::app) fn Notification() -> Element {
    let state = use_context::<State>();
    // The notice whose command was copied, so that the next notice shows Copy command again
    let mut copied = use_signal(|| None::<Notice>);
    let mut notice = state.notice;
    // A hook, so before the return of no notice
    let saver = use_context::<Saver>();
    let Some(said) = notice.read().clone() else {
        return rsx! {};
    };
    let (tone, shape) = match &said {
        Notice::Failed { .. } | Notice::Refused { .. } | Notice::Format { .. } | Notice::Remote(_) | Notice::Unknown(_) => ("ic warning", "error"),
        Notice::UpdateFailed { offer: false, .. } => ("ic warning", "error"),
        Notice::Restarting(_) => ("ic success", "check"),
        _ => ("ic", "info"),
    };
    // Update and Restart, and the page of the release, of a newer alpha
    let update_actions = move |latest: String, current: String, primary: &'static str| {
        rsx! {
            div { class: "acts",
                button { class: "sh-btn sm", onclick: move |_| open_url(ALPHA_PAGE), "Release page" }
                button { class: "sh-btn sm primary", onclick: move |_| start_update(state, saver, latest.clone(), current.clone()), "{primary}" }
            }
        }
    };
    // The command that updates this uspecsui, to copy, and the page it comes from
    let offer = update_offer();
    let (command, page, page_name) = (offer.0, offer.2, offer.3);
    let is_copied = copied.read().as_ref() == Some(&said);
    let copied_notice = said.clone();
    let actions = rsx! {
        div { class: "acts",
            button {
                class: "sh-btn sm primary",
                onclick: move |_| {
                    copy_text(command);
                    copied.set(Some(copied_notice.clone()));
                },
                if is_copied { "Copied" } else { "Copy command" }
            }
            button { class: "sh-btn sm", onclick: move |_| open_url(page), "{page_name}" }
        }
    };
    rsx! {
        div { class: "sh-notice", role: "status",
            span { class: "{tone}", {icon(shape)} }
            div { class: "msg",
                match said {
                    Notice::Checking => rsx! { div { "Checking for updates…" } },
                    Notice::Latest(current) => rsx! { div { "uspecsui {current} is the latest." } },
                    Notice::AlphaLatest(built) => rsx! { div { "This alpha, built from {built}, is the newest." } },
                    Notice::Local(current) => rsx! { div { "uspecsui {current} is a local build, of no alpha; nothing to check." } },
                    Notice::Failed { from, why } => rsx! { div { "{from} could not be reached: {why}" } },
                    Notice::Refused { from, status } => rsx! { div { "{refusal(from, status)}" } },
                    Notice::Remote(why) => rsx! { div { "Open on Remote: {why}" } },
                    Notice::Unknown(key) => rsx! {
                        div {
                            "The specification has no "
                            span { class: "sh-mono", "{key}" }
                            ", which --open names."
                        }
                    },
                    Notice::Format { product, version } => rsx! {
                        div { "{product} is written in SpecsHub {version}; uspecsui reads {SPECSHUB}, and may miss what is new." }
                        div { class: "sub",
                            span { class: "sh-mono", "{offer.0}" }
                            "{offer.1}"
                        }
                        {actions}
                    },
                    Notice::Newer { latest, current } => rsx! {
                        div { "uspecsui {latest} is out; this is {current}." }
                        div { class: "sub",
                            span { class: "sh-mono", "{UPDATE_COMMAND}" }
                            " updates it, or "
                            span { class: "sh-mono", "npx uspecsui@latest" }
                            " runs it."
                        }
                        {actions}
                    },
                    Notice::AlphaNewer { latest, current } => rsx! {
                        div { "A newer alpha of uspecsui is out, built from {latest}; this one is built from {current}." }
                        {update_actions(latest.clone(), current.clone(), "Update and Restart")}
                    },
                    Notice::Updating { latest, current, step } => rsx! {
                        div { "Installing the alpha built from {latest}…" }
                        div { class: "sh-busy-line" }
                        div { class: "out", "{step}" }
                        // Cancel stops nothing once current changes, UC-14-2b2a2b
                        if !step.starts_with("Pointing") {
                            div { class: "acts",
                                button { class: "sh-btn sm", onclick: move |_| cancel_update(state, latest.clone(), current.clone()), "Cancel" }
                            }
                        }
                    },
                    Notice::UpdateFailed { latest, current, said, lines, offer } => rsx! {
                        div { "{said}" }
                        if !lines.is_empty() {
                            div { class: "out",
                                for line in lines.iter() {
                                    div { "{line}" }
                                }
                            }
                        }
                        if offer {
                            {update_actions(latest.clone(), current.clone(), "Update and Restart")}
                        } else {
                            div { class: "acts",
                                button {
                                    class: "sh-btn sm",
                                    onclick: move |_| {
                                        let mut panel = state.panel;
                                        panel.set(Some(Tab::Output));
                                    },
                                    "Open Log"
                                }
                                button { class: "sh-btn sm primary", onclick: move |_| start_update(state, saver, latest.clone(), current.clone()), "Try Again" }
                            }
                        }
                    },
                    Notice::Restarting(latest) => rsx! { div { "Installed the alpha built from {latest}. Restarting…" } },
                }
            }
            span {
                class: "sh-iconbtn x",
                role: "button",
                title: "Close",
                onclick: move |_| {
                    copied.set(None);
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

    #[test]
    fn channels() {
        assert_eq!(channel_of("0.8.0", Some("abc1234")), Channel::Release);
        assert_eq!(channel_of("0.9.0-alpha", Some("abc1234")), Channel::Alpha("abc1234"));
        assert_eq!(channel_of("0.9.0-alpha", Some(" ")), Channel::Local);
        assert_eq!(channel_of("0.9.0-alpha", None), Channel::Local);
        assert_eq!(channel_of("0.9.0-alpha", Some("dev")), Channel::Local);
        assert_eq!(channel_of("0.9.0-alpha", Some("abc12")), Channel::Local);
        assert_eq!(channel_of("0.9.0-alpha", Some("abc123z")), Channel::Local);
    }

    #[test]
    fn commits() {
        let tag = "2b3f0c9d1e2a3b4c5d6e7f8091a2b3c4d5e6f708";
        assert!(same_commit(tag, tag));
        assert!(same_commit(tag, "2B3F0C9"));
        assert!(!same_commit(tag, "2b3f0c"));
        assert!(!same_commit(tag, "1111111"));
        assert_eq!(short(tag), "2b3f0c9");
    }
}
