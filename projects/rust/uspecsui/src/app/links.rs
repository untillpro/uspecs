//! The inline links of a text, `[text](target)`, each opening what its target names, resolved from the file of the text as `uspecs.py`
//! resolves the links of a file: a page outside in the browser of the system, the glossary at a term or at a section, an item, a Feature,
//! a folder, or the Product page; one that names what the model does not know opens nothing, and shows its path as its tooltip. And the
//! `url` of an origin, a page outside too. An inline link is no link of the model: the item that holds it links nothing by it. And the
//! links to what a product or a project takes from the Library, on its page, drawn the same for both; the tree has no row of them.

use super::*;
use uspecs_model::Target;

/// An inline link of a text of the file `from`, by its index in `Model::files`: a term of the glossary as a term of the model is drawn,
/// underlined with dots; a page outside in the accent, with an icon after it; anything else of the specification in the accent.
pub(super) fn inline_link(model: &Model, state: State, from: usize, position: usize, text: &str, link: &str) -> Element {
    let label = link_label(text);
    match model.target(from, link) {
        Target::Web(url) => web_link(position, label, url),
        Target::Unknown(path) => rsx! { span { key: "{position}", class: "unlinked", title: "{path}", {label} } },
        Target::Term(term) => {
            let Some(held) = model.glossary.as_ref().and_then(|glossary| glossary.terms.get(term)) else {
                return rsx! {};
            };
            let title = format!("The term {} of the glossary", held.name);
            glossary_link(model, state, position, label, "sh-term", title, Some(held.anchor.clone()))
        }
        Target::Section(name) => {
            let anchor = model.glossary.as_ref().and_then(|glossary| glossary.sections.iter().find(|(section, _)| *section == name)).map(|(_, anchor)| anchor.clone());
            glossary_link(model, state, position, label, "sh-link", format!("The section {name} of the glossary"), anchor)
        }
        Target::Glossary => glossary_link(model, state, position, label, "sh-link", "The glossary".to_string(), None),
        Target::Item(index) => {
            let item = &model.items[index];
            let title = item.name.as_ref().map_or_else(|| item.qid.clone(), |name| format!("{}: {name}", item.qid));
            page_link(state, position, label, title, page_of(model, index))
        }
        Target::Feature(feature) => {
            let held = &model.features[feature];
            let file = model.files[held.file].clone();
            let title = if held.name.is_empty() { file } else { format!("{file}: {}", held.name) };
            page_link(state, position, label, title, collection_page_of(model, &feature_key(model, feature)))
        }
        Target::Folder(path) => {
            let title = model.index_by_path.get(&path).map_or_else(|| path.clone(), |&index| format!("{path}: {}", model.indexes[index].title));
            page_link(state, position, label, title, collection_page_of(model, &path))
        }
        Target::Product => {
            let title = model.product.as_ref().map_or_else(String::new, |product| product.title.clone());
            page_link(state, position, label, title, Page::Product(name_of(model)))
        }
    }
}

/// The text of an inline link, in mono when it is in backticks, e.g. ``[`UC-TAB-1.feature`](…)``.
fn link_label(text: &str) -> Element {
    match text.strip_prefix('`').and_then(|rest| rest.strip_suffix('`')).filter(|code| !code.is_empty()) {
        Some(code) => rsx! { code { "{code}" } },
        None => rsx! { "{text}" },
    }
}

/// A link to a page of the app, as a click opens one: in the preview tab, or, with Ctrl, in a new regular tab.
fn page_link(state: State, position: usize, label: Element, title: String, page: Page) -> Element {
    rsx! {
        a { key: "{position}", class: "sh-link", title: "{title}", onclick: move |event| state.click(&event, page.clone()), {label} }
    }
}

/// A link to a page outside the specification, which opens in the browser of the system, its URL as its tooltip.
pub(super) fn web_link(position: usize, label: Element, url: String) -> Element {
    let open = url.clone();
    rsx! {
        a { key: "{position}", class: "sh-link web", title: "{url}", onclick: move |_| open_url(&open),
            {label}
            {icon("popout")}
        }
    }
}

/// The URL of a page outside the specification that a value is, whole, such as the `url` of an origin, `https://…`; none for any other.
pub(super) fn bare_url(value: &str) -> Option<&str> {
    let value = value.trim();
    let web = value.starts_with("https://") || value.starts_with("http://");
    (web && !value.contains(char::is_whitespace)).then_some(value)
}

