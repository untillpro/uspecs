//! A page that the checker writes in a specification, the anatomy of an interaction context or the navigation map of a channel, in a
//! window of its own beside the main one: the page and the files it loads served from the specifications hub of the product, so that it works as
//! it does in a browser, the design systems of the Library it links included, its parts named under the mouse; loaded again as a file of
//! the design changes.
//!
//! Served under the protocol `anatomy` of the window, and not under `dioxus`, the protocol of the app: dioxus allows one navigation to a
//! URL of its own per window, the page of the window itself, and cancels the rest, so the frame of the page, a navigation of its own,
//! never loads. On Windows no handler of dioxus sees the frame at all, as WebView2 tells of a navigation of a frame apart from one of the
//! window, and wry listens for the one of the window alone; on macOS WKWebView tells of both as one, so the frame was cancelled and the
//! window stayed white.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::{Duration, SystemTime};

use dioxus::desktop::wry::http::Response;
use dioxus::desktop::{DesktopService, LogicalSize, WindowBuilder};
use dioxus::prelude::*;

thread_local! {
    /// The windows open, by the page they show, so that a page opens in one window at most.
    static WINDOWS: RefCell<HashMap<PathBuf, Weak<DesktopService>>> = RefCell::new(HashMap::new());
    /// How large they show the page, 1 as it is.
    static ZOOM: Cell<f64> = const { Cell::new(1.0) };
    /// Whether the main window is closed.
    static CLOSED: Cell<bool> = const { Cell::new(false) };
}

/// Opens a page of the folder of a product, by its path in it, and what follows `#`, such as the named drawing that an anatomy opens at,
/// in a window of its own, or brings the window that shows the page to the front.
pub fn open(root: &Path, page: &str, title: &str) {
    let (page, fragment) = page.split_once('#').map_or((page, String::new()), |(page, fragment)| (page, format!("#{fragment}")));
    let key = root.join(page);
    if let Some(window) = WINDOWS.with(|windows| windows.borrow().get(&key).and_then(Weak::upgrade)) {
        window.set_minimized(false);
        window.set_focus();
        return;
    }
    let served = workspace_of(root);
    let page = served_page(root, &served, page);
    let props = PageWindowProps { opened: key, root: root.to_path_buf(), page, fragment };
    let dom = VirtualDom::new_with_props(PageWindow, props);
    let window = WindowBuilder::new().with_title(format!("{title} · {}", crate::profile::app_name())).with_inner_size(LogicalSize::new(1200.0, 860.0));
    let config = crate::inspect::window_config(window).with_custom_protocol("anatomy", move |_webview, request| respond(&served, request.uri().path()));
    // It tells its own window as it starts
    drop(dioxus::desktop::window().new_window(dom, config));
}

/// Takes the window that a page starts in, zoomed as the main one; the main window closed meanwhile, it closes too.
fn started(key: PathBuf) {
    let window = dioxus::desktop::window();
    if CLOSED.get() {
        window.close();
        return;
    }
    zoom(&window);
    WINDOWS.with(|windows| windows.borrow_mut().insert(key, Rc::downgrade(&window)));
}

/// Zooms every window of a page, and those opened later, as the main window is.
pub fn zoom_all(scale: f64) {
    ZOOM.set(scale);
    WINDOWS.with(|windows| windows.borrow().values().filter_map(Weak::upgrade).for_each(|window| zoom(&window)));
}

fn zoom(window: &DesktopService) {
    if let Err(error) = window.webview.zoom(ZOOM.get()) {
        tracing::error!("the window of a page was not zoomed: {error}");
    }
}

/// Closes every window of a page, as the main window closes, so that none keeps the app running alone.
pub fn close_all() {
    CLOSED.set(true);
    let open: Vec<Rc<DesktopService>> = WINDOWS.with(|windows| windows.borrow_mut().drain().filter_map(|(_, window)| window.upgrade()).collect());
    for window in open {
        window.close();
    }
}

/// Where the pages are served: the protocol is the scheme of the URL, except on Windows, where wry serves a protocol of its own over
/// http, as `http://{protocol}.{host}/`, since WebView2 loads no scheme but http and https.
#[cfg(windows)]
const SERVED: &str = "http://anatomy.localhost";
#[cfg(not(windows))]
const SERVED: &str = "anatomy://localhost";

/// The page in a frame that fills the window, `page` its path in the specifications hub, served by the protocol `anatomy` from the specifications hub, so
/// that the paths in it, such as `../../../ds/tokens.css` or `../../../../../../library/design-systems/<name>/tokens.css`, find their
/// files; drawn again as a file of the design of the product, `root`, changes.
#[component]
fn PageWindow(opened: PathBuf, root: PathBuf, page: String, fragment: String) -> Element {
    use_hook(move || started(opened));
    crate::inspect::use_f12();
    let mut version = use_signal(|| 0u64);
    use_future(move || {
        let design = root.join("design");
        async move {
            let mut last = latest(&design);
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let now = latest(&design);
                if now != last {
                    last = now;
                    *version.write() += 1;
                }
            }
        }
    });
    rsx! {
        iframe { title: "{page}", src: "{SERVED}/{page}?v={version}{fragment}", style: "position: fixed; inset: 0; width: 100%; height: 100%; border: 0; background: #fff" }
    }
}

