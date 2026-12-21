//! The page of a component of a design system of the Library: its head, its fields, its text, and its drawing, in each place that an
//! interaction context of a product that takes the design system gives it; none when no product takes it.

use super::*;
use std::cell::RefCell;

use ws::DesignComponent;

/// The tile of a component of a design system, as that of a component of the design of a product.
pub(super) fn component_tile() -> Element {
    tile("product", "CMP", "Component")
}

/// The state of the hub, the key of the page, its drawings, and the folder their anatomy opens from.
type Kept = (Arc<Hub>, String, Vec<Drawn>, PathBuf);

thread_local! {
    /// The drawings of the last page of a component of a design system of the Library, by the state of the hub they were made from, kept
    /// alive here so that it is not another, and the key of the page.
    static DRAWN: RefCell<Option<Kept>> = const { RefCell::new(None) };
}

/// The drawings of a component of a design system of the Library, made once per state of the hub and page, as each reads the files of
/// its channel: its places in each product that takes the design system, the anatomy of a place opening from the folder of its product,
/// that of the first product that takes the design system, and none for the others; with that folder.
fn drawn_places(draw: &Draw, key: &str, set: &RuleSet, component: &DesignComponent) -> (Vec<Drawn>, PathBuf) {
    let snapshot = draw.state.hub.peek().clone();
    if let Some(hub) = &snapshot {
        let kept = DRAWN.with(|kept| kept.borrow().as_ref().filter(|(own, page, ..)| Arc::ptr_eq(own, hub) && page == key).map(|(.., drawings, root)| (drawings.clone(), root.clone())));
        if let Some(kept) = kept {
            return kept;
        }
    }
    let places = library_places(draw.hub, &set.name, &component.name);
    let root = places.first().map(|(model, _)| model.root.clone()).unwrap_or_default();
    let drawings: Vec<Drawn> = places
        .into_iter()
        .map(|(model, mut drawn)| {
            if model.root != root {
                drawn.anatomy = None;
            }
            drawn
        })
        .collect();
    if let Some(hub) = snapshot {
        DRAWN.with(|kept| *kept.borrow_mut() = Some((hub, key.to_string(), drawings.clone(), root.clone())));
    }
    (drawings, root)
}

pub(super) fn design_component_page(draw: &Draw, key: &str, set: &RuleSet, component: &DesignComponent) -> Element {
    let doc = &component.doc;
    let file = doc.path.clone();
    let (drawings, root) = drawn_places(draw, key, set, component);
    let mut sections: Vec<Section> = Vec::new();
    if !drawings.is_empty() {
        let count = drawings.len();
        let id = format!("drawing-{}", key.replace(['/', ':', '#'], "-"));
        let root = root.to_string_lossy().into_owned();
        sections.push(Section::plain("sec-drawing", "Drawing", count, rsx! { DrawingView { key: "{key}", id, drawings, root, map: None } }));
    }
    for section in &doc.sections {
        sections.push(Section::plain(format!("sec-{}", md_slug(&section.title)), section.title.clone(), 0, markdown(draw, &file, &section.lines)).uncounted());
    }
    let place = format!("Library · {}", set.name);
    rsx! {
        article {
            {head(component_tile(), "Component", &place, &file, &component.name, &component.title, &component.status, page_star(draw, key))}
            if !doc.description.is_empty() { p { class: "sh-desc", {text(draw, &file, &doc.description)} } }
            {fields(draw, &file, &doc.fields)}
            {markdown(draw, &file, &doc.intro)}
            {sections_view(draw.state, key, sections)}
        }
    }
}
