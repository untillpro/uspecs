//! The tab Output of the panel: the log of uspecsui, live.

use super::*;

/// The interval of Output: the lines of this run, of the last hour, of today, or of the 7 days that the log keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Interval {
    ThisRun,
    LastHour,
    Today,
    Week,
}

impl Interval {
    pub(super) const ALL: [(Interval, &'static str); 4] = [(Interval::ThisRun, "This run"), (Interval::LastHour, "Last hour"), (Interval::Today, "Today"), (Interval::Week, "7 days")];
}

/// The levels that Output shows: all, the warnings and the errors, or the errors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Levels {
    All,
    Warnings,
    Errors,
}

impl Levels {
    pub(super) const ALL: [(Levels, &'static str); 3] = [(Levels::All, "All"), (Levels::Warnings, "Warnings"), (Levels::Errors, "Errors")];

    pub(super) fn shows(self, level: &str) -> bool {
        match self {
            Levels::All => true,
            Levels::Warnings => level == "WARN" || level == "ERROR",
            Levels::Errors => level == "ERROR",
        }
    }
}

/// The most lines that Output shows, the newest.
pub(super) const OUTPUT_LINES: usize = 2000;

/// The lines of the log in an interval, the oldest first; those of this run are those of this process since it started.
pub(super) fn read_log(interval: Interval) -> Vec<crate::log::Entry> {
    let since = match interval {
        Interval::ThisRun => crate::log::started().to_string(),
        Interval::LastHour => crate::log::ago(3600),
        Interval::Today => format!("{} 00:00:00.000", crate::log::now().get(..10).unwrap_or_default()),
        Interval::Week => String::new(),
    };
    let mut entries = crate::log::entries(&since);
    if interval == Interval::ThisRun {
        let pid = std::process::id();
        entries.retain(|entry| entry.pid == pid);
    }
    entries
}

/// The tab Output: the log of uspecsui, live, read again every second, over an interval, by its levels, the newest at the end; Copy
/// copies the lines shown, the version and the folder first, for a report.
#[component]
pub(super) fn OutputPanel() -> Element {
    let mut interval = use_signal(|| Interval::ThisRun);
    let mut levels = use_signal(|| Levels::All);
    let mut entries = use_signal(|| read_log(Interval::ThisRun));
    let mut copied = use_signal(|| false);
    use_future(move || async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let read = read_log(*interval.peek());
            if *entries.peek() != read {
                entries.set(read);
            }
        }
    });
    // The end of the log in view, as it grows
    use_effect(move || {
        let _ = entries.read().len();
        let _ = document::eval("setTimeout(() => { const body = document.getElementById('output-body'); if (body) body.scrollTop = body.scrollHeight; }, 30);");
    });
    let this_run = *interval.read() == Interval::ThisRun;
    let shown_levels = *levels.read();
    let all = entries.read().clone();
    let shown: Vec<crate::log::Entry> = all.into_iter().filter(|entry| shown_levels.shows(&entry.level)).collect();
    let shown: Vec<crate::log::Entry> = shown[shown.len().saturating_sub(OUTPUT_LINES)..].to_vec();
    let count = shown.len();
    let text = {
        let root = crate::ROOT.get().map(|root| root.display().to_string()).unwrap_or_default();
        let lines: Vec<String> = shown.iter().map(crate::log::Entry::line).collect();
        format!("uspecsui {}, {root}\n{}", env!("CARGO_PKG_VERSION"), lines.join("\n"))
    };
    let current = *interval.read();
    rsx! {
        div { class: "panel-bar",
            span { class: "panel-title", "Output" }
            span { class: "sh-count", title: "the lines shown", "{count}" }
            for (value, label) in Interval::ALL {
                button {
                    key: "{label}",
                    class: if current == value { "toggle on" } else { "toggle" },
                    onclick: move |_| {
                        interval.set(value);
                        entries.set(read_log(value));
                    },
                    "{label}"
                }
            }
            span { class: "panel-label", "Levels" }
            for (value, label) in Levels::ALL {
                button {
                    key: "{label}",
                    class: if shown_levels == value { "toggle on" } else { "toggle" },
                    onclick: move |_| levels.set(value),
                    "{label}"
                }
            }
            button {
                class: "sh-btn sm",
                title: "Copies the lines shown, the version and the folder first",
                onclick: move |_| {
                    copy_text(&text);
                    copied.set(true);
                },
                if *copied.read() { "Copied" } else { "Copy" }
            }
        }
        div { class: "panel-body output", id: "output-body",
            if shown.is_empty() { p { class: "status", "No line in this interval." } }
            for (at, entry) in shown.into_iter().enumerate() {
                div { key: "{at}", class: "line {entry.level.to_lowercase()}",
                    span { class: "time", "{entry.time}" }
                    if !this_run { span { class: "pid", "pid {entry.pid}" } }
                    span { class: "level", "{entry.level}" }
                    span { class: "msg", "{entry.message}" }
                }
            }
        }
    }
}
