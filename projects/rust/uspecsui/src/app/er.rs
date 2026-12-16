//! The ER diagram of a model, of a Context or of the product: its entities and those that they link, a line per two of them, with no line
//! between an owner and what it owns, which the tree shows; its filter; its preview on the page of the model; and its window, `window.rs`.
//! The graph and what the filter keeps of it are worked out here, and a script, `script.rs`, has Mermaid draw them; `zoom.rs` zooms them.

use super::*;

mod script;
mod window;

use script::*;
pub(super) use window::*;

/// The ER diagram of a model: its own entities first, then those of other models that they link.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Graph {
    /// The key of the page of the model, e.g. `shop:contexts/sales/model`.
    pub(super) key: String,
    /// What the model is of: its Context, or the title of the product.
    pub(super) of: String,
    entities: Vec<Node>,
    links: Vec<Line>,
}

/// A box of the diagram: the key of the page of its entity, its name, with its Context before it, `menu/Article`, when it is of another
/// model, and whether it is.
#[derive(Clone, Debug, PartialEq)]
struct Node {
    key: String,
    name: String,
    other: bool,
}

/// A line of the diagram: the places of its two entities, the names of the fields that link the second, and how many the first links.
#[derive(Clone, Debug, PartialEq)]
struct Line {
    from: usize,
    to: usize,
    label: String,
    required: bool,
    many: bool,
}

/// What the filter of a diagram keeps of it: the places of its boxes, of those that match, and of its lines.
#[derive(Debug, Default, PartialEq)]
struct Kept {
    boxes: Vec<usize>,
    hits: HashSet<usize>,
    lines: Vec<usize>,
}

/// What the script draws: the source of the diagram for Mermaid, its boxes, whether it is the whole diagram, and, in place of a diagram
/// with no box, a note.
#[derive(Serialize)]
struct Drawn<'a> {
    source: String,
    boxes: Vec<DrawnNode<'a>>,
    whole: bool,
    note: String,
}

#[derive(Serialize)]
struct DrawnNode<'a> {
    key: &'a str,
    name: &'a str,
    other: bool,
    hit: bool,
}

impl Graph {
    /// The diagram of the model in a folder of a product, `contexts/sales/model` or `model`; none for another folder, or for a model with no
    /// entity.
    pub(super) fn of(model: &Model, path: &str) -> Option<Graph> {
        let (container, of) = match path.strip_prefix("contexts/").and_then(|rest| rest.strip_suffix("/model")) {
            Some(context) => (Container::Context(context.to_string()), context.to_string()),
            None if path == "model" => (Container::ProductModel, product_title(model)),
            None => return None,
        };
        let own: Vec<usize> = (0..model.items.len()).filter(|&item| model.items[item].is_entity() && model.items[item].container == container).collect();
        if own.is_empty() {
            return None;
        }
        // An entity of another model, its Context before its name, or the product before that of the model of the product
        let named = |item: usize| {
            let it = &model.items[item];
            match &it.container {
                other if *other == container => it.id.clone(),
                Container::Context(context) => format!("{context}/{}", it.id),
                _ => format!("{}/{}", name_of(model), it.id),
            }
        };
        let mut others: Vec<usize> = own.iter().flat_map(|entity| &model.references[entity]).map(|link| link.to).filter(|to| !own.contains(to)).collect();
        others.sort_by_cached_key(|&other| natural(&named(other)));
        others.dedup();
        let places: HashMap<usize, usize> = own.iter().chain(&others).enumerate().map(|(place, &item)| (item, place)).collect();
        let entities = own.iter().chain(&others).map(|&item| Node { key: key_of(model, item), name: named(item), other: model.items[item].container != container }).collect();
        let lines = |entity: &usize| {
            let from = places[entity];
            model.references[entity].iter().map(|link| Line { from, to: places[&link.to], label: link.fields.join(", "), required: link.required, many: link.many }).collect::<Vec<_>>()
        };
        let links = own.iter().flat_map(lines).collect();
        Some(Graph { key: format!("{}:{path}", name_of(model)), of, entities, links })
    }

    /// The diagram of a model by the key of its page.
    fn at(hub: &Hub, key: &str) -> Option<Graph> {
        hub.resolve(key).and_then(|(model, path)| Graph::of(model, path))
    }