/// A link to the glossary, at a term or a section by its anchor, or at its top: its page opened, as a click opens one, and the term or
/// the section shown, its section open and the search cleared, see `GlossaryPage`.
fn glossary_link(model: &Model, state: State, position: usize, label: Element, class: &str, title: String, anchor: Option<String>) -> Element {
    let page = collection_page_of(model, GLOSSARY);
    let place = anchor.as_ref().map(|anchor| glossary_place(&name_of(model), anchor));
    let id = anchor.map(|anchor| glossary_id(&anchor));
    let mut at = state.glossary_at;
    rsx! {
        a {
            key: "{position}",
            class: "{class}",
            title: "{title}",
            onclick: move |event| {
                at.set(place.clone());
                state.click(&event, page.clone());
                if let Some(id) = &id {
                    scroll_to(id);
                }
            },
            {label}
        }
    }
}

/// The page in the Library of what a specification takes from there, by its path in the Library, `<kind>/<name>`, e.g.
/// `code-rules/python` or `design-systems/shop`.
pub(super) fn library_page(path: &str) -> Page {
    Page::Hub(format!("library/{path}"))
}

/// The tip of what a specification takes from the Library, by its path there: a design system by its name, a rule set by its path, and
/// what a click does.
pub(super) fn library_tip(path: &str) -> String {
    match path.split_once('/') {
        Some(("design-systems", name)) => format!("The design system {name} of the Library: a click opens it there"),
        _ => format!("The rule set {path} of the Library: a click opens it there"),
    }
}

/// A link on a page to what a specification takes from the Library, by its path there, the same for a product and for a project: the icon
/// of a link, then a chip with its label, which opens its page in the Library; and a note after it, muted, if any, such as how many rules
/// it holds.
pub(super) fn library_chip(state: State, path: &str, label: &str, note: &str) -> Element {
    let target = library_page(path);
    let tip = library_tip(path);
    rsx! {
        span { class: "fi", {icon("link")} }
        " "
        a { class: "chip", title: "{tip}", onclick: move |event| state.click(&event, target.clone()), "{label}" }
        if !note.is_empty() { span { class: "muted", " {note}" } }
    }
}

/// The paths in the Library of the rule sets that a product takes, `product-spec-rules/<name>`: those its `product_spec_rule_sets`
/// names, and the default, which holds for every product, as `Workspace::taken` has them, those with rules alone, each with how many it
/// holds. None outside a specifications hub, which has no Library.
pub(super) fn product_sets(workspace: Option<&Workspace>, model: &Model) -> Option<Vec<(String, usize)>> {
    let named: Vec<String> = model
        .product
        .as_ref()
        .and_then(|product| product.fields.iter().find(|field| field.key == PRODUCT_SETS))
        .map_or_else(Vec::new, |field| field.value.split(',').map(|name| name.trim().trim_matches('`').to_string()).filter(|name| !name.is_empty()).collect());
    let taken = workspace?.taken(PRODUCT_RULES, &named).into_iter().map(|set| (format!("{PRODUCT_RULES}/{}", set.name), set.rules().count()));
    Some(taken.filter(|(_, rules)| *rules > 0).collect())
}

/// The kind of the Library of the rule sets of a product, and the field of the root of a product that names those it takes.
pub(super) const PRODUCT_RULES: &str = "product-spec-rules";
pub(super) const PRODUCT_SETS: &str = "product_spec_rule_sets";

/// The key of a place of the glossary in `State::glossary_at`: the glossary of its product, then the anchor, e.g. `shop:glossary#course`.
pub(super) fn glossary_place(product: &str, anchor: &str) -> String {
    format!("{product}:{GLOSSARY}#{anchor}")
}

/// The id of a term or of the heading of a section on the page of the glossary, by its anchor.
pub(super) fn glossary_id(anchor: &str) -> String {
    format!("gl-{anchor}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_urls() {
        assert_eq!(bare_url(" https://eur-lex.europa.eu/eli/reg/2016/679/oj "), Some("https://eur-lex.europa.eu/eli/reg/2016/679/oj"));
        assert_eq!(bare_url("http://example.com/a#b"), Some("http://example.com/a#b"));
        assert_eq!(bare_url("[Article 5](https://example.com)"), None);
        assert_eq!(bare_url("https://example.com and more"), None);
        assert_eq!(bare_url("mailto:shop@example.com"), None);
    }
}
