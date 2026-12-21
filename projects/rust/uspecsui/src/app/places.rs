//! The places of a component in the drawings of the interaction contexts: where each drawing places it, or the components that use it
//! draw it, the frame of a channel drawn empty; a thumbnail of the section Components drawn in a drawing being no use of its component.

use std::borrow::Cow;

use super::*;

/// The ID of the component of a design system that draws the section Components of the page of a design system, whose children are its
/// thumbnails, and its `cards` a row per card, the last cell of each its box, as its file states; a drawing that places it places its
/// thumbnails there, which are no use of their components.
pub(super) const SECTION_COMPONENT: &str = "DesignComponents";

/// The tag of a component of a model, `- tag:` of its file, without its backticks.
pub(super) fn tag_of(model: &Model, index: usize) -> Option<String> {
    model.items[index].field("tag").map(|field| field.value.trim().trim_matches('`').to_string()).filter(|tag| !tag.is_empty())
}

/// The tags of the components that draw the section Components in the drawings of a channel: a component named `DesignComponents` of the
/// design of the channel, its extension of the design system, or of the design system it draws with; none when the model has no such one.
pub(super) fn section_tags(model: &Model, channel: &str) -> Vec<String> {
    let system = model.system_of(channel).map(|system| system.name.clone());
    (0..model.items.len())
        .filter(|&at| {
            let item = &model.items[at];
            item.kind == Kind::Component
                && item.id == SECTION_COMPONENT
                && matches!(&item.container, Container::Design(own) if own == channel || Some(own) == system.as_ref())
        })
        .filter_map(|at| tag_of(model, at))
        .collect()
}

/// A drawing with the thumbnails of the section Components in it left out, as they are no use of their components: each element of the
/// section, by the tags of the component that draws it, keeps its start tag and its end tag, its children dropped, and the box of each of
/// its cards empty, the last cell of each row of its `cards`, `name | title | tag | clause | when | used | thumb`, `drawn`, `window`, or
/// `none`, made `empty`, or added when the row stops at `used`.
pub(super) fn unthumbed<'a>(html: &'a str, tags: &[String]) -> Cow<'a, str> {
    let mut out = Cow::Borrowed(html);
    for tag in tags {
        if element_of(&out, tag).is_none() {
            continue;
        }
        let mut done = String::with_capacity(out.len());
        let mut rest: &str = &out;
        while let Some(element) = element_of(rest, tag) {
            let at = element.as_ptr() as usize - rest.as_ptr() as usize;
            let Some(start) = start_tag(element) else { break };
            done.push_str(&rest[..at]);
            done.push_str(&emptied(start));
            done.push_str(&format!("</{tag}>"));
            rest = &rest[at + element.len()..];
        }
        done.push_str(rest);
        out = Cow::Owned(done);
    }
    out
}

/// The start tag of the element of a section Components with the box of each card empty.
fn emptied(start: &str) -> String {
    let Some(from) = start.find("cards=\"").map(|at| at + "cards=\"".len()) else { return start.to_string() };
    let Some(length) = start[from..].find('"') else { return start.to_string() };
    let rows: Vec<String> = start[from..from + length]
        .split(';')
        .map(|row| {
            let mut cells: Vec<&str> = row.split('|').collect();
            match cells.len() {
                0..=5 => {}
                6 => cells.push(" empty"),
                _ => cells[6] = " empty",
            }
            cells.join("|")
        })
        .collect();
    format!("{}{}{}", &start[..from], rows.join(";"), &start[from + length..])
}

/// A drawing of an interaction context where components may be placed: the interaction context, its channel, the drawing, and its html
/// with no thumbnail of the section Components in it.
pub(super) type Scene<'a> = (usize, &'a Item, &'a String, &'a Drawing, Cow<'a, str>);

/// The drawings of the interaction contexts of a model, each once, with no thumbnail of the section Components in them.
pub(super) fn scenes(model: &Model) -> Vec<Scene<'_>> {
    let mut tags: HashMap<&String, Vec<String>> = HashMap::new();
    let mut found = Vec::new();
    for (at, item) in model.items.iter().enumerate().filter(|(_, item)| item.kind == Kind::InteractionContext) {
        let Container::Design(channel) = &item.container else { continue };
        let tags = tags.entry(channel).or_insert_with(|| section_tags(model, channel));
        for drawing in &item.drawings {
            found.push((at, item, channel, drawing, unthumbed(&drawing.html, tags)));
        }
    }
    found
}

/// Whether the drawings of a channel may place a component of a design: its own, or that of the design system it draws with.
fn reaches(model: &Model, own: &str, channel: &str) -> bool {
    own == channel || model.system_of(channel).is_some_and(|system| system.name == own)
}

