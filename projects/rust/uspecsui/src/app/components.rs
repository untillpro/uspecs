//! The section Components of the page of a design system, of the Library, of a product, or the extension of it of a channel: a search
//! over its components, and a card each, with its thumbnail, its name, its tag, the clause of its description, when to choose it, and
//! how it is used. The
//! cards are drawn in one sandboxed frame of the section, with the files of the design system loaded once, as a frame each would load
//! them once per component; the frame is drawn when the section shows, the page tells it the tokens of uspecsui, so that the cards keep
//! its look, and the text searched, and the frame tells the page its height and the card picked.

use super::*;
use ws::{DesignComponent, RuleSet};

mod frame;
mod groups;

use frame::*;
use groups::group_of;
pub(in crate::app) use groups::components_group;

/// The id of the section on the page.
pub(super) const COMPONENTS_SECTION: &str = "sec-components";

/// The width of the drawings that the thumbnails are taken from, and of a thumbnail drawn with no drawing around it, such as the frame
/// of a channel.
const HOST_WIDTH: u32 = 960;

/// What the search of the section holds, by the key of the page whose section it is, so that it is gone on another page.
static QUERY: GlobalSignal<(String, String)> = Signal::global(|| (String::new(), String::new()));

/// A card of a component, as the frame draws it: its name, its title, its tag, the clause of its description, its description, which
/// the search matches, its `when`, which it matches too and shows, how it is used, `used by 4`, `inside other components`, or empty; its thumbnail, `drawn`, `window`, a component
/// that draws only in a window of its own, or `none`, one that nothing places; drawn, the element as its place writes it, `html`, or,
/// empty, the first of its tag, `find`, that the scripts of the drawing `host` draw, or, when they draw none, as a component that uses it
/// may draw it or not, those of the drawings of its next places, `more`; the width that its place gives it, when it has no drawing around
/// it, and the profile of its channel; the page it opens; and the names of the groups that hold it, from the outermost, none when it is
/// in no group, with the rank of the innermost in the order of the index of `components/`, by which the groups are shown.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(super) struct Card {
    pub(super) name: String,
    pub(super) title: String,
    pub(super) tag: String,
    pub(super) clause: String,
    pub(super) description: String,
    pub(super) when: String,
    pub(super) used: String,
    pub(super) kind: &'static str,
    pub(super) html: String,
    pub(super) host: Option<usize>,
    pub(super) more: Vec<usize>,
    pub(super) find: String,
    pub(super) width: Option<u32>,
    pub(super) profile: String,
    pub(super) page: Page,
    pub(super) group: Vec<String>,
    pub(super) order: usize,
}

impl Card {
    /// Whether the search holds it: its name, its title, its tag, its description, or its `when` holds the text, in lower case.
    fn holds(&self, query: &str) -> bool {
        query.is_empty() || [&self.name, &self.title, &self.tag, &self.description, &self.when].iter().any(|text| text.to_lowercase().contains(query))
    }
}

/// The cards of a section, by name, case aside, the drawings their thumbnails are taken from, each once, and the files that draw them,
/// each once, with the theme and the layout of the first drawn. A design system of the Library draws its thumbnails in its one frame with
/// the files of each product that takes it, by the rank of the product among them, `rank`: the files of the design system itself once,
/// first, each known by its resolved path, as each product reaches them by a path of its own, and read by the path as joined; then the
/// styles of the extensions of the channels of the takers, the first taker's last, so that it wins the cascade; then the scripts of the
/// design system, and those of the extensions, the first taker's first, as the frame skips a second definition of a custom element, so
/// that its definitions win; and the theme and the layout of the first taker.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Cards {
    pub(super) cards: Vec<Card>,
    pub(super) hosts: Vec<String>,
    files: Vec<(usize, bool, PathBuf, PathBuf)>,
    channels: Vec<(PathBuf, String)>,
    sections: Vec<String>,
    root: Option<(usize, String)>,
}

/// Which section the cards are of: a design system of a product, or the extension of it of a channel, by the product and the path of
/// its design, or a design system of the Library, by its name.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum CardsOf {
    Product { product: String, path: String },
    Library { set: String },
}

