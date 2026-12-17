//! What the window shows as it opens and as its page changes: what --open asked for, the row of the page, and the files listed again.

use super::*;

/// The lists of the files of the projects, each a number of its own, so that one that ends after a later one is dropped.
static LISTS: AtomicU64 = AtomicU64::new(0);

/// Lists the folders and the files of the Scope of every project again, off the UI thread, in the scope of the window, which owns the
/// signals it sets.
pub(super) fn reindex(hub: Signal<Option<Arc<Hub>>>, mut file_index: Signal<Option<Arc<search::FileIndex>>>) {
    let Some(workspace) = hub.peek().as_ref().and_then(|hub| hub.workspace.clone()) else {
        file_index.set(None);
        return;
    };
    let list = LISTS.fetch_add(1, Ordering::Relaxed) + 1;
    spawn(async move {
        let Ok(index) = tokio::task::spawn_blocking(move || search::index(&workspace)).await else { return };
        if LISTS.load(Ordering::Relaxed) == list && file_index.peek().as_deref() != Some(&index) {
            file_index.set(Some(Arc::new(index)));
        }
    });
}

/// A key of a folder of a project, `project/<p>/dir/<path>`, which has no page: the Scope of its project, the page shown, and the key
/// itself, whose rows of the tree, down to the component whose path holds the folder, open when the specifications hub is read.
pub(super) fn folder_scope(key: &str) -> Option<(String, String)> {
    let rest = key.strip_prefix("project/")?;
    let (project, _) = rest.split_once("/dir/")?;
    Some((format!("project/{project}/scope"), key.to_string()))
}

/// Opens the tree down to the row of a page, with the rows of `more`, and scrolls it into view after `wait` milliseconds, once it is drawn:
/// the groups down to it, the sections and the kinds of the Library, and the elements of a model over it, closed by a key of their own.
pub(super) fn show_row(state: State, hub: &Hub, page: &Page, more: Vec<String>, wait: u32) {
    let mut expanded = state.expanded;
    let mut shown = reveal(hub, page);
    shown.extend(more);
    let missing: Vec<String> = shown.iter().filter(|key| !expanded.peek().contains(*key)).cloned().collect();
    let closed: Vec<String> = shown.iter().chain(&over_page(hub, page)).map(|key| format!("{CLOSED}{key}")).filter(|key| expanded.peek().contains(key)).collect();
    if !missing.is_empty() || !closed.is_empty() {
        let mut expanded = expanded.write();
        expanded.extend(missing);
        for key in closed {
            expanded.remove(&key);
        }
    }
    let _ = document::eval(&format!("setTimeout(() => document.querySelector('.browser .sh-row.sel')?.scrollIntoView({{ block: 'nearest' }}), {wait});"));
}

/// What --open named, as it was typed, and the tabs that the last run left, with the active one, which show when it is not there.
#[derive(Clone)]
pub(super) struct Named {
    pub(super) key: String,
    pub(super) tabs: Vec<state::EditorTab>,
    pub(super) active: usize,
}

/// Whether what --open named is not in the hub: the page it opened, or, as a folder and a file of a project are read only when shown,
/// the folder or the file.
pub(super) fn unknown(hub: &Hub, key: &str, page: &Page) -> bool {
    let place = hub.workspace.as_ref().and_then(|workspace| workspace.place(key));
    match place {
        Some(ws::Place::Dir(project, path)) | Some(ws::Place::File(project, path)) => !project.matcher.root.join(path).exists(),
        _ => !exists(hub, page),
    }
}
