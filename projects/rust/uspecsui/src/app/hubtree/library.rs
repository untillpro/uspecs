//! The section Library of the tree of a hub: its kinds, their rule sets, their topics, and their rules.

use super::*;

fn rule_row(view: &HubView, page: String, rule: &ws::Rule, depth: usize) -> Element {
    let code = rule_code(&rule.id);
    let status = rule.status.clone().unwrap_or_default();
    ws_row_full(
        view,
        &page,
        depth,
        None,
        tile("code", &code, rule_words(&code)),
        &rule.id,
        &rule.name,
        None,
        &status,
        Some(Page::Hub(page.clone())),
        "",
        true,
        "",
    )
}

/// A topic, a file of rules, and, open, its rules, each opening the page of the rule, by the key of what holds it; `above`, the keys
/// over it, which Starred only and a workset show whole.
pub(super) fn topic_view(view: &HubView, holder: &str, above: &[&str], topic: &Topic, depth: usize) -> Element {
    let shown_rule = |rule: &ws::Rule| {
        let key = format!("{holder}#{}", rule.id);
        let mut keys = above.to_vec();
        keys.push(&key);
        view.listed(&keys)
    };
    let rules: Vec<&ws::Rule> =
        topic.rules.iter().filter(|rule| (view.hit(&[&topic.title]) || view.rule_hit(holder, rule)) && shown_rule(rule)).collect();
    if rules.is_empty() && (view.searching() || view.listing() || !topic.rules.is_empty()) {
        return rsx! {};
    }
    let key = ws_key(&topic.path);
    let open = view.open(&key);
    let count = if !view.searching() && !view.listing() { topic.rules.len() } else { rules.len() };
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row(view, &format!("{key}-row"), depth, Some((key.clone(), open)), file_icon("file"), "", &topic.title, Some(count), "", None, "cat topic")}
            if open {
                for rule in rules {
                    {
                        let page = format!("{holder}#{}", rule.id);
                        let lines = doc_lines(view, &page, depth + 2);
                        rsx! {
                            div { key: "{page}", class: "group",
                                {rule_row(view, page.clone(), rule, depth + 1)}
                                {lines.into_iter()}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A rule set, or a design system, of a kind of the Library: an empty default in italics, which holds for all with no rule yet, and
/// no star; a design system, its page; a rule set, its topics.
fn set_view(view: &HubView, kind: &LibraryKind, set: &RuleSet, all: &str) -> Element {
    if view.searching() && view.set_hits(kind, set) == 0 {
        return rsx! {};
    }
    let page = format!("library/{}/{}", kind.folder, set.name);
    if !view.set_listed(&page, set) {
        return rsx! {};
    }
    if set.empty {
        let words = format!("empty · {all}");
        return ws_row(view, &page, 2, None, tile("code", "RS", "Rule set, empty"), &set.name, &words, None, "", Some(Page::Hub(page.clone())), "empty");
    }
    let status = set.index.as_ref().and_then(|index| index.field("status")).unwrap_or_default().to_string();
    if kind.folder == "design-systems" {
        let what = set.index.as_ref().map(|index| index.description.clone()).unwrap_or_default();
        let lines = doc_lines(view, &page, 3);
        return rsx! {
            div { key: "{page}", class: "group",
                {ws_row_full(view, &page, 2, None, tile("product", "DS", "Design system"), &set.name, &what, None, &status, Some(Page::Hub(page.clone())), "", true, "")}
                {lines.into_iter()}
            }
        };
    }
    let key = ws_key(&page);
    let open = view.open(&key);
    let count = set.rules().count();
    let above = ["library", page.as_str()];
    let lines = doc_lines(view, &page, 3);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), 2, Some((key.clone(), open)), tile("code", "RS", "Rule set"), &set.name, "", Some(count), &status, Some(Page::Hub(page.clone())), "", true, "", None, view.fold(open, Some(&key), topic_keys(&set.topics), &set.name))}
            {lines.into_iter()}
            if open {
                for topic in set.topics.iter() {
                    {topic_view(view, &page, &above, topic, 3)}
                }
            }
        }
    }
}