    /// What a filter keeps: every box and line, with no text; else the entities whose name holds the text, case aside, or, with the text
    /// in quotes, is it, its Context aside or not, with those that they link or that link them, and the lines between a match and these.
    fn kept(&self, text: &str) -> Kept {
        let text = text.trim().to_lowercase();
        let quoted = text.strip_prefix('"').map(|rest| rest.strip_suffix('"').unwrap_or(rest));
        if quoted.unwrap_or(&text).is_empty() {
            return Kept { boxes: (0..self.entities.len()).collect(), hits: HashSet::new(), lines: (0..self.links.len()).collect() };
        }
        let matches = |name: &str| {
            let name = name.to_lowercase();
            match quoted {
                Some(whole) => name == whole || name.rsplit('/').next() == Some(whole),
                None => name.contains(&text),
            }
        };
        let hits: HashSet<usize> = (0..self.entities.len()).filter(|&at| matches(&self.entities[at].name)).collect();
        let lines: Vec<usize> = (0..self.links.len()).filter(|&at| hits.contains(&self.links[at].from) || hits.contains(&self.links[at].to)).collect();
        let linked: HashSet<usize> = lines.iter().flat_map(|&at| [self.links[at].from, self.links[at].to]).collect();
        Kept { boxes: (0..self.entities.len()).filter(|at| hits.contains(at) || linked.contains(at)).collect(), hits, lines }
    }

    /// How many entities and links a filter shows, of how many, when it has a text: `3 of 9 entities · 2 of 7 links`.
    fn counts(&self, text: &str) -> String {
        let kept = self.kept(text);
        let count = |shown: usize, all: usize, one: &str, more: &str| {
            let of = if text.trim().is_empty() { String::new() } else { format!("{shown} of ") };
            format!("{of}{all} {}", if all == 1 { one } else { more })
        };
        format!("{} · {}", count(kept.boxes.len(), self.entities.len(), "entity", "entities"), count(kept.lines.len(), self.links.len(), "link", "links"))
    }

    /// What the script draws of it, with a filter, as JSON.
    fn drawn(&self, text: &str) -> String {
        let kept = self.kept(text);
        let boxes = kept
            .boxes
            .iter()
            .map(|&at| {
                let Node { key, name, other } = &self.entities[at];
                DrawnNode { key, name, other: *other, hit: kept.hits.contains(&at) }
            })
            .collect();
        let note = if kept.boxes.is_empty() { format!("No entity matches {}", text.trim()) } else { String::new() };
        let drawn = Drawn { source: self.source(&kept), boxes, whole: kept.boxes.len() == self.entities.len() && kept.lines.len() == self.links.len(), note };
        serde_json::to_string(&drawn).unwrap_or_default()
    }

    /// What is kept as the source of an `erDiagram` of Mermaid, empty with no box. A field says how many it links, and nothing how many link
    /// it, so any number at its own end.
    fn source(&self, kept: &Kept) -> String {
        if kept.boxes.is_empty() {
            return String::new();
        }
        let mut lines = vec!["erDiagram".to_string(), "  direction LR".to_string()];
        lines.extend(kept.boxes.iter().map(|&at| format!("  e{at}[\"{}\"]", self.entities[at].name)));
        lines.extend(kept.lines.iter().map(|&at| {
            let Line { from, to, label, required, many } = &self.links[at];
            let end = match (required, many) {
                (true, false) => "||",
                (false, false) => "o|",
                (false, true) => "o{",
                (true, true) => "|{",
            };
            format!("  e{from} }}o--{end} e{to} : \"{label}\"")
        }));
        lines.join("\n")
    }
}

/// The preview of the ER diagram of a model on its page: its filter, its counts, its zoom, and the button of its window, over the diagram,
/// whole, or what the filter keeps, as high as it is whole. The script tells of a click on a box of it, for the page of its entity.
#[component]
pub(super) fn ErPreview(graph: Graph) -> Element {
    let state = use_context::<State>();
    let mut filters = state.er_filters;
    let text = filters.read().get(&graph.key).cloned().unwrap_or_default();
    let (typed, opened) = (graph.key.clone(), graph.key.clone());
    rsx! {
        div { class: "sh-er",
            div { class: "sh-er-bar",
                ErFilter { text: text.clone(), counts: graph.counts(&text), on_text: move |text| { filters.write().insert(typed.clone(), text); } }
                {zoom_tools(|name, _| name.to_string())}
                button {
                    class: "sh-btn ghost sm open",
                    title: "Open the diagram in its window, with the same filter",
                    onclick: move |_| open(state, &opened),
                    {icon("popout")}
                    "Open in a window"
                }
            }
            div { class: "sh-er-view preview", "data-key": "{graph.key}", "data-er": "{graph.drawn(&text)}" }
        }
    }
}

/// The id of the input of the filter, one in a window.
const FILTER_ID: &str = "er-filter";

/// Puts a text in the input of the filter, which keeps what was typed until told.
fn set_filter(text: &str) {
    let text = serde_json::to_string(text).unwrap_or_default();
    let _ = document::eval(&format!("const input = document.getElementById('{FILTER_ID}'); if (input) {{ input.value = {text}; }}"));
}