/// The scenes where a component may be: those of its channel, or of the channels that draw with its design system.
fn scenes_of<'s, 'a>(model: &Model, scenes: &'s [Scene<'a>], index: usize) -> Vec<&'s Scene<'a>> {
    let Container::Design(own) = &model.items[index].container else {
        return Vec::new();
    };
    scenes.iter().filter(|(_, _, channel, ..)| reaches(model, own, channel)).collect()
}

/// The first place of a component, which its thumbnail is drawn from, found as its page finds its places, with nothing that only its
/// page needs: the element as its place writes it, or, empty, the tag to find and the drawing whose scripts draw it, `host`, with the
/// drawings of its next places, `more`, for a component drawn inside others; the channel; and whether it is the frame of the channel.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Thumb {
    pub(super) html: String,
    pub(super) host: Option<(String, String)>,
    pub(super) more: Vec<String>,
    pub(super) channel: String,
    pub(super) frame: bool,
}

/// The first place of a component in the scenes of its model, and how many interaction contexts place it directly; none when nothing
/// places it.
pub(super) fn thumb_of(model: &Model, scenes: &[Scene], index: usize) -> (Option<Thumb>, usize) {
    let Some(tag) = tag_of(model, index) else { return (None, 0) };
    let mine = scenes_of(model, scenes, index);
    let direct: HashSet<usize> = mine.iter().filter(|(.., html)| element_of(html, &tag).is_some()).map(|(at, ..)| *at).collect();
    let qid = format!("`{}`", model.items[index].qid);
    for (_, _, channel, _, html) in &mine {
        if model.frame_of(channel).is_some_and(|(_, frame)| frame.value.contains(qid.as_str()))
            && let Some(start) = element_of(html, &tag).and_then(start_tag)
        {
            return (Some(Thumb { html: format!("{start}</{tag}>"), channel: channel.to_string(), frame: true, ..Thumb::default() }), direct.len());
        }
    }
    for (_, _, channel, _, html) in &mine {
        if let Some(example) = element_of(html, &tag) {
            let whole = example.trim() == html.trim();
            let host = (!whole).then(|| (tag.clone(), html.to_string()));
            return (Some(Thumb { html: example.to_string(), host, channel: channel.to_string(), ..Thumb::default() }), direct.len());
        }
    }
    // Drawn only inside others: the components that use it, then those that use them, the first place and the next ones
    let mut seen = vec![index];
    let mut users = vec![index];
    while !users.is_empty() {
        let used: Vec<String> = users.iter().map(|&user| format!("`{}`", model.items[user].qid)).collect();
        users = (0..model.items.len())
            .filter(|at| !seen.contains(at) && model.items[*at].kind == Kind::Component)
            .filter(|&at| model.items[at].field("uses").is_some_and(|field| used.iter().any(|qid| field.value.contains(qid.as_str()))))
            .collect();
        seen.extend(&users);
        let tags: Vec<String> = users.iter().filter_map(|&user| tag_of(model, user)).collect();
        let mut contexts: Vec<usize> = Vec::new();
        let mut thumb: Option<Thumb> = None;
        for (at, _, channel, _, html) in &mine {
            if contexts.contains(at) || !tags.iter().any(|tag| element_of(html, tag).is_some()) {
                continue;
            }
            contexts.push(*at);
            match thumb.as_mut() {
                None => thumb = Some(Thumb { host: Some((tag.clone(), html.to_string())), channel: channel.to_string(), ..Thumb::default() }),
                Some(first) if first.more.len() < 8 => first.more.push(html.to_string()),
                Some(_) => break,
            }
        }
        if thumb.is_some() {
            return (thumb, direct.len());
        }
    }
    (None, direct.len())
}

