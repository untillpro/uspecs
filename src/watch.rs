//! The products of the hub read off the UI thread, then read again whenever their files change, or a product comes or goes, each hub
//! sent to the UI as a snapshot.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use notify::{EventKind, RecursiveMode, Watcher};
use tokio::sync::mpsc::UnboundedSender;
use uspecs_model::Loader;

use crate::hub::{self, Hub};

/// A burst of changes, such as a checkout or an agent writing many files, is read once it has been quiet this long.
const QUIET: Duration = Duration::from_millis(50);

pub fn run(home: PathBuf, hubs: UnboundedSender<Arc<Hub>>) {
    let mut loaders: Vec<Loader> = Vec::new();
    if hubs.send(read(&home, &mut loaders)).is_err() {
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
    if watcher.watch(&home, RecursiveMode::Recursive).is_err() {
        return;
    }
    while let Ok(first) = changes.recv() {
        let mut relevant = is_relevant(&home, &first);
        while let Ok(next) = changes.recv_timeout(QUIET) {
            relevant |= is_relevant(&home, &next);
        }
        if relevant && hubs.send(read(&home, &mut loaders)).is_err() {
            return;
        }
    }
}

/// The products of the home as they are now, each read by the loader it had, which reads again only the files that changed; a product
/// that came gets a loader of its own, and the loader of one that went is dropped.
fn read(home: &Path, loaders: &mut Vec<Loader>) -> Arc<Hub> {
    let mut kept: Vec<Loader> = hub::products(home)
        .into_iter()
        .map(|folder| match loaders.iter().position(|loader| loader.root() == folder) {
            Some(at) => loaders.swap_remove(at),
            None => Loader::new(&folder),
        })
        .collect();
    let products = kept.iter_mut().map(|loader| Arc::new(loader.load())).collect();
    *loaders = kept;
    Arc::new(Hub { products })
}

/// A change to a file that the loader reads: not a read, and nothing under a name that starts with a dot, such as `.git` or `.overview.md`.
fn is_relevant(root: &Path, event: &notify::Event) -> bool {
    !matches!(event.kind, EventKind::Access(_))
        && event.paths.iter().any(|path| {
            path.strip_prefix(root).is_ok_and(|rel| !rel.components().any(|part| part.as_os_str().to_string_lossy().starts_with('.')))
        })
}
