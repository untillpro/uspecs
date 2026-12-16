//! The drawings of the design: an interaction context, or a component alone, drawn in a frame of its own, and the buttons of its anatomy
//! and of the navigation map of its channel.

use super::*;

/// Where an item of the design is, in the kind line of its page: its channel, or its design system.
pub(super) fn design_place(model: &Model, state: State, design: &str) -> Element {
    if model.design_system(design).is_some() {
        return system_link(model, state, design);
    }
    match model.resolve(&format!("`{design}`")) {
        Some(channel) => chip(model, state, channel),
        None => rsx! { span { "{design}" } },
    }
}

/// The page of a design system, by its name: the page of its folder for one of the product, `design/ds/<name>`, or its page in the
/// Library of the hub for one that the product takes from there.
pub(super) fn system_page(model: &Model, name: &str) -> Option<Page> {
    let system = model.design_system(name)?;
    Some(match system.of {
        DesignOf::System { library: true } => library_page(&format!("design-systems/{name}")),
        _ => collection_page_of(model, &system.folder),
    })
}

/// A link to the page of a design system, by its name: of the product, with the icon of a design system; of the Library, which the
/// product takes, a link to it there, as everything taken from the Library is; its name alone when the product has no design system of
/// that name.
pub(super) fn system_link(model: &Model, state: State, name: &str) -> Element {
    let Some(open) = system_page(model, name) else {
        return rsx! { span { "{name}" } };
    };
    if matches!(open, Page::Hub(_)) {
        return library_chip(state, &format!("design-systems/{name}"), name, "");
    }
    rsx! {
        a { class: "chip", title: "A design system of the product", onclick: move |event| state.click(&event, open.clone()),
            span { class: "fi product", {icon("design-system")} }
            span { class: "sh-ref", "{name}" }
        }
    }
}

/// The design of a Channel, a row of its fields that opens the folder of its design, with its interaction contexts; none for another
/// item, or a channel with no design.
pub(super) fn channel_design(model: &Model, state: State, index: usize) -> Option<Element> {
    let id = model.items[index].id.clone();
    let path = format!("design/channels/{id}");
    if model.items[index].kind != Kind::Channel || !model.index_by_path.contains_key(&path) {
        return None;
    }
    let held: Vec<String> = model
        .items
        .iter()
        .filter(|item| item.kind == Kind::InteractionContext && item.container == Container::Design(id.clone()))
        .map(|item| item.id.clone())
        .collect();
    let open = collection_page_of(model, &path);
    Some(rsx! {
        dt { "Design" }
        dd {
            a { class: "sh-ref", onclick: move |event| state.click(&event, open.clone()), "{path}" }
            if !held.is_empty() { span { class: "nm", " {held.join(\", \")}" } }
        }
    })
}

/// A drawing that the section Drawing shows: its name in its switch, none for the one drawing of an interaction context with no named ones;
/// its html, a drawing of an interaction context, or the element of a component alone, with its tag and the drawing it is placed in, `host`,
/// whose width and ground it takes from where it is there; the channel that draws it, the files of its design system and of its extension,
/// and the themes and the layouts of its design system, each layout with the size of its screen, if it gives one, and the layout that its
/// channel design opens in, `opens`, if it names one; what it is drawn from; the anatomy that opens at it, if any; and whether it is drawn in
/// the outline of a device at the size of the screen of the layout when it gives one, `device`, a drawing of an interaction context or the
/// frame of a channel alone, never another component alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Drawn {
    pub(super) name: String,
    pub(super) html: String,
    pub(super) host: Option<(String, String)>,
    pub(super) channel: String,
    pub(super) head: String,
    pub(super) themes: Vec<String>,
    pub(super) layouts: Vec<Layout>,
    pub(super) opens: Option<String>,
    pub(super) from: String,
    pub(super) anatomy: Option<String>,
    pub(super) title: String,
    pub(super) device: bool,
}

/// What draws the drawings of a channel: the styles and the scripts of the design system that its channel design names, then those of
/// its extension, as the anatomy that the checker writes loads them, the themes and the layouts that the design system names, the layout
/// that the channel design opens in, if it names one, and the folders they are from. Its files are read with each drawing, so that it follows them as they change.
#[derive(Clone)]
pub(super) struct ChannelLook {
    pub(super) head: String,
    pub(super) themes: Vec<String>,
    pub(super) layouts: Vec<Layout>,
    pub(super) opens: Option<String>,
    pub(super) from: String,
}

