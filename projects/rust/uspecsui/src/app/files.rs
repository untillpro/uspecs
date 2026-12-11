//! The folders and the files of projects: each read off the UI thread when it is first shown, kept in `State::files` by its path, and
//! dropped there when the watcher says it changed, so that what shows it reads it again; the pages of a component, a folder, and a
//! file, which shows its text read-only, its first megabyte at most.

use super::*;
use ws::{Component, Project};

/// The full path of a folder or a file of a project, from the root of the project.
pub(super) fn full_path(workspace: &Workspace, project: &Project, path: &str) -> PathBuf {
    ws::join(&ws::join(&workspace.root, &project.root), path)
}

/// Reads what a path holds off the UI thread, once at a time, and keeps it in `State::files`.
fn load(state: State, path: PathBuf, read: impl FnOnce() -> Loaded + Send + 'static) {
    let mut loading = state.loading;
    if loading.peek().contains(&path) {
        return;
    }
    loading.write().insert(path.clone());
    let mut files = state.files;
    // On the root, not the page or the row that asked, so that closing it does not leave the path read for ever
    dioxus::core::spawn_forever(async move {
        let loaded = tokio::task::spawn_blocking(read).await.unwrap_or_else(|error| Loaded::Failed(error.to_string()));
        if let Loaded::Failed(why) = &loaded {
            tracing::warn!("{} was not read: {why}", path.display());
        }
        loading.write().remove(&path);
        files.write().insert(path, loaded);
    });
}

/// Where a folder or a file of a project is, by the name of the project and its path from its root, in the hub as it is now.
fn located(state: State, project: &str, path: &str) -> Option<(PathBuf, PathBuf, Vec<ws::Pattern>)> {
    let hub = state.hub.peek().clone()?;
    let workspace = hub.workspace.as_ref()?;
    let found = workspace.projects.iter().find(|one| one.name == project)?;
    let root = ws::join(&workspace.root, &found.root);
    Some((ws::join(&root, path), root, found.patterns.clone()))
}

/// The entries of a folder of a project, as read so far, and a read of them when there are none, or when they changed; a hook, called
/// before anything returns. Its effect follows the folder asked, as a page or a row kept by Dioxus may be given another, e.g. the
/// preview tab picking the next folder.
pub(super) fn use_listing(state: State, project: &str, dir: &str) -> Option<Loaded> {
    let (name, wanted) = (project.to_string(), dir.to_string());
    use_effect(use_reactive((&name, &wanted), move |(name, wanted)| {
        let _ = state.hub.read();
        let Some((path, root, patterns)) = located(state, &name, &wanted) else { return };
        if !state.files.read().contains_key(&path) {
            let dir = wanted.clone();
            load(state, path, move || match ws::list_dir(&root, &dir, &patterns) {
                Ok(entries) => Loaded::Dir(Arc::new(entries)),
                Err(error) => Loaded::Failed(error.to_string()),
            });
        }
    }));
    let (path, ..) = located(state, project, dir)?;
    state.files.read().get(&path).cloned()
}

/// The text of a file of a project, as read so far, and a read of it when there is none, or when it changed; a hook, as above, its
/// effect following the file asked, as the preview tab gives its page the next file picked.
fn use_text(state: State, project: &str, file: &str) -> Option<Loaded> {
    let (name, wanted) = (project.to_string(), file.to_string());
    use_effect(use_reactive((&name, &wanted), move |(name, wanted)| {
        let _ = state.hub.read();
        let Some((path, ..)) = located(state, &name, &wanted) else { return };
        if !state.files.read().contains_key(&path) {
            let file = path.clone();
            load(state, path, move || match ws::read_file(&file) {
                Ok(text) => {
                    let colored = colored(&file, &text).map(Arc::from);
                    Loaded::File(Arc::new(text), colored)
                }
                Err(error) => Loaded::Failed(error.to_string()),
            });
        }
    }));
    let (path, ..) = located(state, project, file)?;
    state.files.read().get(&path).cloned()
}

/// What is colored of a file at most; a larger one shows plain, as so many spans would slow the page.
const COLORED: usize = 256 * 1024;

/// The families of the tags of the highlighter that the page colors, each a class `hl-<family>`; the others plain.
const FAMILIES: [&str; 12] = ["k", "s", "c", "f", "t", "co", "n", "m", "at", "pr", "tg", "em"];

