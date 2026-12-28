//! The line icons of the design system: 16px on a 16px grid, a 1.4px stroke, round caps, in `currentColor`, as its anatomy draws them;
//! and the icon of each folder of a SpecsHub specification.

use dioxus::prelude::*;

/// An icon by its name; an unknown name draws nothing.
pub fn icon(name: &str) -> Element {
    draw(name, "sh-i")
}

/// An icon at 24px, as the Activity Bar has them.
pub fn large_icon(name: &str) -> Element {
    draw(name, "sh-i lg")
}

fn draw(name: &str, class: &str) -> Element {
    let inner = match name {
        "spec-hub" => r#"<path d="M8 2.2 14 5.2 8 8.2 2 5.2Z"/><path d="M2 8.2l6 3 6-3"/><path d="M2 11.2l6 3 6-3"/>"#,
        // The system's own gear, as VS Code has a gear for its Manage menu
        "gear" => {
            r#"<path d="M6.45 3.51L6.88 1.65L9.12 1.65L9.55 3.51L10.08 3.73L11.70 2.72L13.28 4.30L12.27 5.92L12.49 6.45L14.35 6.88L14.35 9.12L12.49 9.55L12.27 10.08L13.28 11.70L11.70 13.28L10.08 12.27L9.55 12.49L9.12 14.35L6.88 14.35L6.45 12.49L5.92 12.27L4.30 13.28L2.72 11.70L3.73 10.08L3.51 9.55L1.65 9.12L1.65 6.88L3.51 6.45L3.73 5.92L2.72 4.30L4.30 2.72L5.92 3.73Z"/><circle cx="8" cy="8" r="2.2"/>"#
        }
        // A file of the scope of a project, and a link of a project to a rule set of the Library
        "file" => r#"<path d="M4 2h5l3 3v8.5a.5.5 0 0 1-.5.5h-7a.5.5 0 0 1-.5-.5Z"/><path d="M9 2v3h3"/>"#,
        "link" => r#"<path d="M6.5 9.5 13 3M8.5 3H13v4.5"/><path d="M11 9.5v3a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-6a1 1 0 0 1 1-1h3"/>"#,
        "info" => r#"<circle cx="8" cy="8" r="6"/><path d="M8 7.3v4M8 4.8v.1"/>"#,
        // A file too large, or no text, on its page
        "warning" => r#"<path d="M8 2.5 14 13H2Z"/><path d="M8 6.5v3M8 11.2v.3"/>"#,
        // A caution, as GitHub marks its alert: an octagon with `!`, for an open question of high severity
        "caution" => r#"<path d="M5.5 2h5L14 5.5v5L10.5 14h-5L2 10.5v-5Z" style="stroke-linejoin:miter"/><path d="M8 5.2v3.6M8 10.9v.3"/>"#,
        "twisty" => r#"<path d="M6 4l4 4-4 4"/>"#,
        "twisty-open" => r#"<path d="M4 6l4 4 4-4"/>"#,
        // A star off is an outline; on, filled
        "star" => r#"<path d="M8 2.2l1.75 3.6 3.95.55-2.85 2.75.7 3.9L8 11.1 4.45 13l.7-3.9L2.3 6.35l3.95-.55Z"/>"#,
        "star-filled" => {
            r#"<path d="M8 2.2l1.75 3.6 3.95.55-2.85 2.75.7 3.9L8 11.1 4.45 13l.7-3.9L2.3 6.35l3.95-.55Z" fill="currentColor"/>"#
        }
        "close" => r#"<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>"#,
        // The identity of an Entity, the key of its fields: a ring, and a blade with two bits
        "key" => r#"<circle cx="5" cy="8" r="2.6"/><path d="M7.6 8h6.4"/><path d="M12 8v2.2"/><path d="M14 8v1.6"/>"#,
        "back" => r#"<path d="M10 3.5 5.5 8l4.5 4.5"/>"#,
        "forward" => r#"<path d="M6 3.5 10.5 8 6 12.5"/>"#,
        // A branch of a repo, as Git draws one: a line, and a branch off it to a commit of its own; a tag, a label with its hole
        "branch" => r#"<circle cx="5" cy="3.8" r="1.5"/><circle cx="5" cy="12.2" r="1.5"/><circle cx="11" cy="5.2" r="1.5"/><path d="M5 5.3v5.4"/><path d="M11 6.7c0 2.6-6 2.2-6 4"/>"#,
        // A pushpin, upright: its head, its body, and its needle, as the pin of a tab pinned
        "pin" => r#"<path d="M5.3 2.5h5.4"/><path d="M6.4 2.5v3.8L4.6 9h6.8L9.6 6.3V2.5"/><path d="M8 9v4.6"/>"#,
        "tag" => r#"<path d="M2.5 2.5h5.2l5.8 5.8-5.2 5.2-5.8-5.8Z"/><circle cx="5.4" cy="5.4" r="1"/>"#,
        "search" => r#"<circle cx="7" cy="7" r="4.3"/><path d="M10.2 10.2 13.8 13.8"/>"#,
        "filter" => r#"<path d="M2.5 3.5h11l-4.3 5v4.3l-2.4 1.2V8.5Z"/>"#,
        "settings" => {
            r#"<path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h11"/><circle cx="5.5" cy="4.5" r="1.4" fill="var(--surface)"/><circle cx="10.5" cy="8" r="1.4" fill="var(--surface)"/><circle cx="7" cy="11.5" r="1.4" fill="var(--surface)"/>"#
        }
        "error" => r#"<circle cx="8" cy="8" r="5.8"/><path d="M6 6l4 4M10 6l-4 4"/>"#,
        "question" => r#"<circle cx="8" cy="8" r="5.8"/><path d="M6.4 6.4a1.7 1.7 0 1 1 2.5 1.5c-.6.3-.9.7-.9 1.3"/><path d="M8 11.1v.1"/>"#,
        "check" => r#"<path d="M3 8.5l3 3 7-7"/>"#,
        // How far a goal, a use case, or a Scenario is implemented: verified, a filled check; implemented, a check in a ring; partly, a
        // half-filled ring; and not, an empty one
        "progress-verified" => r#"<circle cx="8" cy="8" r="6.4" fill="currentColor"/><path d="M5.2 8.3l2 2 3.6-4.3" stroke="var(--canvas)"/>"#,
        "progress-implemented" => r#"<circle cx="8" cy="8" r="6.4"/><path d="M5.2 8.3l2 2 3.6-4.3"/>"#,
        "progress-partly" => r#"<circle cx="8" cy="8" r="6.4"/><path d="M8 1.6a6.4 6.4 0 0 0 0 12.8Z" fill="currentColor"/>"#,
        "progress-open" => r#"<circle cx="8" cy="8" r="6.4"/>"#,
        "plus" => r#"<path d="M8 3v10M3 8h10"/>"#,
        "minus" => r#"<path d="M3 8h10"/>"#,
        // Fit a diagram to its window, as the overlay of a diagram has it
        "fit" => {
            r#"<path d="M2.5 6V3.5a1 1 0 0 1 1-1H6M10 2.5h2.5a1 1 0 0 1 1 1V6M13.5 10v2.5a1 1 0 0 1-1 1H10M6 13.5H3.5a1 1 0 0 1-1-1V10"/>"#
        }
        // Collapse all and Expand all, as VS Code has them in the title of a view: two boxes stacked, a minus on the front one, or a plus
        "collapse-all" => {
            r#"<path d="M4.5 4.5V3a1 1 0 0 1 1-1H13a1 1 0 0 1 1 1v7.5a1 1 0 0 1-1 1h-1.5"/><rect x="2" y="4.5" width="9.5" height="9.5" rx="1"/><path d="M4.5 9.25h4.5"/>"#
        }
        "expand-all" => {
            r#"<path d="M4.5 4.5V3a1 1 0 0 1 1-1H13a1 1 0 0 1 1 1v7.5a1 1 0 0 1-1 1h-1.5"/><rect x="2" y="4.5" width="9.5" height="9.5" rx="1"/><path d="M4.5 9.25h4.5M6.75 7v4.5"/>"#
        }
        "more" => {
            r#"<circle cx="3.5" cy="8" r=".9" fill="currentColor"/><circle cx="8" cy="8" r=".9" fill="currentColor"/><circle cx="12.5" cy="8" r=".9" fill="currentColor"/>"#
        }
        "folder" => r#"<path d="M2 4.5a1 1 0 0 1 1-1h3l1.5 1.5H13a1 1 0 0 1 1 1V12a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1Z"/>"#,
        // A repository of the projects of a hub: a book with its ribbon, as GitHub and VS Code draw one
        "repository" => {
            r#"<path d="M12.5 11.5H5A1.5 1.5 0 0 0 3.5 13V3.5A1.5 1.5 0 0 1 5 2h7.5v12H10"/><path d="M3.5 13A1.2 1.2 0 0 0 4.7 14H5.5"/><path d="M5.8 11.5v4l1.1-.9 1.1.9v-4"/>"#
        }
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
        // Knowledge, the facts that the product relies on: an open book
        "knowledge" => r#"<path d="M8 4.2C6.4 3 4.4 2.8 2 3.4v9.4c2.4-.6 4.4-.4 6 .8 1.6-1.2 3.6-1.4 6-.8V3.4c-2.4-.6-4.4-.4-6 .8Z"/><path d="M8 4.2v9.4"/>"#,
        "contexts" => {
            r#"<rect x="2" y="2" width="5" height="5" rx="1"/><rect x="9" y="2" width="5" height="5" rx="1"/><rect x="2" y="9" width="5" height="5" rx="1"/><rect x="9" y="9" width="5" height="5" rx="1"/>"#
        }
        "journeys" => r#"<circle cx="4" cy="12.5" r="1.5"/><circle cx="12" cy="3.5" r="1.5"/><path d="M5.5 12.5h5a2 2 0 0 0 0-4h-5a2 2 0 0 1 0-4h5"/>"#,
        "verification" => r#"<circle cx="8" cy="8" r="5.8"/><path d="M5.5 8.2l1.8 1.8 3.3-3.6"/>"#,
        "use-cases" => r#"<circle cx="5" cy="4.5" r="2"/><path d="M1.8 12c.4-2 1.6-3.2 3.2-3.2s2.8 1.2 3.2 3.2"/><path d="M9.5 8h4.5M12 6l2 2-2 2"/>"#,
        // The design of a product: a pen nib; a design system, a palette; its components, shapes; the folder of a channel, a window;
        // its interaction contexts, two screens
        "design" => r#"<path d="M5 2.5h6l1.8 4.3L8 13.8 3.2 6.8Z"/><path d="M8 13.8V8.6"/><circle cx="8" cy="7.4" r="1.2"/>"#,
        "design-system" => {
            r#"<path d="M8 2a6 6 0 1 0 0 12c1 0 1.6-.6 1.6-1.4 0-.9-.8-1.2-.8-2 0-.8.7-1.3 1.6-1.3H12a2 2 0 0 0 2-2C14 4.4 11.3 2 8 2Z"/><circle cx="5" cy="7.3" r=".8"/><circle cx="7.4" cy="4.9" r=".8"/><circle cx="10.6" cy="5.3" r=".8"/>"#
        }
        "components" => {
            r#"<rect x="2.2" y="2.2" width="5" height="5" rx="1"/><circle cx="11.3" cy="4.7" r="2.5"/><path d="M4.7 8.8 7.2 13.5H2.2Z"/><rect x="8.8" y="8.8" width="5" height="5" rx="1.2"/>"#
        }
        "window" => r#"<rect x="2" y="2.5" width="12" height="11" rx="1.2"/><path d="M2 5.5h12"/>"#,
        "interactions" => r#"<rect x="4.5" y="2" width="9.5" height="8" rx="1"/><path d="M2 5v7.5a1 1 0 0 0 1 1h8.5"/>"#,
        // A page that opens in a window of its own: a window, and an arrow out of it
        "popout" => r#"<path d="M7 3.5H3.5a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1V9"/><path d="M9.5 2.5h4v4M13.5 2.5 8 8"/>"#,
        // An item that departs from a source, as it states: not equal
        "contradicts" => r#"<path d="M3 6h10M3 10h10M11 2.8 5 13.2"/>"#,
        _ => "",
    };
    rsx! {
        svg { class: "{class}", view_box: "0 0 16 16", "aria-hidden": "true", dangerous_inner_html: "{inner}" }
    }
}

