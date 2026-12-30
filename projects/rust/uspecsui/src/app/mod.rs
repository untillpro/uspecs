//! The window: the model browser on the left, with every product of the hub, and the page of the selected item on the right, with
//! what it links and what links it.
//!
//! The UI only reads snapshots of the hub that `watch` sends; nothing here reads a file. A page, a star, a workset, and a group of the
//! tree name their product first, `shop:UC-3`, and the pages of a product are drawn from its model alone.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use dioxus::desktop::tao;
use dioxus::desktop::tao::dpi::PhysicalPosition;
use dioxus::core::Task;
use dioxus::desktop::{use_wry_event_handler, LogicalSize, WindowEvent};
use dioxus::html::input_data::MouseButton;
use dioxus::html::point_interaction::{InteractionElementOffset, InteractionLocation, PointerInteraction};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use uspecs_model::text::{self, segments, todo as parse_todo, Segment, Todo};
use uspecs_model::{natural, version_key, Bullet, Container, Design, DesignOf, Drawing, Item, Kind, Layout, Model, SPECSHUB};

use crate::hub::{self, key_of, name_of, Hub};
use crate::icons::{folder_icon, icon, large_icon};
use crate::inspect::INSPECT;
use crate::settings::{self, Appearance, FolderIcons, Look, Settings, Zoom};
use crate::state::{self, Place};
use crate::search;
use crate::workspace::{self as ws, Workspace};

mod bars;
mod body;
mod components;
mod contradictions;
mod controls;
mod diagrams;
mod drawing;
mod er;
mod glossary;
mod gone;
mod hubpages;
mod hubtree;
mod files;
mod find;
mod links;
mod menus;
mod pages;
mod panel;
mod places;
mod progress;
mod question;
mod saved;
mod sections;
mod session;
mod shown;
mod tabs;
mod tree;
mod usecase;
mod window;
mod worksets;
mod zoom;

use bars::*;
use body::*;
use components::*;
use contradictions::*;
use controls::*;
use diagrams::*;
use drawing::*;
use er::*;
use files::*;
use glossary::*;
use gone::*;
use hubpages::*;
use hubtree::*;
use links::*;
use menus::*;
use pages::*;
use panel::*;
use places::*;
use progress::*;
use question::*;
use saved::*;
use sections::*;
use session::*;
use shown::*;
use tabs::*;
use tree::*;
use usecase::*;
use worksets::*;
use zoom::*;

pub use window::App;

/// The tokens, the type, and the components of the design system, then the layout of the app on them, in the head of the page; the
/// layout in its parts, joined in this order, which is that of its cascade.
pub const TOKENS: &str = include_str!("../uspecsui.css");
pub const CSS: &str = concat!(
    include_str!("../style/shell.css"),
    include_str!("../style/tree.css"),
    include_str!("../style/page.css"),
    include_str!("../style/item.css"),
    include_str!("../style/progress.css"),
    include_str!("../style/panel.css"),
    include_str!("../style/glossary.css"),
    include_str!("../style/workspace.css"),
    include_str!("../style/er.css"),
    include_str!("../style/question.css"),
    include_str!("../style/components.css"),
);

/// What the right side shows: the Product page of a product, by its name, the first for an empty name; an item by its key, `shop:UC-3`;
/// or a folder, a group, or a Feature by its product and its path, `shop:actors/guests` or `shop:normative/pos`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    Product(String),
    Item(String),
    Collection(String),
    /// A page of the specifications hub, by its place in it, e.g. `library/code-rules/python#CR-2` or `project/uspecs3/architecture`.
    Hub(String),
}

impl Default for Page {
    fn default() -> Self {
        Page::Product(String::new())
    }
}

/// A page as the state keeps it: `{"product": "shop"}`; anything else, such as `"product"`, as a build of one product kept the Product
/// page, is the Product page of the first product.
impl<'de> Deserialize<'de> for Page {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "lowercase")]
        enum Kept {
            Product(String),
            Item(String),
            Collection(String),
            Hub(String),
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Either {
            Now(Kept),
            Before(serde::de::IgnoredAny),
        }
        Ok(match Either::deserialize(deserializer)? {
            Either::Before(_) => Page::Product(String::new()),
            Either::Now(Kept::Product(name)) => Page::Product(name),
            Either::Now(Kept::Item(key)) => Page::Item(key),
            Either::Now(Kept::Collection(key)) => Page::Collection(key),
            Either::Now(Kept::Hub(key)) => Page::Hub(key),
        })
    }
}

