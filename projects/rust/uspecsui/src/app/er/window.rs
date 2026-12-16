//! The ER diagram of a model in a window of its own beside the main one, one per model: its filter, its zoom, and what its colours mean. A
//! window of the app has a DOM and signals of its own, so the two windows tell each other by channels: the main one the diagram as the
//! specification changes, the look as the settings do, and the filter of the page, as it opens the window again; and this one the page that
//! a click on a box asks for.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use dioxus::desktop::{Config, DesktopService, WindowBuilder};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use super::*;

/// What the main window tells the window of a diagram; no diagram, when its model is gone, or has no entity any more.
enum News {
    Diagram(Option<Graph>),
    Settings(Settings),
    Filter(String),
}

/// A window of a diagram: the window, once it has started; where it hears the news; and the diagram that it was told last.
struct Opened {
    window: Option<Weak<DesktopService>>,
    news: UnboundedSender<News>,
    graph: Option<Graph>,
}

thread_local! {
    /// The windows open, by the key of the page of their model.
    static WINDOWS: RefCell<HashMap<String, Opened>> = RefCell::new(HashMap::new());
    /// Where the windows tell the main one what a click on a box asks for.
    static PICKED: RefCell<Option<UnboundedSender<Asked>>> = const { RefCell::new(None) };
}

/// Opens the ER diagram of a model in its window, with the filter of its page, or brings the window that shows it to the front, with that
/// filter.
pub(in crate::app) fn open(state: State, key: &str) {
    let filter = state.er_filters.peek().get(key).cloned().unwrap_or_default();
    let told = WINDOWS.with(|windows| windows.borrow().get(key).filter(|opened| opened.news.send(News::Filter(filter.clone())).is_ok()).map(|opened| opened.window.clone()));
    match told {
        // Being opened
        Some(None) => return,
        Some(Some(window)) => {
            if let Some(window) = window.upgrade() {
                window.set_minimized(false);
                window.set_focus();
                return;
            }
        }
        None => {}
    }
    let Some(graph) = state.hub.peek().as_ref().and_then(|hub| Graph::at(hub, key)) else { return };
    let (news, inbox) = unbounded_channel();
    let title = format!("{} · ER diagram · {}", graph.of, crate::profile::app_name());
    let dom = VirtualDom::new_with_props(diagram_window, WindowProps { key: key.to_string(), graph: graph.clone(), filter, zoom: state.settings.peek().zoom, inbox: Rc::new(RefCell::new(Some(inbox))) });
    WINDOWS.with(|windows| windows.borrow_mut().insert(key.to_string(), Opened { window: None, news, graph: Some(graph) }));
    let config = Config::new()
        .with_window(WindowBuilder::new().with_title(title).with_inner_size(LogicalSize::new(900.0, 700.0)))
        .with_data_directory(crate::profile::webview_dir())
        .with_custom_index(crate::index(*state.settings.peek()))
        .with_menu(None);
    // It tells its own window as it starts
    drop(dioxus::desktop::window().new_window(dom, config));
}

/// Takes the window that a diagram starts in; the main window closed meanwhile, it closes too.
fn started(key: &str) {
    let window = dioxus::desktop::window();
    let wanted = WINDOWS.with(|windows| windows.borrow_mut().get_mut(key).map(|opened| opened.window = Some(Rc::downgrade(&window))).is_some());
    if !wanted {
        window.close();
    }
}

/// Closes every window of a diagram, as the main window closes, so that none keeps the app running alone.
pub(in crate::app) fn close_all() {
    let open: Vec<Rc<DesktopService>> = WINDOWS.with(|windows| windows.borrow_mut().drain().filter_map(|(_, opened)| opened.window?.upgrade()).collect());
    for window in open {
        window.close();
    }
}