/// What a card is made from: the component, its first place, with the model of its interaction context, and how many interaction
/// contexts place it directly.
struct Placed<'a> {
    name: &'a str,
    title: &'a str,
    tag: &'a str,
    description: &'a str,
    when: &'a str,
    thumb: Option<(&'a Model, Thumb)>,
    rank: usize,
    direct: usize,
    page: Page,
    group: Vec<String>,
    order: usize,
}

impl Cards {
    fn push(&mut self, placed: Placed) {
        let used = match (placed.direct, placed.thumb.is_none()) {
            (0, true) => String::new(),
            (0, false) => "inside other components".to_string(),
            (count, _) => format!("used by {count}"),
        };
        let mut card = Card {
            name: placed.name.to_string(),
            title: placed.title.to_string(),
            tag: placed.tag.to_string(),
            clause: hub_text(&clause_of(placed.description)),
            description: hub_text(placed.description),
            when: hub_text(placed.when),
            used,
            kind: "none",
            page: placed.page,
            group: placed.group,
            order: placed.order,
            ..Card::default()
        };
        if let Some((model, thumb)) = placed.thumb {
            if start_tag(&thumb.html).is_some_and(hidden) {
                card.kind = "window";
            } else {
                card.kind = "drawn";
                card.html = thumb.html;
                card.profile = thumb.channel.clone();
                match thumb.host {
                    Some((find, drawing)) => {
                        card.find = find;
                        card.host = Some(self.host(&drawing));
                        card.more = thumb.more.iter().map(|drawing| self.host(drawing)).collect();
                    }
                    None => {
                        let size = model.layouts_of(&thumb.channel).first().and_then(|layout| layout.size).filter(|_| thumb.frame);
                        card.width = Some(size.map_or(HOST_WIDTH, |(width, _)| width));
                    }
                }
                let channel = (model.root.clone(), thumb.channel.clone());
                if !self.channels.contains(&channel) {
                    let extension = extension_folder(model, &thumb.channel);
                    for file in look_files(model, &thumb.channel) {
                        // The same file, reached from the folder of another product by a path of its own, once, by its resolved path
                        let key = lexical(&file);
                        match self.files.iter_mut().find(|(_, _, own, _)| *own == key) {
                            Some((rank, ..)) => *rank = (*rank).min(placed.rank),
                            None => self.files.push((placed.rank, !file.starts_with(&extension), key, file)),
                        }
                    }
                    for tag in section_tags(model, &thumb.channel) {
                        if !self.sections.contains(&tag) {
                            self.sections.push(tag);
                        }
                    }
                    self.channels.push(channel);
                }
                if self.root.as_ref().is_none_or(|(rank, _)| placed.rank < *rank) {
                    let mut root = String::new();
                    if let Some(theme) = model.themes_of(&thumb.channel).first() {
                        root.push_str(&format!(r#" data-theme="{}""#, attribute(theme)));
                    }
                    if let Some(layout) = model.layouts_of(&thumb.channel).first() {
                        root.push_str(&format!(r#" data-layout="{}""#, attribute(&layout.name)));
                    }
                    self.root = Some((placed.rank, root));
                }
            }
        }
        self.cards.push(card);
    }

    /// The files that draw the thumbnails, those of the first taker first, each rank in the order the cards met them.
    fn ranked(&self) -> Vec<PathBuf> {
        type File = (usize, bool, PathBuf, PathBuf);
        let styles = |shared: bool| self.files.iter().filter(move |(_, own, _, file)| *own == shared && file.extension().is_some_and(|extension| extension == "css"));
        let scripts = |shared: bool| self.files.iter().filter(move |(_, own, _, file)| *own == shared && file.extension().is_some_and(|extension| extension != "css"));
        let mut extensions: Vec<&File> = styles(false).collect();
        // The styles of the extensions by their takers, the first last, so that it wins the cascade; their scripts the first first
        extensions.sort_by_key(|(rank, ..)| std::cmp::Reverse(*rank));
        let mut later: Vec<&File> = scripts(false).collect();
        later.sort_by_key(|(rank, ..)| *rank);
        styles(true).chain(extensions).chain(scripts(true)).chain(later).map(|(.., file)| file.clone()).collect()
    }

    /// The index of a drawing that thumbnails are taken from, added once.
    fn host(&mut self, drawing: &str) -> usize {
        self.hosts.iter().position(|host| host == drawing).unwrap_or_else(|| {
            self.hosts.push(drawing.to_string());
            self.hosts.len() - 1
        })
    }

    /// The document of the frame: a guard that skips a second definition of a custom element, as the extensions of several products may
    /// define the same tag, the files that draw the thumbnails, the style of the cards, and the drawings and the cards for its script.
    fn srcdoc(&self) -> String {
        #[derive(Serialize)]
        struct Data<'a> {
            cards: &'a [Card],
            hosts: &'a [String],
            sections: &'a [String],
        }
        let data = serde_json::to_string(&Data { cards: &self.cards, hosts: &self.hosts, sections: &self.sections }).unwrap_or_else(|_| "{}".to_string()).replace("</", "<\\/").replace("<!--", "<\\!--");
        let script = CARDS_FRAME_SCRIPT.replace("__DATA__", &data);
        format!(
            "<!doctype html>\n<html lang=\"en\"{}>\n<head>\n<meta charset=\"utf-8\">\n{INSPECT}<script>{CARDS_DEFINE_GUARD}</script>\n{}<style>{CARDS_FRAME_STYLE}</style>\n</head>\n<body class=\"sh-thumbs\">\n<div id=\"sh-hosts\" aria-hidden=\"true\"></div>\n<div class=\"sh-body\"></div>\n<script>\n{script}\n</script>\n</body>\n</html>",
            self.root.as_ref().map_or("", |(_, root)| root.as_str()),
            head_of(&self.ranked())
        )
    }
}

/// A text put in an attribute of the frame, escaped.
fn attribute(text: &str) -> String {
    text.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Whether a start tag has the attribute `hidden`, as the first place of a component that draws only in a window of its own has.
fn hidden(start: &str) -> bool {
    // The names of its attributes, after its tag, outside their values, quoted or not
    let mut names: Vec<String> = Vec::new();
    let mut name = String::new();
    let mut quote: Option<char> = None;
    let mut valued = false;
    let mut bare = false;
    for c in start.chars() {
        match (quote, c) {
            (Some(open), _) if c == open => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') if valued => {
                quote = Some(c);
                valued = false;
            }
            _ if bare => bare = !(c.is_whitespace() || c == '>'),
            _ if c.is_whitespace() || c == '>' || c == '/' => names.push(std::mem::take(&mut name)),
            (None, '=') => {
                names.push(std::mem::take(&mut name));
                valued = true;
            }
            _ if valued => {
                valued = false;
                bare = true;
            }
            _ => name.push(c),
        }
    }
    names.push(name);
    names.iter().skip(1).any(|name| name.eq_ignore_ascii_case("hidden"))
}

/// The clause of a description, as written: its text up to its first `.`, `;`, or `:` outside backticks and the targets of its links.
pub(super) fn clause_of(text: &str) -> String {
    let mut quoted = false;
    let mut label = false;
    let mut target = false;
    let mut last = ' ';
    for (at, c) in text.char_indices() {
        match c {
            '`' if !target && !label => quoted = !quoted,
            '[' if !quoted && !target => label = true,
            ']' if label => label = false,
            '(' if !quoted && last == ']' => target = true,
            ')' if target => target = false,
            '.' | ';' | ':' if !quoted && !label && !target => return text[..at].trim().to_string(),
            _ => {}
        }
        last = c;
    }
    text.trim().to_string()
}

/// The design system of the Library by its name.
fn library_set<'a>(hub: &'a Hub, name: &str) -> Option<&'a RuleSet> {
    let library = hub.workspace.as_ref()?.library.as_ref()?;
    library.kinds.iter().find(|kind| kind.folder == "design-systems")?.sets.iter().find(|set| set.name == name)
}

/// The cards of a section, their thumbnails drawn from the interaction contexts, or, not `drawn`, with no thumbnail, for its count.
pub(super) fn cards_of(hub: &Hub, of: &CardsOf, drawn: bool) -> Cards {
    let mut cards = Cards::default();
    match of {
        CardsOf::Product { product, path } => {
            let Some(model) = hub.products.iter().find(|model| name_of(model) == *product) else { return cards };
            let Some(design) = model.design_at(path) else { return cards };
            let folder = format!("{}/", design.folder);
            let mut held: Vec<usize> = (0..model.items.len())
                .filter(|&at| {
                    let item = &model.items[at];
                    item.kind == Kind::Component && item.container == Container::Design(design.name.clone()) && model.files[item.file].starts_with(&folder)
                })
                .collect();
            held.sort_by_key(|&at| model.items[at].id.to_lowercase());
            let scenes = if drawn { scenes(model) } else { Vec::new() };
            for at in held {
                let item = &model.items[at];
                let tag = tag_of(model, at).unwrap_or_default();
                let (thumb, direct) = if drawn { thumb_of(model, &scenes, at) } else { (None, 0) };
                let thumb = thumb.map(|thumb| (model.as_ref(), thumb));
                let (group, order) = group_of(model, &folder, at);
                cards.push(Placed { name: &item.id, title: item.name.as_deref().unwrap_or_default(), tag: &tag, description: &item.description, when: item.field("when").map_or("", |field| field.value.trim()), thumb, rank: 0, direct, page: page_of(model, at), group, order });
            }
        }
        CardsOf::Library { set } => {
            let Some(set) = library_set(hub, set) else { return cards };
            let takers: Vec<(&Model, Vec<Scene>)> = if drawn { takers(hub, &set.name).into_iter().map(|model| (model.as_ref(), scenes(model))).collect() } else { Vec::new() };
            for component in &set.components {
                let DesignComponent { name, title, tag, doc, group, order, .. } = component;
                let mut first = None;
                let mut rank = 0;
                let mut direct = 0;
                for (taker, (model, scenes)) in takers.iter().enumerate() {
                    let Some(&at) = model.by_qid.get(&format!("{}/{name}", set.name)) else { continue };
                    let (thumb, uses) = thumb_of(model, scenes, at);
                    direct += uses;
                    if first.is_none() && thumb.is_some() {
                        first = thumb.map(|thumb| (*model, thumb));
                        rank = taker;
                    }
                }
                cards.push(Placed { name, title, tag, description: &doc.description, when: doc.field("when").unwrap_or_default().trim(), thumb: first, rank, direct, page: Page::Hub(format!("library/design-systems/{}/{name}", set.name)), group: group.clone(), order: *order });
            }
        }
    }
    cards
}

/// The products that take a design system of the Library, by `- ds:` of their design.
pub(super) fn takers<'a>(hub: &'a Hub, system: &str) -> Vec<&'a Arc<Model>> {
    hub.products.iter().filter(|model| model.design_system(system).is_some_and(|design| design.of == DesignOf::System { library: true })).collect()
}