/// The page of an item of a product; of a component of a design system of the Library that the product takes, its page there,
/// `library/design-systems/<system>/<Name>`, as everything taken from the Library opens there.
fn page_of(model: &Model, index: usize) -> Page {
    let item = &model.items[index];
    if let (Kind::Component, Container::Design(system)) = (item.kind, &item.container)
        && model.design_system(system).is_some_and(|design| design.of == DesignOf::System { library: true })
    {
        return Page::Hub(format!("library/design-systems/{system}/{}", item.id));
    }
    Page::Item(key_of(model, index))
}

/// The page of a folder, a group, or a Feature of a product, by its path in the product.
fn collection_page_of(model: &Model, path: &str) -> Page {
    Page::Collection(format!("{}:{path}", name_of(model)))
}

/// The key of the group of the tree that holds an item, its product left out: its Feature, for a Scenario, e.g.
/// `contexts/payment/verification/UC-TAB-2.feature`; else the group of the items of its folder, e.g. `normative/pos`, or its folder; an
/// element of a model that is a part of another one is where the whole is, under it, and a goal, or a requirement, that refines two others or
/// more, with those under it, in the shared folder of its collection.
fn tree_place(model: &Model, index: usize) -> String {
    match model.feature_of(index) {
        Some(feature) => feature_key(model, feature),
        None => place_of_whole(model, model.whole(index)).to_string(),
    }
}

/// The key of a Feature in the tree, its product left out: the path of the group or the folder that holds its `.feature` file, and the
/// name of the file.
fn feature_key(model: &Model, feature: usize) -> String {
    let file = model.features[feature].file;
    let name = model.files[file].rsplit('/').next().unwrap_or_default();
    format!("{}/{name}", model.place_of_file(file))
}

/// The tabs of the panel at the bottom.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tab {
    Todo,
    /// Format errors: what `uspecs.py` reports wrong in the files
    Problems,
    /// Code issues: the issues of the projects
    Issues,
    Output,
}

/// What the search of the tree searches: the IDs and the names of the items, or their text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchBy {
    #[default]
    Names,
    Contents,
}

/// The scroll position of the page on the right.
async fn page_scroll() -> f64 {
    document::eval("return document.querySelector('main.page')?.scrollTop ?? 0;").join::<f64>().await.unwrap_or(0.0)
}

/// Scrolls the page on the right to a position, once the page has been drawn.
fn scroll_page_to(top: f64) {
    let _ = document::eval(&format!("setTimeout(() => {{ const page = document.querySelector('main.page'); if (page) page.scrollTop = {top}; }}, 50);"));
}

/// The groups of the browser down to a page: the folder, the group, or the Feature of an item, and those that hold it.
fn reveal(hub: &Hub, page: &Page) -> Vec<String> {
    let (model, path) = match page {
        // An origin of the Library, which opens as an item of a product, in the Library
        Page::Item(key) if hub.resolve(key).is_some_and(|(_, id)| id.starts_with("library/")) => return hub_reveal(hub, "library/origins"),
        Page::Item(key) => match hub.item(key) {
            Some((model, index)) => (model, tree_place(model, model.top(index))),
            None => return Vec::new(),
        },
        Page::Collection(key) => match hub.resolve(key) {
            Some((model, path)) => (model, path.to_string()),
            None => return Vec::new(),
        },
        Page::Product(name) => return vec![section_key("Products"), product_key(name)],
        Page::Hub(key) => return hub_reveal(hub, key),
    };
    let name = name_of(model);
    let mut keys = vec![section_key("Products"), product_key(&name)];
    let mut prefix = String::new();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(part);
        keys.push(format!("{name}:{prefix}"));
    }
    keys
}

/// The elements of a model that the item of a page is under in the tree, by their keys, which open when it opens.
fn over_page(hub: &Hub, page: &Page) -> Vec<String> {
    let Page::Item(key) = page else { return Vec::new() };
    let Some((model, index)) = hub.item(key) else { return Vec::new() };
    model.over(model.top(index)).into_iter().map(|over| key_of(model, over)).collect()
}