/// The icon of a folder of a specification, by its path: a collection of the Product, a collection of a Context, a folder of the design,
/// or a subfolder or a group of the items of a folder, which have the plain folder icon.
pub fn folder_icon(path: &str) -> &'static str {
    let last = path.rsplit('/').next().unwrap_or(path);
    let in_context = path.starts_with("contexts/") && path.matches('/').count() == 2;
    if let Some(design) = path.strip_prefix("design/") {
        return design_icon(design);
    }
    match last {
        "uc" if in_context => "use-cases",
        "model" | "verification" if in_context => last_icon(last),
        _ if path.contains('/') => "folder",
        other => last_icon(other),
    }
}

/// The icon of a folder of the design, by its path in `design/`: a design system, its components, the channels, the folder of a channel
/// design, by the ID of its channel, a group of them, by its path in kebab-case, and its interaction contexts.
fn design_icon(path: &str) -> &'static str {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["ds", "components"] | ["ds", _, "components"] | ["channels", _, "ds", "components"] => "components",
        ["ds"] | ["ds", _] | ["channels", _, "ds"] => "design-system",
        ["channels"] => "channels",
        ["channels", channel] if channel.starts_with(|first: char| first.is_ascii_uppercase()) => "window",
        ["channels", _, "ic"] => "interactions",
        _ => "folder",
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
        "knowledge" => "knowledge",
        "contexts" => "contexts",
        "journeys" => "journeys",
        "verification" => "verification",
        "design" => "design",
        _ => "folder",
    }
}
