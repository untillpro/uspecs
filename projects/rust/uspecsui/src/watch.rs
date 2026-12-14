//! The products of the hub read off the UI thread, then read again whenever their files change, or a product comes or goes, each hub
//! sent to the UI as a snapshot; each read, and each failure to follow the files, logged.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use notify::{EventKind, RecursiveMode, Watcher};
use tokio::sync::mpsc::UnboundedSender;
use uspecs_model::{Loader, Model, HUB_CONFIG};

use crate::hub::{self, Hub};
use crate::workspace;

/// A burst of changes, such as a checkout or an agent writing many files, is read once it has been quiet this long.
const QUIET: Duration = Duration::from_millis(50);

/// `files` gets the paths that changed, each burst at once, so that the window reads again the folders and the files of a project that it
/// shows.
pub fn run(home: PathBuf, hubs: UnboundedSender<Arc<Hub>>, files: UnboundedSender<Vec<PathBuf>>) {
    let mut loaders: Vec<Loader> = Vec::new();
    if hubs.send(read(&home, &mut loaders)).is_err() {
        return;
    }
    let (events, changes) = mpsc::channel();
    let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
        Ok(event) => {
            let _ = events.send(event);
        }
        Err(error) => tracing::warn!("following the files: {error}"),
    });
    let mut watcher = match watcher {
        Ok(watcher) => watcher,
        Err(error) => {
            tracing::error!("the files are not followed, and the window shows them as they were read: {error}");
            return;
        }
    };
    if let Err(error) = watcher.watch(&home, RecursiveMode::Recursive) {
        tracing::error!("{} is not followed, and the window shows it as it was read: {error}", home.display());
        return;
    }
    while let Ok(first) = changes.recv() {
        let mut relevant = is_relevant(&home, &first);
        let mut changed: Vec<PathBuf> = touched(&first);
        while let Ok(next) = changes.recv_timeout(QUIET) {
            relevant |= is_relevant(&home, &next);
            changed.extend(touched(&next));
        }
        changed.sort();
        changed.dedup();
        if !changed.is_empty() && files.send(changed).is_err() {
            return;
        }
        if relevant && hubs.send(read(&home, &mut loaders)).is_err() {
            return;
        }
    }
}

/// The products of the home as they are now, each read by the loader it had, which reads again only the files that changed; a product
/// that came gets a loader of its own, and the loader of one that went is dropped.
fn read(home: &Path, loaders: &mut Vec<Loader>) -> Arc<Hub> {
    let mut kept: Vec<(Loader, bool)> = Vec::new();
    for folder in hub::products(home) {
        match loaders.iter().position(|loader| loader.root() == folder) {
            Some(at) => kept.push((loaders.swap_remove(at), false)),
            None => kept.push((Loader::new(&folder), true)),
        }
    }
    for gone in loaders.iter() {
        tracing::info!("{} is no longer a product of the hub", gone.root().display());
    }
    let products: Vec<Arc<Model>> = kept
        .iter_mut()
        .map(|(loader, first)| {
            let model = loader.load();
            log_read(&model, *first);
            Arc::new(model)
        })
        .collect();
    *loaders = kept.into_iter().map(|(loader, _)| loader).collect();
    let workspace = workspace::read_workspace(home).map(Arc::new);
    let delivered = crate::hub::delivered(&products);
    Arc::new(Hub { products, workspace, delivered })
}

/// The paths that an event changed, a write or a removal, none under `.git`.
fn touched(event: &notify::Event) -> Vec<PathBuf> {
    if matches!(event.kind, EventKind::Access(_)) {
        return Vec::new();
    }
    event.paths.iter().filter(|path| !path.components().any(|part| part.as_os_str() == ".git")).cloned().collect()
}

/// A line of the log for a read of a product: the first, with the version of its format; a read again, only when files changed.
fn log_read(model: &Model, first: bool) {
    let name = hub::name_of(model);
    let (files, parsed, millis) = (model.stats.files, model.stats.parsed, model.stats.millis);
    let (items, problems) = (model.items.len(), model.problems.len());
    if first {
        let version = model.product.as_ref().and_then(|product| product.specshub.as_deref()).unwrap_or("none");
        tracing::info!("read {name}: {files} files in {millis:.0} ms, {items} items, {problems} problems, SpecsHub {version}");
    } else if parsed > 0 {
        tracing::info!("read {name} again: {parsed} files changed, in {millis:.0} ms, {items} items, {problems} problems");
    }
}

/// A change to a file that the loader reads: not a read, and nothing under a name that starts with a dot, such as `.git` or `.overview.md`;
/// in a specifications hub, only in the folders its config names, or the config itself, so that a build of its code reads nothing again.
fn is_relevant(root: &Path, event: &notify::Event) -> bool {
    let folders: Option<Vec<PathBuf>> = workspace::config_of(root).map(|config| {
        let mut folders: Vec<PathBuf> = config.products.iter().chain(&config.deliverables).chain(&config.projects).map(|folder| root.join(folder)).collect();
        folders.extend(config.library.iter().map(|folder| root.join(folder)));
        folders
    });
    !matches!(event.kind, EventKind::Access(_))
        && event.paths.iter().any(|path| {
            if HUB_CONFIG.iter().any(|config| path.ends_with(config)) {
                return true;
            }
            let within = folders.as_ref().is_none_or(|folders| folders.iter().any(|folder| path.starts_with(folder)));
            within && path.strip_prefix(root).is_ok_and(|rel| !rel.components().any(|part| part.as_os_str().to_string_lossy().starts_with('.')))
        })
}