/// The text of a file colored by its language, found by its name, as HTML, a line each, off the UI thread with the read; none for a
/// language not known, a file not text, or one too large.
fn colored(file: &Path, text: &ws::FileText) -> Option<String> {
    let source = text.text.as_deref().filter(|source| source.len() <= COLORED)?;
    let name = file.file_name()?.to_str()?;
    let language = dioxus_code::Language::detect(name)?;
    let highlighted = dioxus_code::SourceCode::new(language, source).highlight().ok()?;
    let mut lines: Vec<String> = highlighted
        .lines()
        .into_iter()
        .map(|segments| {
            segments
                .into_iter()
                .map(|segment| {
                    let text = escape_html(&segment.text().replace('\r', ""));
                    match segment.tag().map(family).filter(|family| FAMILIES.contains(family)) {
                        Some(family) => format!("<span class=\"hl-{family}\">{text}</span>"),
                        None => text,
                    }
                })
                .collect()
        })
        .collect();
    // As `str::lines` counts them, so that the line numbers match: no line after the last line break
    if source.ends_with('\n') && lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    Some(lines.join("\n"))
}

/// The family of a tag of the highlighter, e.g. `k` of `kf`, a keyword of a function.
fn family(tag: &'static str) -> &'static str {
    arborium_theme::HIGHLIGHTS
        .iter()
        .find(|highlight| highlight.tag == tag)
        .map_or(tag, |highlight| if highlight.parent_tag.is_empty() { highlight.tag } else { highlight.parent_tag })
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// A size, as a person reads it: bytes, KB, or MB.
pub(super) fn size_words(size: u64) -> String {
    match size {
        0..1024 => format!("{size} B"),
        1024..1_048_576 => format!("{} KB", size.div_ceil(1024)),
        _ => format!("{:.1} MB", size as f64 / 1_048_576.0),
    }
}

/// A link to a folder or a file of a project, by its path from the root of the project.
fn entry_link(state: State, project: &str, path: &str, dir: bool, label: &str) -> Element {
    let page = Page::Hub(format!("project/{project}/{}/{path}", if dir { "dir" } else { "file" }));
    let label = if dir { format!("{label}/") } else { label.to_string() };
    rsx! {
        span { class: "fi", {icon(if dir { "folder" } else { "file" })} }
        " "
        a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{label}" }
    }
}

/// The page of a component or of a subsystem: what it does, its project, and its paths, each a link to its folder or its file; and,
/// of a subsystem with a file, its own components and subsystems.
pub(super) fn component_page(state: State, workspace: &Workspace, project: &Project, component: &Component) -> Element {
    let (code, words) = if component.subsystem { ("SUB", "Subsystem") } else { ("CMP", "Component") };
    let file = format!("{}:{}", component.path, component.line);
    let project_page = Page::Hub(format!("project/{}", project.name));
    let name = project.name.clone();
    let paths: Vec<(String, bool)> = component
        .paths
        .iter()
        .map(|path| {
            let path = path.trim_start_matches("./");
            let dir = path.ends_with('/') || full_path(workspace, project, path).is_dir();
            (path.trim_end_matches('/').to_string(), dir)
        })
        .collect();
    let parts: Vec<(String, String, bool)> = component.parts.iter().map(|part| (part.name.clone(), part.what.clone(), part.subsystem)).collect();
    rsx! {
        article {
            div { class: "sh-head",
                div { class: "kindline",
                    span { class: "sh-kind project", "{code}" }
                    span { "{words}" }
                    span { "·" }
                    a { class: "chip", onclick: move |event| state.click(&event, project_page.clone()), "{name}" }
                    span { class: "file", "{file}" }
                }
                h1 { span { "{component.name}" } }
            }
            if !component.what.is_empty() { p { class: "sh-desc", "{component.what}" } }
            dl { class: "sh-fields",
                dt { "Project" }
                dd { "{project.name}" }
                dt { "Paths" }
                dd {
                    if paths.is_empty() { span { class: "muted", "none" } }
                    for (path, dir) in paths.iter() {
                        span { key: "{path}", class: "sh-cpath", {entry_link(state, &project.name, path, *dir, path)} " " }
                    }
                }
            }
            if !parts.is_empty() {
                h2 { class: "sh-sub", "Its components and subsystems" }
                ul { class: "plain",
                    for (part, what, subsystem) in parts {
                        {
                            let page = Page::Hub(format!("project/{}/architecture/{part}", project.name));
                            let code = if subsystem { "SUB" } else { "CMP" };
                            rsx! {
                                li { key: "{part}",
                                    span { class: "sh-kind project", "{code}" }
                                    " "
                                    a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{part}" }
                                    span { class: "muted", " {what}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The head of the page of a folder or of a file: its kind, its project, its path from the root of the workspace, and its name.
fn entry_head(state: State, project: &Project, words: &str, dir: bool, file: &str, name: &str) -> Element {
    let project_page = Page::Hub(format!("project/{}", project.name));
    let project_name = project.name.clone();
    rsx! {
        div { class: "sh-head",
            div { class: "kindline",
                span { class: "fi", {icon(if dir { "folder" } else { "file" })} }
                span { "{words}" }
                span { "·" }
                a { class: "chip", onclick: move |event| state.click(&event, project_page.clone()), "{project_name}" }
                span { class: "file", "{file}" }
            }
            h1 { span { class: "id", "{name}" } }
        }
    }
}

/// The component that a path of a project is of, a link to its page, or none.
fn component_field(state: State, project: &Project, path: &str) -> Element {
    match project.component_of(path) {
        Some(component) => {
            let page = Page::Hub(format!("project/{}/architecture/{}", project.name, component.name));
            let name = component.name.clone();
            rsx! { a { class: "chip", onclick: move |event| state.click(&event, page.clone()), "{name}" } }
        }
        None => rsx! { span { class: "muted", "none" } },
    }
}

/// The page of a folder of a project: its path, the component it is of, and its folders, then its files, each a link to its page,
/// with its component and its size.
#[component]
pub(super) fn DirPage(project: String, dir: String) -> Element {
    let state = use_context::<State>();
    let loaded = use_listing(state, &project, &dir);
    let hub = (*state.hub.read()).clone();
    let Some(workspace) = hub.as_ref().and_then(|hub| hub.workspace.clone()) else { return rsx! {} };
    let Some(found) = workspace.projects.iter().find(|one| one.name == project) else { return rsx! {} };
    let file = format!("{}{}/", found.root, dir);
    let entries: Vec<ws::Entry> = match &loaded {
        Some(Loaded::Dir(entries)) => entries.iter().cloned().collect(),
        _ => Vec::new(),
    };
    rsx! {
        article {
            {entry_head(state, found, "Folder", true, &file, &format!("{dir}/"))}
            dl { class: "sh-fields",
                dt { "Component" }
                dd { {component_field(state, found, &dir)} }
            }
            match loaded {
                None => rsx! { p { class: "sh-desc", "Reading..." } },
                Some(Loaded::Failed(why)) => rsx! { p { class: "sh-desc", "Not read: {why}" } },
                _ => rsx! {
                    table { class: "sh-table",
                        tr { th { "Name" } th { "Component" } th { "Size" } }
                        for entry in entries.iter() {
                            {
                                let path = if dir.is_empty() { entry.name.clone() } else { format!("{dir}/{}", entry.name) };
                                let size = if entry.dir { String::new() } else { size_words(entry.size) };
                                rsx! {
                                    tr { key: "{path}",
                                        td { {entry_link(state, &project, &path, entry.dir, &entry.name)} }
                                        td { {component_field(state, found, &path)} }
                                        td { class: "muted", "{size}" }
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}

/// The page of a file of a project: its path, the component it is of, its size, and its text, read-only, its lines numbered; over
/// 1 MB, a warning and its first megabyte alone; and, when it is not text, a warning and nothing of it.
#[component]
pub(super) fn FilePage(project: String, path: String) -> Element {
    let state = use_context::<State>();
    let loaded = use_text(state, &project, &path);
    let hub = (*state.hub.read()).clone();
    let Some(workspace) = hub.as_ref().and_then(|hub| hub.workspace.clone()) else { return rsx! {} };
    let Some(found) = workspace.projects.iter().find(|one| one.name == project) else { return rsx! {} };
    let file = format!("{}{path}", found.root);
    rsx! {
        article {
            {entry_head(state, found, "File", false, &file, &path)}
            match loaded {
                None => rsx! { p { class: "sh-desc", "Reading..." } },
                Some(Loaded::Failed(why)) => rsx! { p { class: "sh-desc", "Not read: {why}" } },
                Some(Loaded::Dir(_)) => rsx! {},
                Some(Loaded::File(text, colored)) => {
                    let size = size_words(text.size);
                    let lines: Vec<String> = text.text.as_deref().unwrap_or_default().lines().map(str::to_string).collect();
                    let numbers = (1..=lines.len()).map(|number| number.to_string()).collect::<Vec<_>>().join("\n");
                    let body = lines.join("\n");
                    rsx! {
                        dl { class: "sh-fields",
                            dt { "Component" }
                            dd { {component_field(state, found, &path)} }
                            dt { "Size" }
                            dd { "{size}" }
                        }
                        if text.text.is_none() {
                            p { class: "sh-file-warning", {icon("warning")} span { "The file is not text, and nothing of it is shown. Open it in the editor to read it." } }
                        } else {
                            if text.cut {
                                p { class: "sh-file-warning", {icon("warning")} span { "The file is too large: {size}, its first megabyte alone shown. Open it in the editor to read it whole." } }
                            }
                            div { class: "sh-file",
                                pre { class: "gutter", "{numbers}" }
                                match colored {
                                    Some(html) => rsx! { pre { class: "text", dangerous_inner_html: "{html}" } },
                                    None => rsx! { pre { class: "text", "{body}" } },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