/// The ER diagrams in the main window: a click on a box, of a preview or of a window, opens its page; and the windows open told of the diagram and of the look as they change.
pub(in crate::app) fn use_er(state: State) {
    let pick = move |asked: Asked| match asked {
        Asked::Page { key, regular } => state.open_as(Page::Item(key), 0.0, if regular { Opening::Regular } else { Opening::Preview }),
        Asked::Zoom(step) => zoom_by(state, step),
    };
    use_er_script(pick);
    use_hook(move || {
        let (sender, mut picked) = unbounded_channel();
        PICKED.with(|to| to.replace(Some(sender)));
        spawn(async move {
            while let Some(asked) = picked.recv().await {
                // Seen where it is, the window of the diagram still in front
                let window = dioxus::desktop::window();
                if matches!(asked, Asked::Page { .. }) && window.is_minimized() {
                    window.set_minimized(false);
                }
                pick(asked);
            }
        });
    });
    use_effect(move || {
        let settings = *state.settings.read();
        let Some(hub) = state.hub.read().clone() else { return };
        WINDOWS.with(|windows| {
            // A window closed hears nothing
            windows.borrow_mut().retain(|key, opened| {
                let graph = Graph::at(&hub, key);
                if graph != opened.graph {
                    opened.graph = graph.clone();
                    let _ = opened.news.send(News::Diagram(graph));
                }
                opened.news.send(News::Settings(settings)).is_ok()
            });
        });
    });
}

/// Asks the main window for something.
fn ask_main(asked: Asked) {
    PICKED.with(|to| {
        if let Some(to) = to.borrow().as_ref() {
            let _ = to.send(asked);
        }
    });
}

#[derive(Clone)]
struct WindowProps {
    /// The key of the page of its model.
    key: String,
    graph: Graph,
    filter: String,
    zoom: Zoom,
    /// Taken by the window as it starts.
    inbox: Rc<RefCell<Option<UnboundedReceiver<News>>>>,
}

/// The window of a diagram, whole.
fn diagram_window(props: WindowProps) -> Element {
    let mut graph = use_signal(|| Some(props.graph.clone()));
    let mut text = use_signal(|| props.filter.clone());
    serve_mermaid();
    use_er_script(ask_main);
    let mut zoom = use_signal(|| props.zoom);
    let asked = use_zoom_input(|step| ask_main(Asked::Zoom(step)));
    use_hook(|| {
        started(&props.key);
        zoom_window(props.zoom);
        let inbox = props.inbox.take();
        spawn(async move {
            let Some(mut inbox) = inbox else { return };
            while let Some(news) = inbox.recv().await {
                match news {
                    News::Diagram(next) => graph.set(next),
                    News::Settings(settings) => {
                        let _ = document::eval(&settings.apply_script());
                        zoom_window(settings.zoom);
                        zoom.set(settings.zoom);
                    }
                    News::Filter(next) => {
                        set_filter(&next);
                        text.set(next);
                    }
                }
            }
        });
    });
    // With its model gone, its own name and no box
    let shown = graph.read().clone().unwrap_or_else(|| Graph { entities: Vec::new(), links: Vec::new(), ..props.graph.clone() });
    let typed = text.read().clone();
    let drawn = if shown.entities.is_empty() { EMPTY.to_string() } else { shown.drawn(&typed) };
    rsx! {
        ZoomBubble { zoom, asked, on_step: |step| ask_main(Asked::Zoom(step)) }
        div { class: "sh-er window",
            div { class: "sh-er-bar",
                ErFilter { text: typed.clone(), counts: shown.counts(&typed), on_text: move |next| text.set(next) }
                {zoom_tools(|name, key| format!("{name} ({key})"))}
            }
            div { class: "sh-er-view", "data-er": "{drawn}" }
            div { class: "sh-er-foot",
                span { i {} "{shown.of}" }
                span { i { class: "other" } "another Context" }
                span { i { class: "hit" } "matches the filter" }
            }
        }
    }
}

/// What the script draws of a model that is gone, or has no entity any more.
const EMPTY: &str = r#"{"source":"","boxes":[],"whole":true,"note":"The model has no entity any more"}"#;