/// The places of a component of a design system of the Library, in the interaction contexts of the products that take it, in the order
/// of the products.
pub(super) fn library_places<'a>(hub: &'a Hub, system: &str, name: &str) -> Vec<(&'a Model, Drawn)> {
    let mut places = Vec::new();
    for model in takers(hub, system) {
        if let Some(&at) = model.by_qid.get(&format!("{system}/{name}")) {
            places.extend(component_drawings(model, at).into_iter().map(|drawn| (model.as_ref(), drawn)));
        }
    }
    places
}

/// The section Components, by the key of its page: its count, or how many cards the search shows of how many, its search and its cards,
/// or None. Its count is taken with no thumbnail; the cards draw theirs once per state of the hub.
pub(super) fn components_section(page: &str, hub: &Hub, of: CardsOf) -> Section {
    let named = cards_of(hub, &of, false).cards;
    let total = named.len();
    let groups = groups_of(&named);
    let tally = rsx! { CardsTally { page: page.to_string(), cards: named } };
    let id = format!("cards-{}", page.replace([':', '/', '#', ' '], "-"));
    let body = if total == 0 {
        rsx! { p { class: "sh-cards-none", "None" } }
    } else {
        rsx! { ComponentCards { key: "{id}", id: id.clone(), page: page.to_string(), of } }
    };
    Section::plain(COMPONENTS_SECTION, "Components", total, body).tallied(tally).grouped(groups)
}