pub(super) fn look_of(model: &Model, channel: &str) -> ChannelLook {
    let system = model.system_of(channel);
    let shared = system.map(|system| model.root.join(&system.folder));
    let own_path = format!("design/channels/{channel}/ds");
    let own = model.root.join(&own_path);
    let read = |folder: Option<&std::path::Path>, name: &str| folder.and_then(|folder| std::fs::read_to_string(folder.join(name)).ok()).unwrap_or_default();
    let (shared, own) = (shared.as_deref(), Some(own.as_path()));
    let mut head = String::new();
    for (folder, name) in [(shared, "tokens.css"), (shared, "assets.css"), (shared, "components.css"), (own, "assets.css"), (own, "components.css")] {
        let text = read(folder, name);
        if !text.is_empty() {
            head.push_str(&format!("<style>\n{text}\n</style>\n"));
        }
    }
    for folder in [shared, own] {
        let text = read(folder, "components.js");
        if !text.is_empty() {
            head.push_str(&format!("<script>\n{text}\n</script>\n"));
        }
    }
    // The design system by its folder, one of the Library by its place there
    let mut from: Vec<String> = Vec::new();
    if let Some(system) = system.filter(|_| shared.is_some_and(std::path::Path::is_dir)) {
        from.push(match system.of {
            DesignOf::System { library: true } => format!("library/design-systems/{}", system.name),
            _ => system.folder.clone(),
        });
    }
    if own.is_some_and(std::path::Path::is_dir) {
        from.push(own_path);
    }
    let layouts = model.layouts_of(channel);
    let opens = layouts.first().map(|layout| layout.name.clone());
    ChannelLook { head, themes: model.themes_of(channel), layouts, opens, from: from.join(" and ") }
}

/// The anatomy of an interaction context that the checker writes beside its file, if it has, at a named drawing. Whether it is up to
/// date is for `uspecs.py` to say, which compares it with what it writes: a time does not, as the checker writes a page only when it changes.
pub(super) fn anatomy_of(model: &Model, index: usize, drawing: Option<&str>) -> Option<String> {
    let page = model.files[model.items[index].file].strip_suffix(".md").map(|stem| format!("{stem}.html")).filter(|page| model.root.join(page).is_file());
    page.map(|page| drawing.map_or_else(|| page.clone(), |name| format!("{page}#{}", fragment(name))))
}

/// The navigation map of a channel that the checker writes in the folder of its design, if it has: its page, and the title of its
/// window.
pub(super) fn map_of(model: &Model, channel: &str) -> Option<(String, String)> {
    let page = format!("design/channels/{channel}/index.html");
    model.root.join(&page).is_file().then(|| (page.clone(), format!("{channel} · navigation map")))
}

/// The section Drawing of an interaction context or of a component, with the number of its drawings: the drawings of an interaction
/// context, and a component alone in each place that a drawing gives it, or inside the components that use it when none does; with the
/// button of the navigation map of its channel on the page of an interaction context; none when it has no drawing.
pub(super) fn drawing_view(model: &Model, index: usize) -> Option<(usize, Element)> {
    let item = &model.items[index];
    let Container::Design(channel) = &item.container else {
        return None;
    };
    let (drawings, map) = match item.kind {
        Kind::InteractionContext => {
            let look = look_of(model, channel);
            let drawings: Vec<Drawn> = item
                .drawings
                .iter()
                .map(|drawing| {
                    let anatomy = anatomy_of(model, index, drawing.name.as_deref());
                    Drawn {
                        name: drawing.name.clone().unwrap_or_default(),
                        html: drawing.html.clone(),
                        host: None,
                        channel: channel.clone(),
                        head: look.head.clone(),
                        themes: look.themes.clone(),
                        layouts: look.layouts.clone(),
                        opens: look.opens.clone(),
                        from: format!("Drawn from {}, profile {channel}", look.from),
                        anatomy,
                        title: format!("{} · anatomy", item.qid),
                        device: true,
                    }
                })
                .collect();
            (drawings, map_of(model, channel))
        }
        Kind::Component => (component_drawings(model, index), None),
        _ => (Vec::new(), None),
    };
    if drawings.is_empty() {
        return None;
    }
    let count = drawings.len();
    Some((count, rsx! {
        DrawingView { key: "{item.qid}", id: format!("drawing-{}", item.qid.replace('/', "-")), drawings, root: model.root.to_string_lossy().into_owned(), map }
    }))
}