/// The product shown, in the tree, the panel, and the header: the product of the page open, or the first, while the page names none
/// of the hub.
fn shown_product<'a>(hub: &'a Hub, page: &Page) -> Option<&'a Arc<Model>> {
    hub.product(product_of(page)).or_else(|| hub.products.first())
}

/// The product of a page, by its name.
fn product_of(page: &Page) -> &str {
    match page {
        Page::Product(name) => name,
        Page::Item(key) | Page::Collection(key) => hub::split(key).0,
        Page::Hub(_) => "",
    }
}

/// The name of the hub, the name of the folder of its repository, or of the folder opened, as the line of the hub in the tree shows it.
fn hub_name(hub: &Hub) -> String {
    hub.workspace.as_ref().map_or_else(
        || crate::ROOT.get().and_then(|root| root.file_name()).map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        |workspace| workspace.name.clone(),
    )
}

/// Whether a page is still in the hub: its product, its item, or its folder, group, or Feature; of a hub with no product, the page that
/// says so, in place of the Product page of its first product.
fn exists(hub: &Hub, page: &Page) -> bool {
    match page {
        Page::Product(name) if name.is_empty() && hub.products.is_empty() => true,
        Page::Product(name) => hub.product(name).is_some(),
        Page::Item(key) => hub.item(key).is_some(),
        Page::Hub(key) => hub.workspace.as_ref().is_some_and(|workspace| workspace.place(key).is_some()) || taken_component(hub, key).is_some(),
        Page::Collection(key) => {
            hub.resolve(key).is_some_and(|(model, path)| (path == GLOSSARY && model.glossary.is_some()) || find_group(&groups(model), folder_shown(model, path)).is_some())
        }
    }
}

/// The name of the first product of the hub, which a key that names no product, as a build of one product kept them, is of.
fn first_product() -> String {
    let root = crate::ROOT.get().expect("ROOT is set before launch");
    hub::products(root).first().and_then(|folder| folder.file_name()).map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// The keys of a status that name no product, as a build of one product kept them, with the first product before them.
fn qualify_status(status: &mut state::Status, first: &str) {
    let qualify = |keys: &mut Vec<String>| {
        for key in keys.iter_mut() {
            *key = if key == PRODUCT_KEY { product_key(first) } else { hub::qualify(key, first) };
        }
    };
    qualify(&mut status.expanded);
    qualify(&mut status.stars);
    qualify(&mut status.star_groups);
    for set in status.worksets.bar.iter_mut().chain(status.worksets.menu.iter_mut()) {
        qualify(&mut set.items);
        qualify(&mut set.groups);
    }
    status.page = match &status.page {
        Page::Item(key) => Page::Item(hub::qualify(key, first)),
        Page::Collection(key) => Page::Collection(hub::qualify(key, first)),
        Page::Product(name) => Page::Product(name.clone()),
        Page::Hub(key) => Page::Hub(key.clone()),
    };
}

/// A sash: the gap between two parts, dragged to resize them, and double-clicked to give them their default size back.
#[component]
fn SashHandle(sash: Sash) -> Element {
    let state = use_context::<State>();
    let dragging = state.sash.read().is_some_and(|drag| drag.sash == sash);
    // When it was last pressed: the second press of a double click, since the cover of the drag that the first one starts takes the
    // double click from the sash
    let mut pressed = use_signal(|| None::<Instant>);
    let (class, orientation, label) = match sash {
        Sash::Side => ("sh-sash v", "vertical", "Resize the side bar"),
        Sash::Panel => ("sh-sash h", "horizontal", "Resize the panel"),
    };
    rsx! {
        div {
            class: if dragging { "{class} on" } else { "{class}" },
            role: "separator",
            "aria-orientation": orientation,
            "aria-label": label,
            onmousedown: move |event| {
                if event.trigger_button() != Some(MouseButton::Primary) {
                    return;
                }
                // No text is selected as it drags
                event.prevent_default();
                let now = Instant::now();
                let last = *pressed.peek();
                if last.is_some_and(|last| now - last < DOUBLE_CLICK) {
                    pressed.set(None);
                    state.reset_sash(sash);
                    return;
                }
                pressed.set(Some(now));
                let at = event.client_coordinates();
                state.start_sash(sash, if sash == Sash::Side { at.x } else { at.y });
            },
        }
    }
}