/// The Library: a row per kind, open until closed, with its rule sets or its design systems; with its star on its head.
pub(in crate::app) fn library_section(view: &HubView, library: &ws::Library) -> Element {
    let open = view.unshut(&section_key("Library"));
    let shown: Vec<&LibraryKind> = library
        .kinds
        .iter()
        .filter(|kind| (!view.searching() || kind.sets.iter().any(|set| view.set_hits(kind, set) > 0)) && kind_listed(view, kind))
        .collect();
    if shown.is_empty() {
        return rsx! {};
    }
    let target = Page::Hub("library".to_string());
    let selected = *view.page == target;
    let count = library.kinds.iter().flat_map(|kind| kind.sets.iter()).filter(|set| !set.empty).count();
    let star = star_button(view.state, Star::Hub("library".to_string()), "Library", view.starred("library"));
    let fold = view.fold(open, None, library.kinds.iter().flat_map(kind_keys).collect(), "Library");
    rsx! {
        div { class: "group",
            {section_head(view.state, "Library", count, open, Some(target), selected, rsx! { if let Some(fold) = fold { {fold} } {star} })}
            if open {
                for kind in shown {
                    {kind_view(view, kind)}
                }
                {origins_view(view, library)}
            }
        }
    }
}

/// Whether a kind of the Library shows with Starred only or a workset: one of its rule sets does, but an empty one, which none holds.
fn kind_listed(view: &HubView, kind: &LibraryKind) -> bool {
    !view.listing() || kind.sets.iter().any(|set| !set.empty && view.set_listed(&format!("library/{}/{}", kind.folder, set.name), set))
}

fn kind_view(view: &HubView, kind: &LibraryKind) -> Element {
    let key = kind_key(&kind.folder);
    let open = view.unshut(&key);
    let all = ws::LIBRARY_KINDS.iter().find(|(folder, ..)| *folder == kind.folder).map_or("", |(.., all)| *all);
    let count = kind.sets.iter().filter(|set| !set.empty).count();
    let page = format!("library/{}", kind.folder);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row_menu(view, &format!("{key}-row"), 1, Some((format!("{CLOSED}{key}"), open)), file_icon("folder"), "", &kind.title, Some(count), "", Some(Page::Hub(page)), "cat kind", false, "", None, view.fold(open, None, kind_keys(kind), &kind.title))}
            if open {
                for set in kind.sets.iter().filter(|set| !(view.listing() && set.empty)) {
                    {set_view(view, kind, set, all)}
                }
            }
        }
    }
}

/// The origins of the Library, `origins/`, a row each, which opens it as an item of a product, as the model of each holds them,
/// `library/<ID>`; none with Starred only or a workset, or when the search names none.
fn origins_view(view: &HubView, library: &ws::Library) -> Element {
    let shown: Vec<&ws::Doc> = library.origins.iter().filter(|origin| view.hit(&[&origin.title])).collect();
    if view.listing() || shown.is_empty() {
        return rsx! {};
    }
    let key = kind_key("origins");
    let open = view.unshut(&key);
    rsx! {
        div { key: "{key}", class: "group",
            {ws_row(view, &format!("{key}-row"), 1, Some((format!("{CLOSED}{key}"), open)), file_icon("origins"), "", "Origins", Some(shown.len()), "", None, "cat kind")}
            if open {
                for origin in shown {
                    {origin_row(view, library, origin)}
                }
            }
        }
    }
}

fn origin_row(view: &HubView, library: &ws::Library, origin: &ws::Doc) -> Element {
    let (id, name) = origin.title.split_once(": ").unwrap_or((origin.title.as_str(), ""));
    let kind = origin.field("type").unwrap_or("Origin");
    let code = if kind == "Stakeholder" { "SH" } else { "ES" };
    let target = library.taker.as_ref().map(|product| Page::Item(format!("{product}:library/{id}")));
    let status = origin.field("status").unwrap_or_default().to_string();
    ws_row(view, &format!("library/origins/{id}"), 2, None, tile("product", code, kind), id, name, None, &status, target, "")
}