/// The places of a component: each element of its tag in the drawings of the interaction contexts of its channel, or of the channels that
/// draw with its design system, alone, as the drawing writes it, the first in each drawing and the same element once; or, when no drawing
/// places it, the first that the scripts of a drawing draw inside the components that use it, nearest first, once per interaction context;
/// with no outline of a device. The frame of a channel is drawn once, empty, see `frame_drawings`. A thumbnail of the section Components is
/// no place.
pub(super) fn component_drawings(model: &Model, index: usize) -> Vec<Drawn> {
    let Some(tag) = tag_of(model, index) else {
        return Vec::new();
    };
    let all = scenes(model);
    let mine = scenes_of(model, &all, index);
    let frames = frame_drawings(model, &mine, index, &tag);
    if !frames.is_empty() {
        return frames;
    }
    let mut looks: HashMap<String, ChannelLook> = HashMap::new();
    let mut found: Vec<Drawn> = Vec::new();
    for (at, context, channel, drawing, html) in mine.iter().copied() {
        let Some(example) = element_of(html, &tag) else { continue };
        if found.iter().any(|drawn| drawn.html == example && drawn.channel == **channel) {
            continue;
        }
        let look = looks.entry(channel.to_string()).or_insert_with(|| look_of(model, channel)).clone();
        let whole = example.trim() == html.trim();
        found.push(place(model, *at, context, channel, drawing, &look, example.to_string(), (!whole).then(|| (tag.clone(), html.to_string()))));
    }
    // Drawn only inside others: the components that use it, then those that use them
    let mut seen = vec![index];
    let mut users = vec![index];
    while found.is_empty() && !users.is_empty() {
        let used: Vec<String> = users.iter().map(|&user| format!("`{}`", model.items[user].qid)).collect();
        users = (0..model.items.len())
            .filter(|at| !seen.contains(at) && model.items[*at].kind == Kind::Component)
            .filter(|&at| model.items[at].field("uses").is_some_and(|field| used.iter().any(|qid| field.value.contains(qid.as_str()))))
            .collect();
        seen.extend(&users);
        let tags: Vec<String> = users.iter().filter_map(|&user| tag_of(model, user)).collect();
        for (at, context, channel, drawing, html) in mine.iter().copied() {
            if !tags.iter().any(|tag| element_of(html, tag).is_some()) || found.iter().any(|drawn| drawn.title.starts_with(&format!("{} ·", context.qid))) {
                continue;
            }
            let look = looks.entry(channel.to_string()).or_insert_with(|| look_of(model, channel)).clone();
            let mut drawn = place(model, *at, context, channel, drawing, &look, String::new(), Some((tag.clone(), html.to_string())));
            drawn.from = drawn.from.replacen("Drawn as", "Drawn inside a component that uses it, as", 1);
            found.push(drawn);
        }
    }
    found
}

/// A component that is the frame of a channel, `- frame:` of the design system that the channel draws with or of its extension, drawn
/// alone, once per channel that it frames, empty, with the attributes that the first drawing that places it gives it, at the size of the
/// screen of the layout in the outline of a device, as the drawings of the channel are; each drawing of the channel being the frame whole,
/// with the interaction context in it, they show nothing of the frame that this one does not. None for another component, or a frame that
/// no drawing places; a switch by the channel when it frames several.
fn frame_drawings(model: &Model, mine: &[&Scene], index: usize, tag: &str) -> Vec<Drawn> {
    let qid = format!("`{}`", model.items[index].qid);
    let mut found: Vec<Drawn> = Vec::new();
    for (at, context, channel, drawing, html) in mine.iter().copied() {
        if found.iter().any(|drawn| drawn.channel == **channel) || !model.frame_of(channel).is_some_and(|(_, frame)| frame.value.contains(qid.as_str())) {
            continue;
        }
        let Some(start) = element_of(html, tag).and_then(start_tag) else { continue };
        let look = look_of(model, channel);
        let mut drawn = place(model, *at, context, channel, drawing, &look, format!("{start}</{tag}>"), None);
        drawn.name = channel.to_string();
        drawn.device = true;
        drawn.from = drawn.from.replacen("Drawn as", "Drawn empty, the frame of the channel, with the attributes", 1).replacen(" places it,", " gives it,", 1);
        found.push(drawn);
    }
    if found.len() == 1 {
        found[0].name.clear();
    }
    found
}

/// The start tag of an element as written, up to its `>` outside the quotes of its attributes.
pub(super) fn start_tag(element: &str) -> Option<&str> {
    // A quote opens a value only right after its `=`, spaces between, so that `title=it's` is a value with no quotes
    let mut quote: Option<char> = None;
    let mut valued = false;
    for (at, c) in element.char_indices() {
        match (quote, c) {
            (Some(open), _) if c == open => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') if valued => quote = Some(c),
            (None, '>') => return Some(&element[..=at]),
            (None, '=') => valued = true,
            (None, c) if c.is_whitespace() => {}
            _ => valued = false,
        }
        if quote.is_some() {
            valued = false;
        }
    }
    None
}

