//! The specification read off the UI thread, then read again whenever its files change, each model sent to the UI as a snapshot.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use notify::{EventKind, RecursiveMode, Watcher};
use tokio::sync::mpsc::UnboundedSender;
use uspecs_model::{Loader, Model};

/// A burst of changes, such as a checkout or an agent writing many files, is read once it has been quiet this long.
const QUIET: Duration = Duration::from_millis(50);

pub fn run(root: PathBuf, models: UnboundedSender<Arc<Model>>) {
    let mut loader = Loader::new(&root);
    if models.send(Arc::new(loader.load())).is_err() {
        return;
    }
    let (events, changes) = mpsc::channel();
    let Ok(mut watcher) = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if let Ok(event) = event {
            let _ = events.send(event);
        }
    }) else {
        return;
    };
    if watcher.watch(&root, RecursiveMode::Recursive).is_err() {
        return;
    }
    while let Ok(first) = changes.recv() {
        let mut relevant = is_relevant(&root, &first);
        while let Ok(next) = changes.recv_timeout(QUIET) {
            relevant |= is_relevant(&root, &next);
        }
        if relevant && models.send(Arc::new(loader.load())).is_err() {
            return;
        }
    }
}

/// A change to a file that the loader reads: not a read, and nothing under a name that starts with a dot, such as `.git` or `.overview.md`.
fn is_relevant(root: &Path, event: &notify::Event) -> bool {
    !matches!(event.kind, EventKind::Access(_))
        && event.paths.iter().any(|path| {
            path.strip_prefix(root).is_ok_and(|rel| !rel.components().any(|part| part.as_os_str().to_string_lossy().starts_with('.')))
        })
}