/// The filter of a diagram, the same in the preview and in the window, as the search box of the tree: its text, which its × and Escape
/// clear, and after it how many entities and links it shows.
#[component]
fn ErFilter(text: String, counts: String, on_text: EventHandler<String>) -> Element {
    let clear = move || {
        on_text.call(String::new());
        set_filter("");
    };
    rsx! {
        label { class: if text.is_empty() { "sh-find" } else { "sh-find has" },
            {icon("filter")}
            input {
                id: FILTER_ID,
                r#type: "text",
                autocomplete: "off",
                spellcheck: "false",
                "writingsuggestions": "false",
                aria_label: "Filter entities",
                placeholder: "Filter entities, \"Name\" for one alone",
                initial_value: "{text}",
                oninput: move |event| on_text.call(event.value()),
                onkeydown: move |event| {
                    if event.key() == Key::Escape {
                        clear();
                    }
                },
            }
            if !text.is_empty() {
                button { class: "sh-iconbtn x", title: "Clear", onclick: move |_| clear(), {icon("close")} }
            }
        }
        span { class: "counts", "{counts}" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The model of sales: Order links Table, and Guest, if any; OrderLine links Article, and its options Choice; CartLine links Article
    fn sales() -> Graph {
        let entity = |name: &str| Node { key: format!("shop:{}", name.rsplit('/').next().unwrap_or_default()), name: name.to_string(), other: name.contains('/') };
        let line = |from: usize, to: usize, label: &str, required: bool, many: bool| Line { from, to, label: label.to_string(), required, many };
        Graph {
            key: "shop:contexts/sales/model".to_string(),
            of: "sales".to_string(),
            entities: ["CartLine", "Order", "OrderLine", "Table", "guests/Guest", "menu/Article", "menu/Choice"].map(entity).to_vec(),
            links: vec![
                line(0, 5, "article", true, false),
                line(1, 3, "table", true, false),
                line(1, 4, "guest, closed_by", false, false),
                line(2, 5, "article", true, false),
                line(2, 6, "options.choice", false, true),
            ],
        }
    }

    #[test]
    fn a_filter_keeps_the_matches_and_what_they_link() {
        let graph = sales();
        let kept = |text: &str| {
            let Kept { boxes, hits, lines } = graph.kept(text);
            let mut hits: Vec<usize> = hits.into_iter().collect();
            hits.sort_unstable();
            (boxes, hits, lines)
        };
        let whole = (vec![0, 1, 2, 3, 4, 5, 6], vec![], vec![0, 1, 2, 3, 4]);
        assert_eq!(kept(""), whole);
        assert_eq!(kept("  "), whole);
        // A quote typed first asks for nothing yet
        assert_eq!(kept("\""), whole);
        // Both Order and OrderLine, case aside, with what each links
        assert_eq!(kept("ORDER"), (vec![1, 2, 3, 4, 5, 6], vec![1, 2], vec![1, 2, 3, 4]));
        // Order alone, as typed, before the quote that ends it too
        assert_eq!(kept("\"order\""), (vec![1, 3, 4], vec![1], vec![1, 2]));
        assert_eq!(kept("\"order"), kept("\"order\""));
        // One of another model, with its Context or without, and those that link it, but no line between them
        assert_eq!(kept("\"article\""), (vec![0, 2, 5], vec![5], vec![0, 3]));
        assert_eq!(kept("\"menu/article\""), kept("\"article\""));
        // A Context, whole
        assert_eq!(kept("menu/"), (vec![0, 2, 5, 6], vec![5, 6], vec![0, 3, 4]));
        assert_eq!(kept("nothing"), (vec![], vec![], vec![]));
    }

    #[test]
    fn counts_of_a_filter() {
        let graph = sales();
        assert_eq!(graph.counts(""), "7 entities · 5 links");
        assert_eq!(graph.counts("orderline"), "3 of 7 entities · 2 of 5 links");
        assert_eq!(graph.counts("nothing"), "0 of 7 entities · 0 of 5 links");
        let alone = Graph { entities: graph.entities[..1].to_vec(), links: Vec::new(), ..graph };
        assert_eq!(alone.counts(""), "1 entity · 0 links");
    }

    #[test]
    fn the_source_for_mermaid() {
        let graph = sales();
        assert_eq!(
            graph.source(&graph.kept("orderline")),
            "erDiagram\n  direction LR\n  e2[\"OrderLine\"]\n  e5[\"menu/Article\"]\n  e6[\"menu/Choice\"]\n  e2 }o--|| e5 : \"article\"\n  e2 }o--o{ e6 : \"options.choice\""
        );
        assert!(graph.source(&graph.kept("\"order\"")).ends_with("  e1 }o--o| e4 : \"guest, closed_by\""));
        assert_eq!(graph.source(&graph.kept("nothing")), "");
        assert!(graph.drawn("nothing").contains("No entity matches nothing"));
    }
}