/// A place of a component, in a drawing of an interaction context: the element alone as the drawing writes it, `html`, or, empty, the
/// first of its tag that the scripts of the drawing draw; with the drawing it is in, `host`.
#[allow(clippy::too_many_arguments)]
pub(super) fn place(model: &Model, at: usize, context: &Item, channel: &str, drawing: &Drawing, look: &ChannelLook, html: String, host: Option<(String, String)>) -> Drawn {
    let (place, short) = match &drawing.name {
        Some(name) => (format!("{}, {name}", context.qid), format!("{} · {name}", context.id)),
        None => (context.qid.clone(), context.id.clone()),
    };
    let how = format!("as {place} places it");
    Drawn {
        name: short,
        html,
        host,
        channel: channel.to_string(),
        head: look.head.clone(),
        themes: look.themes.clone(),
        layouts: look.layouts.clone(),
        opens: look.opens.clone(),
        from: format!("Drawn {how}, from {}, profile {channel}", look.from),
        anatomy: anatomy_of(model, at, drawing.name.as_deref()),
        title: format!("{} · anatomy", context.qid),
        device: false,
    }
}

/// The first element of a tag in a drawing, as written: its start tag, what it holds, with the elements of the same tag inside it, and its
/// end tag.
pub(super) fn element_of<'a>(html: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let opens = |at: usize| html[at..].starts_with(&open) && html[at + open.len()..].starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/');
    let start = html.match_indices(&open).map(|(at, _)| at).find(|&at| opens(at))?;
    let mut depth = 0;
    let mut at = start;
    while at < html.len() {
        if opens(at) {
            depth += 1;
            at += open.len();
        } else if html[at..].starts_with(&close) {
            depth -= 1;
            at += close.len();
            if depth == 0 {
                return Some(&html[start..at]);
            }
        } else {
            at += html[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements() {
        let html = "<pos-frame user=\"AN\" active=\"Sales > all\">\n  <pos-lines total=\"€3\"><pos-lines nested></pos-lines></pos-lines>\n  <pos-lines-x></pos-lines-x>\n</pos-frame>";
        assert_eq!(element_of(html, "pos-lines"), Some("<pos-lines total=\"€3\"><pos-lines nested></pos-lines></pos-lines>"));
        assert_eq!(element_of(html, "pos-lines-x"), Some("<pos-lines-x></pos-lines-x>"));
        assert_eq!(element_of(html, "pos-frame"), Some(html));
        assert_eq!(element_of(html, "pos-tip"), None);
    }

    #[test]
    fn start_tags() {
        let html = "<pos-frame user=\"AN\" active=\"Sales > all\" note='a \"b\" > c'>\n  <pos-lines></pos-lines>\n</pos-frame>";
        assert_eq!(start_tag(html), Some("<pos-frame user=\"AN\" active=\"Sales > all\" note='a \"b\" > c'>"));
        assert_eq!(start_tag("<pos-frame>"), Some("<pos-frame>"));
        assert_eq!(start_tag("<pos-frame title=\"open"), None);
        assert_eq!(start_tag("<x title=it's hidden>rest"), Some("<x title=it's hidden>"));
        assert_eq!(start_tag("<x title = 'a > b'>"), Some("<x title = 'a > b'>"));
    }

    #[test]
    fn thumbnails_are_left_out() {
        let tags = vec!["x-design-components".to_string()];
        let html = "<x-frame>\n<x-menu items=\"a\"></x-menu>\n<x-design-components cards=\"Menu | Menu | x-menu | The menu | a menu is asked for | used by 1 | drawn; Tip | Tip | x-tip | A tip | | | none; Bar | Bar | x-bar | A bar | a bar | used by 2\">\n<x-menu items=\"b\"></x-menu><x-design-components cards=\"Menu | | | | | | empty\"></x-design-components>\n</x-design-components>\n</x-frame>";
        let left = unthumbed(html, &tags);
        assert_eq!(
            left,
            "<x-frame>\n<x-menu items=\"a\"></x-menu>\n<x-design-components cards=\"Menu | Menu | x-menu | The menu | a menu is asked for | used by 1 | empty; Tip | Tip | x-tip | A tip | | | empty; Bar | Bar | x-bar | A bar | a bar | used by 2| empty\"></x-design-components>\n</x-frame>"
        );
        assert_eq!(element_of(&left, "x-menu"), Some("<x-menu items=\"a\"></x-menu>"));
        assert!(matches!(unthumbed("<x-frame></x-frame>", &tags), Cow::Borrowed(_)));
        // A thumbnail before any other place is none
        let only = "<x-design-components cards=\"Menu | | | | | | drawn\"><x-menu></x-menu></x-design-components>";
        assert_eq!(element_of(&unthumbed(only, &tags), "x-menu"), None);
        // A model with no component that draws the section leaves a drawing as it is
        assert!(matches!(unthumbed(only, &[]), Cow::Borrowed(_)));
    }
}