/// The groups of the first level that the cards are under, in the order of the index, each with its count; those in no group, last
/// under Ungrouped in the frame, have no pill in the bar, and none when no card is in a group.
fn groups_of(cards: &[Card]) -> Vec<(String, usize)> {
    let mut tops: Vec<(String, usize, usize)> = Vec::new();
    for card in cards {
        let Some(name) = card.group.first() else { continue };
        match tops.iter_mut().find(|(top, _, _)| top == name) {
            Some((_, order, count)) => {
                *order = (*order).min(card.order);
                *count += 1;
            }
            None => tops.push((name.clone(), card.order, 1)),
        }
    }
    tops.sort_by_key(|(_, order, _)| *order);
    tops.into_iter().map(|(name, _, count)| (name, count)).collect()
}

/// Opens a group of the section Components of a page, by the key of the page and the name of the group: the section opened, and the
/// frame told to open the group, once it is drawn, and the page scrolled to it, under the bar of the sections.
pub(in crate::app) fn reach_group(state: State, page: &str, name: &str) {
    state.set_folded(&fold_key(page, COMPONENTS_SECTION), false);
    let (page, name) = (serde_json::to_string(page).unwrap_or_default(), serde_json::to_string(name).unwrap_or_default());
    // The script of the page runs once a section Components is first drawn, which may be on the page just opened
    let _ = document::eval(&format!("(function reach(tries) {{ if (window.shReachGroup) window.shReachGroup({page}, {name}); else if (tries < 50) setTimeout(function () {{ reach(tries + 1); }}, 100); }})(0);"));
}

