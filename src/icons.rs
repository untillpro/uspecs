//! The line icons of the design system: 16px on a 16px grid, a 1.4px stroke, round caps, in `currentColor`, as its anatomy draws them;
//! and the icon of each folder of a TypePRD specification.

use dioxus::prelude::*;

/// An icon by its name; an unknown name draws nothing.
pub fn icon(name: &str) -> Element {
    let inner = match name {
        "twisty" => r#"<path d="M6 4l4 4-4 4"/>"#,
        "twisty-open" => r#"<path d="M4 6l4 4 4-4"/>"#,
        // A star off is an outline; on, filled
        "star" => r#"<path d="M8 2.2l1.75 3.6 3.95.55-2.85 2.75.7 3.9L8 11.1 4.45 13l.7-3.9L2.3 6.35l3.95-.55Z"/>"#,
        "star-filled" => {
            r#"<path d="M8 2.2l1.75 3.6 3.95.55-2.85 2.75.7 3.9L8 11.1 4.45 13l.7-3.9L2.3 6.35l3.95-.55Z" fill="currentColor"/>"#
        }
        "close" => r#"<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>"#,
        "back" => r#"<path d="M10 3.5 5.5 8l4.5 4.5"/>"#,
        "forward" => r#"<path d="M6 3.5 10.5 8 6 12.5"/>"#,
        "search" => r#"<circle cx="7" cy="7" r="4.3"/><path d="M10.2 10.2 13.8 13.8"/>"#,
        "filter" => r#"<path d="M2.5 3.5h11l-4.3 5v4.3l-2.4 1.2V8.5Z"/>"#,
        "settings" => {
            r#"<path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11"/><circle cx="5.5" cy="4.5" r="1.4" fill="var(--surface)"/><circle cx="10.5" cy="8" r="1.4" fill="var(--surface)"/><circle cx="7" cy="11.5" r="1.4" fill="var(--surface)"/>"#
        }
        "error" => r#"<circle cx="8" cy="8" r="5.8"/><path d="M6 6l4 4M10 6l-4 4"/>"#,
        "question" => r#"<circle cx="8" cy="8" r="5.8"/><path d="M6.4 6.4a1.7 1.7 0 1 1 2.5 1.5c-.6.3-.9.7-.9 1.3"/><path d="M8 11.1v.1"/>"#,
        "check" => r#"<path d="M3 8.5l3 3 7-7"/>"#,
        "plus" => r#"<path d="M8 3v10M3 8h10"/>"#,
        "more" => {
            r#"<circle cx="3.5" cy="8" r=".9" fill="currentColor"/><circle cx="8" cy="8" r=".9" fill="currentColor"/><circle cx="12.5" cy="8" r=".9" fill="currentColor"/>"#
        }
        "folder" => r#"<path d="M2 4.5a1 1 0 0 1 1-1h3l1.5 1.5H13a1 1 0 0 1 1 1V12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1Z"/>"#,
        "origins" => r#"<path d="M3.5 14V2.5"/><path d="M3.5 3h8l-1.8 2.8 1.8 2.7h-8"/>"#,
        "goals" => r#"<circle cx="8" cy="8" r="5.8"/><circle cx="8" cy="8" r="3.2"/><circle cx="8" cy="8" r=".8"/>"#,
        "actors" => {
            r#"<circle cx="6" cy="5.5" r="2.2"/><path d="M1.8 13c.4-2.3 2-3.6 4.2-3.6s3.8 1.3 4.2 3.6"/><path d="M10.5 3.4a2.2 2.2 0 0 1 0 4.2"/><path d="M12 9.6c1.2.5 2 1.6 2.2 3.4"/>"#
        }
        "channels" => r#"<rect x="1.8" y="3" width="8.5" height="6.5" rx="1"/><path d="M4.3 12.5h3.5M6 9.5v3"/><rect x="11" y="5.5" width="3.4" height="7" rx=".8"/>"#,
        "variations" => r#"<path d="M2.5 4.5h3M8.5 4.5h5M2.5 11.5h6M11.5 11.5h2"/><circle cx="7" cy="4.5" r="1.5"/><circle cx="10" cy="11.5" r="1.5"/>"#,
        "model" => r#"<path d="M8 1.8 13.5 4.8v6.4L8 14.2 2.5 11.2V4.8Z"/><path d="M2.5 4.8 8 7.8l5.5-3"/><path d="M8 7.8v6.4"/>"#,
        "normative" => {
            r#"<path d="M8 2v12M5 14h6M3 4.5h10"/><path d="M3 4.5 1.4 8.6a1.7 1.7 0 0 0 3.2 0Z"/><path d="M13 4.5l-1.6 4.1a1.7 1.7 0 0 0 3.2 0Z"/>"#
        }
        "constraints" => r#"<rect x="3" y="7" width="10" height="7" rx="1.2"/><path d="M5.3 7V5a2.7 2.7 0 0 1 5.4 0v2"/>"#,
        "contexts" => {
            r#"<rect x="2" y="2" width="5" height="5" rx="1"/><rect x="9" y="2" width="5" height="5" rx="1"/><rect x="2" y="9" width="5" height="5" rx="1"/><rect x="9" y="9" width="5" height="5" rx="1"/>"#
        }
        "journeys" => r#"<circle cx="4" cy="12.5" r="1.5"/><circle cx="12" cy="3.5" r="1.5"/><path d="M5.5 12.5h5a2 2 0 0 0 0-4h-5a2 2 0 0 1 0-4h5"/>"#,
        "verification" => r#"<circle cx="8" cy="8" r="5.8"/><path d="M5.5 8.2l1.8 1.8 3.3-3.6"/>"#,
        "use-cases" => r#"<circle cx="5" cy="4.5" r="2"/><path d="M1.8 12c.4-2 1.6-3.2 3.2-3.2s2.8 1.2 3.2 3.2"/><path d="M9.5 8h4.5M12 6l2 2-2 2"/>"#,
        _ => "",
    };
    rsx! {
        svg { class: "sh-i", view_box: "0 0 16 16", "aria-hidden": "true", dangerous_inner_html: "{inner}" }
    }
}

/// The icon of a folder of a specification, by its path: a collection of the Product, a collection of a Context, or a topic, which has
/// the plain folder icon.
pub fn folder_icon(path: &str) -> &'static str {
    let last = path.rsplit('/').next().unwrap_or(path);
    let in_context = path.starts_with("contexts/") && path.matches('/').count() == 2;
    match last {
        "uc" if in_context => "use-cases",
        "model" | "verification" if in_context => last_icon(last),
        _ if path.contains('/') => "folder",
        other => last_icon(other),
    }
}

fn last_icon(name: &str) -> &'static str {
    match name {
        "origins" => "origins",
        "goals" => "goals",
        "actors" => "actors",
        "channels" => "channels",
        "variations" => "variations",
        "model" => "model",
        "normative" => "normative",
        "constraints" => "constraints",
        "contexts" => "contexts",
        "journeys" => "journeys",
        "verification" => "verification",
        _ => "folder",
    }
}