/// The specifications hub of a product, the nearest folder above it that holds `.specshub/hub.yml`, or `.uspecs/specshub.yml` before 0.24, as the Library
/// is found from; the folder of the product itself when none does.
fn workspace_of(root: &Path) -> PathBuf {
    root.ancestors().find(|folder| uspecs_model::hub_config(folder).is_some()).unwrap_or(root).to_path_buf()
}

/// The path in the specifications hub of a page of the product, by `/`.
fn served_page(root: &Path, workspace: &Path, page: &str) -> String {
    let product: Vec<String> = root
        .strip_prefix(workspace)
        .map(|relative| relative.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    product.into_iter().chain(std::iter::once(page.to_string())).collect::<Vec<_>>().join("/")
}

/// The response to a request under the protocol `anatomy`: the file of the specifications hub that it asks for, or 404; a page with
/// `INSPECT` at its end, as its frame hears its own clicks and keys.
fn respond(root: &Path, uri: &str) -> Response<Cow<'static, [u8]>> {
    let built = match served_file(root, uri) {
        Some((mut bytes, kind)) => {
            if kind.starts_with("text/html") {
                bytes.extend_from_slice(crate::inspect::INSPECT.as_bytes());
            }
            Response::builder().header("Content-Type", kind).header("Cache-Control", "no-store").body(Cow::Owned(bytes))
        }
        None => Response::builder().status(404).body(Cow::Owned(Vec::new())),
    };
    built.unwrap_or_else(|_| Response::new(Cow::Owned(Vec::new())))
}

/// The file of the specifications hub that a request asks for, with its type; none outside it.
fn served_file(root: &Path, uri: &str) -> Option<(Vec<u8>, &'static str)> {
    let rest = uri.trim_start_matches('/').replace("%20", " ");
    let relative = Path::new(&rest);
    if !relative.components().all(|part| matches!(part, Component::Normal(_))) {
        return None;
    }
    let file = root.join(relative);
    let bytes = std::fs::read(&file).ok()?;
    Some((bytes, content_type(&file)))
}

fn content_type(file: &Path) -> &'static str {
    match file.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        _ => "application/octet-stream",
    }
}

/// The time of the file changed last in a folder and its subfolders, which tells when the page needs loading again.
fn latest(folder: &Path) -> Option<SystemTime> {
    let mut newest: Option<SystemTime> = None;
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let time = if kind.is_dir() { latest(&entry.path()) } else { entry.metadata().and_then(|meta| meta.modified()).ok() };
        newest = newest.max(time);
    }
    newest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn served() {
        let root = std::env::temp_dir().join("uspecsui-anatomy-served");
        let page = root.join("design/channels/Window/ic");
        std::fs::create_dir_all(&page).expect("the folder");
        std::fs::write(page.join("An Anatomy.html"), b"<!doctype html>").expect("the page");

        // The path of the URL, which the protocol of the window carries whole, and no prefix of its own to strip
        let (bytes, kind) = served_file(&root, "/design/channels/Window/ic/An%20Anatomy.html").expect("the page");
        assert_eq!(bytes, b"<!doctype html>");
        assert_eq!(kind, "text/html; charset=utf-8");
        let response = respond(&root, "/design/channels/Window/ic/An%20Anatomy.html");
        assert_eq!(response.status(), 200);
        assert_eq!(response.body().as_ref(), format!("<!doctype html>{}", crate::inspect::INSPECT).as_bytes());

        // Nothing outside the folder of the product, and nothing that is not there
        assert_eq!(served_file(&root, "/../../etc/passwd"), None);
        assert_eq!(served_file(&root, "/design/channels/Window/ic/None.html"), None);
        assert_eq!(respond(&root, "/../../etc/passwd").status(), 404);

        std::fs::remove_dir_all(&root).expect("the folder gone");
    }

    #[test]
    fn workspace() {
        let root = std::env::temp_dir().join("uspecsui-anatomy-workspace");
        let product = root.join("specs/products/shop");
        let library = root.join("specs/library/design-systems/shop");
        std::fs::create_dir_all(product.join("design")).expect("the product");
        std::fs::create_dir_all(&library).expect("the library");
        std::fs::create_dir_all(root.join(".specshub")).expect("the config folder");
        std::fs::write(library.join("tokens.css"), b":root{}").expect("the tokens");

        // A product with no specifications hub is served alone
        assert_eq!(workspace_of(&product), product);
        assert_eq!(served_page(&product, &product, "design/channels/Web/index.html"), "design/channels/Web/index.html");

        // A hub before 0.24, by `.uspecs/specshub.yml`, until `uspecs.py fix` moves it
        std::fs::create_dir_all(root.join(".uspecs")).expect("the old config folder");
        std::fs::write(root.join(".uspecs/specshub.yml"), b"library: specs/library").expect("the old config");
        assert_eq!(workspace_of(&product), root);
        std::fs::remove_dir_all(root.join(".uspecs")).expect("the old config gone");

        // In a hub, the page by its path in it, and the Library that it links served too
        std::fs::write(root.join(".specshub/hub.yml"), b"library: specs/library").expect("the config");
        let workspace = workspace_of(&product);
        assert_eq!(workspace, root);
        assert_eq!(served_page(&product, &workspace, "design/channels/Web/index.html"), "specs/products/shop/design/channels/Web/index.html");
        assert!(served_file(&workspace, "/specs/library/design-systems/shop/tokens.css").is_some());

        std::fs::remove_dir_all(&root).expect("the folder gone");
    }
}