/// The places of a component: each element of its tag in the drawings of the interaction contexts of its channel, or of the channels that
/// draw with its design system, alone, as the drawing writes it, the first in each drawing and the same element once; or, when no drawing places it, the
/// first that the scripts of a drawing draw inside the components that use it, nearest first, once per interaction context; with no outline
/// of a device. The frame of a channel is drawn once, empty, see `frame_drawings`.
pub(super) fn component_drawings(model: &Model, index: usize) -> Vec<Drawn> {
    let tag_of = |at: usize| model.items[at].field("tag").map(|field| field.value.trim().trim_matches('`').to_string());
    let Some(tag) = tag_of(index) else {
        return Vec::new();
    };
    let frames = frame_drawings(model, index, &tag);
    if !frames.is_empty() {
        return frames;
    }
    let mut looks: HashMap<String, ChannelLook> = HashMap::new();
    let mut found: Vec<Drawn> = Vec::new();
    for (at, context, channel, drawing) in drawings_of(model, index) {
        let Some(example) = element_of(&drawing.html, &tag) else { continue };
        if found.iter().any(|drawn| drawn.html == example && drawn.channel == *channel) {
            continue;
        }
        let look = looks.entry(channel.clone()).or_insert_with(|| look_of(model, channel)).clone();
        let whole = example.trim() == drawing.html.trim();
        found.push(place(model, at, context, channel, drawing, &look, example.to_string(), (!whole).then(|| (tag.clone(), drawing.html.clone()))));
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
        let tags: Vec<String> = users.iter().filter_map(|&user| tag_of(user)).collect();
        for (at, context, channel, drawing) in drawings_of(model, index) {
            if !tags.iter().any(|tag| element_of(&drawing.html, tag).is_some()) || found.iter().any(|drawn| drawn.title.starts_with(&format!("{} ·", context.qid))) {
                continue;
            }
            let look = looks.entry(channel.clone()).or_insert_with(|| look_of(model, channel)).clone();
            let mut drawn = place(model, at, context, channel, drawing, &look, String::new(), Some((tag.clone(), drawing.html.clone())));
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
pub(super) fn frame_drawings(model: &Model, index: usize, tag: &str) -> Vec<Drawn> {
    let qid = format!("`{}`", model.items[index].qid);
    let mut found: Vec<Drawn> = Vec::new();
    for (at, context, channel, drawing) in drawings_of(model, index) {
        if found.iter().any(|drawn| drawn.channel == *channel) || !model.frame_of(channel).is_some_and(|(_, frame)| frame.value.contains(qid.as_str())) {
            continue;
        }
        let Some(start) = element_of(&drawing.html, tag).and_then(start_tag) else { continue };
        let look = look_of(model, channel);
        let mut drawn = place(model, at, context, channel, drawing, &look, format!("{start}</{tag}>"), None);
        drawn.name = channel.clone();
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
    let mut quote: Option<char> = None;
    for (at, c) in element.char_indices() {
        match (quote, c) {
            (Some(open), _) if c == open => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(&element[..=at]),
            _ => {}
        }
    }
    None
}

/// The drawings of the interaction contexts where a component may be: those of its channel, or of the channels that draw with its design
/// system, each with its interaction context and its channel.
pub(super) fn drawings_of(model: &Model, index: usize) -> Vec<(usize, &Item, &String, &Drawing)> {
    let Container::Design(own) = &model.items[index].container else {
        return Vec::new();
    };
    model
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.kind == Kind::InteractionContext)
        .filter_map(|(at, item)| match &item.container {
            Container::Design(channel) if own == channel || model.system_of(channel).is_some_and(|system| system.name == *own) => Some((at, item, channel)),
            _ => None,
        })
        .flat_map(|(at, item, channel)| item.drawings.iter().map(move |drawing| (at, item, channel, drawing)))
        .collect()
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

/// The button that opens a page that the checker writes in a window of its own.
pub(super) fn open_page_button(root: &str, page: &str, title: &str, label: &str) -> Element {
    let (root, page, title) = (std::path::PathBuf::from(root), page.to_string(), title.to_string());
    let file = page.split('#').next().unwrap_or(&page);
    let tip = format!("Opens {file}, which the checker writes, in a window of its own");
    rsx! {
        button { class: "sh-btn ghost sm", title: "{tip}", onclick: move |_| crate::anatomy::open(&root, &page, &title),
            {icon("popout")}
            "{label}"
        }
    }
}

/// The outline of a device around a drawing of an interaction context, or the frame of a channel alone, at the size of the screen of a
/// layout that gives one, as the anatomy that the checker writes draws it: a rounded dark bezel, one look for any layout; the drawing fills
/// the screen, each element on a line of its own across its width, as in the flow of a page, and the lines down to its foot.
pub(super) const DEVICE_STYLE: &str = "\n[data-uspecsui-device]{width:fit-content;margin:0 auto;padding:12px;border-radius:36px;background:#1b1b1d;box-shadow:inset 0 0 0 1px #3c3c40,0 8px 24px rgba(0,0,0,.25)}\n[data-uspecsui-screen]{display:flex;flex-wrap:wrap;align-content:stretch;overflow:auto;border-radius:24px;background:#fff}\n[data-uspecsui-screen]>*{flex:1 1 100%}\n";

/// The page listens once for the heights that the frames of the drawings tell it, and tells a frame its zoom once it is ready.
pub(super) const DRAWING_HEIGHTS: &str = r#"if (!window.uspecsuiDrawings) {
  window.uspecsuiDrawings = true;
  window.addEventListener('message', (event) => {
    const data = event.data;
    const frame = data && data.uspecsuiDrawing && document.getElementById(data.uspecsuiDrawing);
    if (!frame) return;
    if (data.height) frame.style.height = data.height + 'px';
    if (data.ready) frame.contentWindow.postMessage({ uspecsuiZoom: frame.dataset.zoom }, '*');
  });
}"#;

/// Tells the frame of each drawing its zoom, as it changed.
const DRAWING_ZOOM: &str = "document.querySelectorAll('.sh-drawing iframe').forEach((frame) => frame.contentWindow.postMessage({ uspecsuiZoom: frame.dataset.zoom }, '*'));";

/// The next step of 25% of the zoom of a drawing, up or down from a scale, from 25% to 200%; one that Fit has under 25% goes no further
/// down.
fn stepped(scale: f64, up: bool) -> f64 {
    let step = if up { ((scale * 4.0) + 0.001).floor() + 1.0 } else { ((scale * 4.0) - 0.001).ceil() - 1.0 };
    let next = step.clamp(1.0, 8.0) / 4.0;
    if up { next } else { next.min(scale) }
}

/// What the section Drawing holds: a sandboxed frame of its own, which nothing of uspecsui reaches, under a bar of a switch of its drawings when it has several,
/// the named drawings of an interaction context or the places of a component, and of the theme and of the layout when the design system names
/// several, the first on, a choice drawing it again, and its zoom, with the buttons and the wheel of every other one, and its real size,
/// none kept; the button that opens the anatomy of the drawing
/// shown, at its named drawing, where its parts are named under the mouse; and that of the navigation map of its channel, `map`, if any.
#[component]
pub(super) fn DrawingView(id: String, drawings: Vec<Drawn>, root: String, map: Option<(String, String)>) -> Element {
    let mut drawing = use_signal(|| None::<String>);
    let mut theme = use_signal(|| None::<String>);
    let mut layout = use_signal(|| None::<String>);
    // The zoom, none at Fit, and the scale that Fit comes to, which the frame tells the page as it draws
    let mut zoom = use_signal(|| None::<f64>);
    let mut fitted = use_signal(|| 1.0_f64);
    use_hook(move || {
        let _ = document::eval(DRAWING_HEIGHTS);
        spawn(async move {
            let mut scales = document::eval(
                "window.addEventListener('message', (event) => { const data = event.data; if (!data || !data.uspecsuiDrawing || !(data.fit || data.by)) return; if (data.by && !window.shWheelOn(document.getElementById(data.uspecsuiDrawing))) return; dioxus.send([data.by || 0, data.scale || 0]); }); await new Promise(() => {});",
            );
            // The scale of Fit, or a step of the wheel, up or down
            while let Ok((by, scale)) = scales.recv::<(i8, f64)>().await {
                if by == 0 {
                    fitted.set(scale);
                } else {
                    let scale = zoom.peek().unwrap_or(*fitted.peek());
                    let next = stepped(scale, by > 0);
                    // At its end it stays as it is, at Fit too
                    if next != scale {
                        zoom.set(Some(next));
                    }
                }
            }
        });
    });
    use_effect(move || {
        zoom.read();
        let _ = document::eval(DRAWING_ZOOM);
    });
    let scale = zoom().unwrap_or(fitted());
    let percent = (scale * 100.0).round() as i64;
    let fit = zoom().is_none();
    let zoom_told = zoom().map_or_else(|| "fit".to_string(), |zoom| zoom.to_string());
    let chosen = |choice: Option<String>, names: &[String]| choice.filter(|name| names.contains(name)).or_else(|| names.first().cloned());
    let names: Vec<String> = drawings.iter().map(|drawn| drawn.name.clone()).filter(|name| !name.is_empty()).collect();
    let drawing_on = chosen(drawing(), &names);
    let shown = drawings.iter().find(|drawn| Some(&drawn.name) == drawing_on.as_ref()).or(drawings.first()).cloned().unwrap_or_default();
    let Drawn { html, host, channel, head, themes, layouts, opens, from, anatomy, title, device, .. } = shown;
    let theme_on = chosen(theme(), &themes);
    let layout_names: Vec<String> = layouts.iter().map(|layout| layout.name.clone()).collect();
    let layout_on = chosen(layout().or(opens), &layout_names);
    let size = layouts.iter().find(|layout| Some(&layout.name) == layout_on.as_ref()).and_then(|layout| layout.size).filter(|_| device);
    let mut root_attributes = format!(r#"data-profile="{channel}""#);
    if let Some(theme) = &theme_on {
        root_attributes.push_str(&format!(r#" data-theme="{theme}""#));
    }
    if let Some(layout) = &layout_on {
        root_attributes.push_str(&format!(r#" data-layout="{layout}""#));
    }
    let script = DRAWING_SCRIPT.replace("__ID__", &id);
    // A drawing of an interaction context, or the frame of a channel alone, in a layout that gives the size of its screen: inside the
    // outline of a device of that size
    let (html, device_style) = match size {
        Some((width, height)) => (format!("<div data-uspecsui-device>\n<div data-uspecsui-screen style=\"width:{width}px;height:{height}px\">\n{html}\n</div>\n</div>"), DEVICE_STYLE),
        None => (html, ""),
    };
    // An element alone, in the flow of the page, beside its drawing, drawn out of sight, which it takes its width and its ground from
    let body = match &host {
        Some((tag, drawing)) => format!(
            "<body class=\"alone\">\n<div data-uspecsui-host=\"{tag}\" aria-hidden=\"true\" style=\"position:fixed;left:0;top:0;width:100%;visibility:hidden;pointer-events:none\">\n{drawing}\n</div>\n{html}"
        ),
        None => format!("<body>\n{html}"),
    };
    let srcdoc = format!(
        "<!doctype html>\n<html lang=\"en\" {root_attributes}>\n<head>\n<meta charset=\"utf-8\">\n{head}<style>body{{margin:0}} body.alone{{padding:16px}} body.alone>:not(script):not([data-uspecsui-host]){{position:static !important}}{device_style}</style>\n</head>\n{body}\n<script>\n{script}\n</script>\n</body>\n</html>"
    );
    rsx! {
        // Over the frame, as the section draws the heading: the named drawings first, which name themselves, then the switches
        div { class: "sh-drawbar",
            if names.len() > 1 {
                span { class: "sh-seg", role: "group", "aria-label": "Drawing",
                    for name in names.iter().cloned() {
                        button {
                            key: "{name}",
                            class: if drawing_on.as_ref() == Some(&name) { "on" } else { "" },
                            onclick: { let name = name.clone(); move |_| drawing.set(Some(name.clone())) },
                            "{name}"
                        }
                    }
                }
            }
            span { class: "switches",
                if themes.len() > 1 {
                    span { class: "switch",
                        "Theme"
                        span { class: "sh-seg", role: "group", "aria-label": "Theme",
                            for name in themes.iter().cloned() {
                                button {
                                    key: "{name}",
                                    class: if theme_on.as_ref() == Some(&name) { "on" } else { "" },
                                    onclick: { let name = name.clone(); move |_| theme.set(Some(name.clone())) },
                                    "{name}"
                                }
                            }
                        }
                    }
                }
                if layout_names.len() > 1 {
                    span { class: "switch",
                        "Layout"
                        span { class: "sh-seg", role: "group", "aria-label": "Layout",
                            for name in layout_names.iter().cloned() {
                                button {
                                    key: "{name}",
                                    class: if layout_on.as_ref() == Some(&name) { "on" } else { "" },
                                    onclick: { let name = name.clone(); move |_| layout.set(Some(name.clone())) },
                                    "{name}"
                                }
                            }
                        }
                    }
                }
                span { class: "switch",
                    "Zoom"
                    span { class: "sh-seg", role: "group", "aria-label": "Zoom",
                        button { title: "Zoom out", aria_label: "Zoom out", disabled: scale <= 0.25, onclick: move |_| zoom.set(Some(stepped(scale, false))), {icon("minus")} }
                        button { class: if fit { "" } else { "on" }, title: "Its real size", onclick: move |_| zoom.set(Some(1.0)), "{percent}%" }
                        button { title: "Zoom in", aria_label: "Zoom in", disabled: scale >= 2.0, onclick: move |_| zoom.set(Some(stepped(scale, true))), {icon("plus")} }
                        button { class: if fit { "on" } else { "" }, title: "Fit", aria_label: "Fit", onclick: move |_| zoom.set(None), {icon("fit")} }
                    }
                }
                if let Some(page) = &anatomy {
                    {open_page_button(&root, page, &title, "Anatomy")}
                }
                if let Some((page, title)) = &map {
                    {open_page_button(&root, page, title, "Navigation map")}
                }
            }
        }
        div { class: "sh-drawing",
            iframe { id: "{id}", "data-zoom": "{zoom_told}", title: "The drawing of {channel}", "sandbox": "allow-scripts", srcdoc: "{srcdoc}" }
        }
        if !from.is_empty() { p { class: "sh-drawing-from", "{from}" } }
    }
}

/// A name in the address of a page, after `#`, its characters but letters, digits, and `-._~` escaped, as the page decodes them.
pub(super) fn fragment(name: &str) -> String {
    name.bytes().map(|byte| if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) { (byte as char).to_string() } else { format!("%{byte:02X}") }).collect()
}

/// The parts of an interaction context, with their count, the section Parts of its page: the components that its drawings use, what each
/// does there, the steps it serves, and the fields it shows; none for one with no parts.
pub(super) fn parts_view(model: &Model, state: State, index: usize) -> Option<(usize, Element)> {
    let parts = model.items[index].parts.clone();
    let from = model.items[index].file;
    if parts.is_empty() {
        return None;
    }
    Some((parts.len(), rsx! {
        table { class: "sh-links parts",
            tr { th { "Component" } th { "Does" } th { "Steps" } th { "Shows" } }
            for (at, part) in parts.iter().enumerate() {
                tr { key: "{at}",
                    td {
                        match model.resolve(&format!("`{}`", part.component)) {
                            Some(component) => rsx! { span { class: "cell", {chip(model, state, component)} } },
                            None => rsx! { span { class: "sh-mono", "{part.component}" } },
                        }
                    }
                    td { class: "nm", "{part.does}" }
                    td { class: "steps", {rich(model, state, from, &part.steps.iter().map(|step| format!("[{step}]")).collect::<Vec<_>>().join(", "))} }
                    td { {rich(model, state, from, part.shows.as_deref().unwrap_or_default())} }
                }
            }
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_steps() {
        assert_eq!((stepped(1.0, true), stepped(1.0, false)), (1.25, 0.75));
        assert_eq!((stepped(0.64, true), stepped(0.64, false)), (0.75, 0.5));
        assert_eq!((stepped(2.0, true), stepped(0.2, false)), (2.0, 0.2));
    }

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
    }

    #[test]
    fn fragments() {
        assert_eq!(fragment("At a table"), "At%20a%20table");
        assert_eq!(fragment("Partly paid by another guest"), "Partly%20paid%20by%20another%20guest");
        assert_eq!(fragment("Café, 2"), "Caf%C3%A9%2C%202");
    }
}