/// Opens the page of a design system at a group of its section Components, from a row of the tree: on the page already shown, the
/// click only reaches the group, and leaves its tab as it is, as a second click on a row would make the preview tab a regular tab.
pub(in crate::app) fn open_group(state: State, event: &MouseEvent, page: Page, key: &str, name: &str) {
    if with_ctrl(event) || *state.page.peek() != page {
        state.click(event, page);
    }
    reach_group(state, key, name);
}

/// The count of the section in its head: how many cards it has, or how many the search shows of how many, `3 of 40`.
#[component]
fn CardsTally(page: String, cards: Vec<Card>) -> Element {
    let (on, typed) = QUERY.read().clone();
    let query = if on == page { typed.trim().to_lowercase() } else { String::new() };
    let text = if query.is_empty() { cards.len().to_string() } else { format!("{} of {}", cards.iter().filter(|card| card.holds(&query)).count(), cards.len()) };
    rsx! { span { class: "sh-count", "{text}" } }
}

thread_local! {
    /// Whether the picks of the frames of the sections Components are listened to, once for the window.
    static LISTENING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A card picked, as the frame tells it: the page it opens, strictly one of a key, unlike a page kept in the state, which falls back to
/// the first product; how many clicks; and whether with Ctrl. None for anything else.
fn pick_of(value: serde_json::Value) -> Option<(Page, u8, bool)> {
    #[derive(Deserialize)]
    #[serde(rename_all = "lowercase")]
    enum Picked {
        Product(String),
        Item(String),
        Collection(String),
        Hub(String),
    }
    let (picked, clicks, ctrl) = serde_json::from_value::<(Picked, u8, bool)>(value).ok()?;
    let page = match picked {
        Picked::Product(key) => Page::Product(key),
        Picked::Item(key) => Page::Item(key),
        Picked::Collection(key) => Page::Collection(key),
        Picked::Hub(key) => Page::Hub(key),
    };
    let key = match &page {
        Page::Product(key) | Page::Item(key) | Page::Collection(key) | Page::Hub(key) => key,
    };
    (!key.is_empty()).then_some((page, clicks, ctrl))
}

/// Listens, once for the window, to the cards picked in the frames of the sections Components: a message is taken only from a frame
/// of a section on the page, with the page it opens; a click opens it in the preview tab, a double click, two picks, makes that tab
/// regular, and a click with Ctrl opens it in a regular tab.
fn listen_to_picks(state: State) {
    if LISTENING.with(|on| on.replace(true)) {
        return;
    }
    dioxus::core::spawn_forever(async move {
        let mut picks = document::eval(
            "window.addEventListener('message', (event) => { const data = event.data; if (!data || !data.uspecsuiPick || !data.page) return; if (![...document.querySelectorAll('iframe[data-sh-cards]')].some((frame) => frame.contentWindow === event.source)) return; dioxus.send([data.page, data.clicks === 2 ? 2 : 1, !!data.ctrl]); }); await new Promise(() => {});",
        );
        while let Ok(value) = picks.recv::<serde_json::Value>().await {
            let Some((page, clicks, ctrl)) = pick_of(value) else { continue };
            match (ctrl, clicks) {
                (true, _) => state.open_as(page, 0.0, Opening::Regular),
                (false, 2) => state.open_twice(page),
                _ => state.open(page),
            }
        }
        LISTENING.with(|on| on.set(false));
    });
}

/// The search of the section and its frame, which draws the cards, made once per state of the hub and kept as one types, the text
/// searched told to the frame alone; a card picked in it opens its page, see `listen_to_picks`.
#[component]
fn ComponentCards(id: String, page: String, of: CardsOf) -> Element {
    let state = use_context::<State>();
    use_hook(move || {
        let _ = document::eval(&CARDS_PAGE_SCRIPT.replace("__TOKENS__", &serde_json::to_string(&CARD_TOKENS).unwrap_or_default()));
        listen_to_picks(state);
    });
    let built = use_memo(use_reactive((&of,), move |(of,)| {
        let hub = state.hub.read();
        let cards = hub.as_ref().map(|hub| cards_of(hub, &of, true)).unwrap_or_default();
        let srcdoc = cards.srcdoc();
        (cards.cards, srcdoc)
    }));
    let (on, typed) = QUERY.read().clone();
    let typed = if on == page { typed } else { String::new() };
    let query = typed.trim().to_lowercase();
    let built = built.read();
    let shown = built.0.iter().filter(|card| card.holds(&query)).count();
    let srcdoc = &built.1;
    let (typing, clearing, escaping) = (page.clone(), page.clone(), page.clone());
    rsx! {
        div { class: "sh-cards-bar",
            label { class: if typed.is_empty() { "sh-find" } else { "sh-find has" },
                {icon("filter")}
                input {
                    r#type: "text",
                    placeholder: "Search the components",
                    aria_label: "Search the components",
                    value: "{typed}",
                    oninput: move |event| *QUERY.write() = (typing.clone(), event.value()),
                    onkeydown: move |event| {
                        if event.key() == Key::Escape {
                            *QUERY.write() = (escaping.clone(), String::new());
                        }
                    },
                }
                if !typed.is_empty() {
                    button { class: "sh-iconbtn x", title: "Clear", onclick: move |_| *QUERY.write() = (clearing.clone(), String::new()), {icon("close")} }
                }
            }
        }
        if shown == 0 {
            p { class: "sh-cards-none", "No component holds “{typed.trim()}”" }
        }
        div { class: if shown == 0 { "sh-cards-frame empty" } else { "sh-cards-frame" },
            iframe { id: "{id}", "data-sh-cards": "1", "data-key": "{page}", "data-srcdoc": "{srcdoc}", "data-query": "{query}", title: "The components", "sandbox": "allow-scripts" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clauses() {
        assert_eq!(clause_of("The state of an order, a word on a ground of its colour; Open is blue."), "The state of an order, a word on a ground of its colour");
        assert_eq!(clause_of("The menu of `a.b` here. More"), "The menu of `a.b` here");
        assert_eq!(clause_of("No end"), "No end");
        assert_eq!(clause_of("The bill, as [shop:UC-3] says. More"), "The bill, as [shop:UC-3] says");
        assert_eq!(clause_of("A tip [^1]; more"), "A tip [^1]");
    }

    #[test]
    fn the_first_taker_wins() {
        let file = |name: &str| PathBuf::from(name);
        let cards = Cards {
            files: vec![
                (0, true, file("ds/tokens.css"), file("ds/tokens.css")),
                (0, false, file("a/ds/components.css"), file("a/ds/components.css")),
                (0, true, file("ds/components.js"), file("ds/components.js")),
                (0, false, file("a/ds/components.js"), file("a/ds/components.js")),
                (1, false, file("b/ds/components.css"), file("b/ds/components.css")),
                (1, false, file("b/ds/components.js"), file("b/ds/components.js")),
            ],
            ..Cards::default()
        };
        let names: Vec<String> = cards.ranked().iter().map(|file| file.to_string_lossy().into_owned()).collect();
        assert_eq!(names, ["ds/tokens.css", "b/ds/components.css", "a/ds/components.css", "ds/components.js", "a/ds/components.js", "b/ds/components.js"]);
    }

    #[test]
    fn a_pick_is_a_page_or_nothing() {
        assert_eq!(pick_of(serde_json::json!([{ "hub": "library/design-systems/brand/Badge" }, 2, false])), Some((Page::Hub("library/design-systems/brand/Badge".into()), 2, false)));
        assert_eq!(pick_of(serde_json::json!(["product", 1, false])), None);
        assert_eq!(pick_of(serde_json::json!([{ "item": "" }, 1, false])), None);
        assert_eq!(pick_of(serde_json::json!([{ "nothing": "x" }, 1, false])), None);
    }

    #[test]
    fn hidden_places() {
        assert!(hidden("<win-er-diagram context=\"sales\" hidden>"));
        assert!(!hidden("<win-er-diagram hiddenness=\"x\">"));
        assert!(hidden("<win-er-diagram\n  context=\"sales\"\n  hidden\n>"));
        assert!(!hidden("<win-er-diagram data-hidden>"));
        assert!(!hidden("<win-table aria-label=\"Show hidden rows\">"));
        assert!(!hidden("<win-table title='a hidden one' >"));
        assert!(!hidden("<win-table mode=hidden>"));
        assert!(hidden("<win-table mode=open hidden/>"));
        assert!(hidden("<x title=it's hidden>"));
    }

    #[test]
    fn the_search_holds_the_description_too() {
        let card = Card { name: "Bill".into(), description: "The bill of a table, with a badge of its state.".into(), ..Card::default() };
        assert!(card.holds("badge"));
        assert!(card.holds(""));
        assert!(!card.holds("zebra"));
    }

    #[test]
    fn a_card_shows_and_matches_its_when_as_written() {
        let mut cards = Cards::default();
        cards.push(Placed { name: "Badge", title: "", tag: "", description: "A badge.", when: "the state of an item must be seen at a glance, as in `win-table`", thumb: None, rank: 0, direct: 0, page: Page::Hub(String::new()), group: Vec::new(), order: usize::MAX });
        let card = &cards.cards[0];
        assert_eq!(card.when, "the state of an item must be seen at a glance, as in win-table");
        assert!(card.holds("glance"));
        assert!(!card.holds("zebra"));
    }

    #[test]
    fn a_card_takes_its_clause_from_the_description_as_written() {
        let mut cards = Cards::default();
        let description = "The section, as [UC-4-R22] says, of `a.b` and [the tabs](../Tab.md): a search; more.";
        cards.push(Placed { name: "DesignComponents", title: "", tag: "", description, when: "", thumb: None, rank: 0, direct: 0, page: Page::Hub(String::new()), group: Vec::new(), order: usize::MAX });
        let card = &cards.cards[0];
        assert_eq!(card.clause, "The section, as UC-4-R22 says, of a.b and the tabs");
        assert_eq!(card.description, "The section, as UC-4-R22 says, of a.b and the tabs: a search; more.");
        assert_eq!(card.kind, "none");
        assert_eq!(card.used, "");
        let mut cards = Cards::default();
        cards.push(Placed { name: "Table", title: "", tag: "", description: "The rows of `items[0]`, as [UC-1] has it.", when: "", thumb: None, rank: 0, direct: 0, page: Page::Hub(String::new()), group: Vec::new(), order: usize::MAX });
        assert_eq!(cards.cards[0].clause, "The rows of items[0], as UC-1 has it");
    }
}
