//! The page of a use case, its sections apart and its paths first among them: under its head, a bar of its sections, each with its
//! count, which stays over the page as it scrolls, the section in view marked, and a click going to it, and at its end Collapse all, or
//! Expand all; each section under a rule, its heading in capitals, which a click folds; Conditions, the precondition and the guarantees; Paths, under a thick rule, the main path a
//! card, under each of its steps the extensions that start at it, a chip each by how it ends, and those of any step in its head, then
//! each extension a card, its rail by how it ends, which a click on its head folds; then the requirements, a card each, what it links,
//! what links it, its open questions, and its problems. What is folded is kept while the window is open, by the page, in
//! `State::sections`.

use super::*;

/// The fields of a use case that its section Conditions shows, and not its head.
pub(super) const CONDITIONS: [&str; 3] = ["precondition", "success_guarantee", "minimal_guarantee"];

/// The id of the section Paths on the page, which a chip of an extension and a step of a requirement scroll in.
const PATHS: &str = "sec-paths";

/// The script of the bar of the sections, run once: it marks the section in view as the page scrolls or changes, the last whose top is
/// under the bar, or the one a click went to until the reader scrolls, and `shGo` scrolls the page to an element, under the bar, and
/// marks it for a moment.
pub(super) const SECTIONS_SCRIPT: &str = r#"(function () {
  if (window.shGo) return;
  var picked = null;
  function page() { return document.querySelector('main.page'); }
  // The bottom of the bar as it stays over the page, from the top of the page: it sticks at its top within the padding of the page
  function under(scroller, bar) {
    return bar ? bar.offsetHeight + (parseFloat(getComputedStyle(bar).top) || 0) + (parseFloat(getComputedStyle(scroller).paddingTop) || 0) : 0;
  }
  function within(scroller, target) { return target.getBoundingClientRect().top - scroller.getBoundingClientRect().top; }
  function mark() {
    var scroller = page();
    var bar = scroller && scroller.querySelector('.sh-secbar');
    if (!bar) return;
    var links = bar.querySelectorAll('a[data-section]');
    var shown = picked && bar.querySelector('a[data-section="' + picked + '"]') ? picked : null;
    if (!shown) {
      var limit = under(scroller, bar) + 24;
      scroller.querySelectorAll('.sh-psec').forEach(function (section) { if (within(scroller, section) <= limit) shown = section.id; });
    }
    if (!shown && links.length) shown = links[0].getAttribute('data-section');
    links.forEach(function (link) {
      var on = link.getAttribute('data-section') === shown;
      if (on && !link.hasAttribute('aria-current')) link.setAttribute('aria-current', 'location');
      if (!on && link.hasAttribute('aria-current')) link.removeAttribute('aria-current');
    });
  }
  var queued = false;
  function soon() {
    if (queued) return;
    queued = true;
    requestAnimationFrame(function () { queued = false; mark(); });
  }
  document.addEventListener('scroll', soon, true);
  ['wheel', 'keydown', 'mousedown', 'touchstart'].forEach(function (name) {
    document.addEventListener(name, function () { picked = null; }, true);
  });
  new MutationObserver(soon).observe(document.body, { childList: true, subtree: true, characterData: true });
  window.shGo = function (id, section, flash) {
    setTimeout(function () {
      var scroller = page();
      var target = document.getElementById(id);
      if (!scroller || !target) return;
      picked = section;
      var top = within(scroller, target) + scroller.scrollTop - under(scroller, scroller.querySelector('.sh-secbar')) - 12;
      scroller.scrollTo({ top: Math.max(0, top), behavior: 'smooth' });
      if (flash) {
        target.classList.remove('sh-flash');
        void target.offsetWidth;
        target.classList.add('sh-flash');
      }
      mark();
    }, 60);
  };
})();"#;

impl State {
    /// Folds or unfolds a section or a path of a page, by its key, `shop:UC-3#sec-links`.
    pub(super) fn set_folded(mut self, key: &str, folded: bool) {
        if self.sections.peek().contains(key) != folded {
            let mut sections = self.sections.write();
            if folded {
                sections.insert(key.to_string());
            } else {
                sections.remove(key);
            }
        }
    }

    fn toggle_folded(self, key: &str) {
        let folded = self.sections.peek().contains(key);
        self.set_folded(key, !folded);
    }

    /// Opens every section and path of a page, so that what the panel or the search picks on it is drawn.
    pub(super) fn unfold_page(mut self, page: &Page) {
        let Page::Item(key) = page else { return };
        let prefix = format!("{key}#");
        if self.sections.peek().iter().any(|folded| folded.starts_with(&prefix)) {
            self.sections.write().retain(|folded| !folded.starts_with(&prefix));
        }
    }
}

/// The key of a section or a path of a page in `State::sections`.
fn fold_key(page: &str, id: &str) -> String {
    format!("{page}#{id}")
}

/// The id of a path on the page of its use case, by its label, e.g. `path-2a`.
fn path_id(label: &str) -> String {
    format!("path-{label}")
}

/// The step where an extension starts, by its label, as `check.py` reads it: `2` for `2a`, `2a1` for `2a1a`, and `*` for `*a`, which
/// starts at any step.
pub(super) fn anchor_of(label: &str) -> &str {
    label.char_indices().last().map_or("", |(at, _)| &label[..at])
}

/// Scrolls the page to an element of it, by its id, under the bar of the sections, the section `section` marked in the bar, and the
/// element marked for a moment when `flash`.
fn go_to(id: &str, section: &str, flash: bool) {
    let (id, section) = (serde_json::to_string(id).unwrap_or_default(), serde_json::to_string(section).unwrap_or_default());
    let _ = document::eval(&format!("window.shGo && window.shGo({id}, {section}, {flash});"));
}

/// A section of the page of a use case: its id on the page, its heading, its count, whether it is the section that the page is about,
/// its action, and what it holds.
struct Section {
    id: &'static str,
    heading: &'static str,
    count: usize,
    emphasis: bool,
    action: Option<Element>,
    body: Element,
}

/// The sections of the page of a use case, after its head, its description, its fields, and its body: the bar of them, then each.
pub(super) fn use_case_sections(model: &Model, state: State, index: usize, own: &[usize], requirements: &[usize], todos: &[(usize, String, bool)], problems: &[usize]) -> Element {
    let item = &model.items[index];
    let page = key_of(model, index);
    let conditions: Vec<&uspecs_model::Field> = CONDITIONS.iter().filter_map(|key| item.field(key)).collect();
    let paths: Vec<usize> = model.parts(index).filter(|&part| model.items[part].kind == Kind::Path).collect();
    let main = paths.iter().copied().find(|&path| model.items[path].label == "main");
    let extensions: Vec<usize> = paths.iter().copied().filter(|&path| model.items[path].label != "main").collect();
    let targets = link_targets(model, own);
    let sources = link_sources(model, index, own);
    let mut sections: Vec<Section> = Vec::new();
    if !conditions.is_empty() {
        let body = conditions_view(model, state, item.file, &conditions);
        sections.push(Section { id: "sec-conditions", heading: "Conditions", count: conditions.len(), emphasis: false, action: None, body });
    }
    if !paths.is_empty() {
        let action = extensions_action(model, state, &page, &extensions);
        let body = rsx! {
            if let Some(main) = main { {path_card(model, state, main, &extensions, Some(&page))} }
            if !extensions.is_empty() {
                div { class: "sh-subhead",
                    h3 { "Extensions" }
                    span { class: "sh-count", "{extensions.len()}" }
                    span { class: "hint", "each at the step where it starts, by how it ends" }
                }
                for &path in extensions.iter() {
                    {path_card(model, state, path, &extensions, Some(&page))}
                }
            }
        };
        sections.push(Section { id: PATHS, heading: "Paths", count: paths.len(), emphasis: true, action, body });
    }
    if !requirements.is_empty() {
        let body = rsx! {
            for &part in requirements.iter() { {statement(model, state, part, Some(&page))} }
        };
        sections.push(Section { id: "sec-requirements", heading: "Requirements", count: requirements.len(), emphasis: false, action: None, body });
    }
    if !targets.is_empty() {
        let count = targets.len();
        sections.push(Section { id: "sec-links", heading: "Links", count, emphasis: false, action: None, body: links_table(model, state, targets) });
    }
    if !sources.is_empty() {
        let count = sources.len();
        sections.push(Section { id: "sec-linked-by", heading: "Linked by", count, emphasis: false, action: None, body: linked_by_table(model, state, sources) });
    }
    if !todos.is_empty() {
        let body = todos_list(model, state, index, todos);
        sections.push(Section { id: "sec-questions", heading: "Open questions", count: todos.len(), emphasis: false, action: None, body });
    }
    if !problems.is_empty() {
        // `problems`, as a problem picked in the panel scrolls to it
        let body = problems_list(model, state, problems);
        sections.push(Section { id: "problems", heading: "Problems", count: problems.len(), emphasis: false, action: None, body });
    }
    let bar: Vec<(&'static str, &'static str, usize, bool)> = sections.iter().map(|section| (section.id, section.heading, section.count, section.emphasis)).collect();
    let keys: Vec<String> = sections.iter().map(|section| fold_key(&page, section.id)).collect();
    rsx! {
        nav { class: "sh-secbar", "aria-label": "Sections",
            for (id, heading, count, emphasis) in bar {
                {bar_link(state, &page, id, heading, count, emphasis)}
            }
            {sections_toggle(state, keys)}
        }
        for section in sections {
            {section_view(state, &page, section)}
        }
    }
}

/// A section in the bar: its name and its count, the one that the page is about in bold; a click opens the section and goes to it.
fn bar_link(state: State, page: &str, id: &'static str, heading: &'static str, count: usize, emphasis: bool) -> Element {
    let fold = fold_key(page, id);
    rsx! {
        a {
            key: "{id}",
            class: if emphasis { "emphasis" } else { "" },
            "data-section": "{id}",
            title: "Go to {heading}",
            onclick: move |_| {
                state.set_folded(&fold, false);
                go_to(id, id, false);
            },
            "{heading}"
            span { class: "n", "{count}" }
        }
    }
}

/// Collapse all, at the end of the bar, which folds every section of the page to its head, by `keys`, theirs in `State::sections`, or
/// Expand all, while every one is folded, which opens them; the paths in Paths keep how they are, as their keys are not among these.
fn sections_toggle(state: State, keys: Vec<String>) -> Element {
    let folded = {
        let sections = state.sections.read();
        !keys.is_empty() && keys.iter().all(|key| sections.contains(key))
    };
    let (text, title) = if folded { ("Expand all", "Open every section") } else { ("Collapse all", "Fold every section to its head") };
    rsx! {
        button {
            class: "all",
            title: "{title}",
            onclick: move |_| {
                for key in keys.iter() {
                    state.set_folded(key, !folded);
                }
            },
            "{text}"
        }
    }
}

/// A section of the page: a rule over it, its head, a twisty, its heading, its count, and its action, which a click folds, or Enter or
/// Space on its twisty; then, open, what it holds.
fn section_view(state: State, page: &str, section: Section) -> Element {
    let fold = fold_key(page, section.id);
    let folded = state.sections.read().contains(&fold);
    let keyed = fold.clone();
    let class = format!("sh-psec{}{}", if section.emphasis { " emphasis" } else { "" }, if folded { " folded" } else { "" });
    let (twisty, action) = if folded { ("twisty", "Expand") } else { ("twisty-open", "Collapse") };
    let Section { id, heading, count, action: act, body, .. } = section;
    rsx! {
        section { key: "{id}", id: "{id}", class: "{class}",
            div { class: "head", onclick: move |_| state.toggle_folded(&fold),
                span {
                    class: "tw",
                    role: "button",
                    tabindex: "0",
                    title: "{action} the section",
                    "aria-expanded": "{!folded}",
                    onkeydown: move |event| {
                        if event.key() == Key::Enter || event.key() == Key::Character(" ".to_string()) {
                            event.prevent_default();
                            state.toggle_folded(&keyed);
                        }
                    },
                    {icon(twisty)}
                }
                h2 { "{heading}" }
                span { class: "sh-count", "{count}" }
                if let Some(act) = act { {act} }
            }
            if !folded {
                div { class: "sec-body", {body} }
            }
        }
    }
}

/// Collapse extensions, which folds every extension, or Expand extensions, when every one is folded, which opens them; none for a use
/// case with no extension.
fn extensions_action(model: &Model, state: State, page: &str, extensions: &[usize]) -> Option<Element> {
    if extensions.is_empty() {
        return None;
    }
    let keys: Vec<String> = extensions.iter().map(|&path| fold_key(page, &path_id(&model.items[path].label))).collect();
    let folded = {
        let sections = state.sections.read();
        keys.iter().all(|key| sections.contains(key))
    };
    let (text, title) = if folded { ("Expand extensions", "Open every extension") } else { ("Collapse extensions", "Fold every extension to its head") };
    Some(rsx! {
        button {
            class: "act",
            title: "{title}",
            onclick: move |event| {
                event.stop_propagation();
                for key in keys.iter() {
                    state.set_folded(key, !folded);
                }
            },
            "{text}"
        }
    })
}

/// The precondition and the guarantees of a use case, each its label after a dot, the success guarantee's in the colour of the ending
/// success, and its text.
fn conditions_view(model: &Model, state: State, from: usize, conditions: &[&uspecs_model::Field]) -> Element {
    rsx! {
        dl { class: "sh-conds",
            for field in conditions.iter() {
                dt { key: "{field.key}-term", class: if field.key == "success_guarantee" { "success" } else { "" }, "{spell_key(&field.key)}" }
                dd {
                    {rich(model, state, from, &field.value)}
                    {bullets_view(model, state, from, &field.children)}
                }
            }
        }
    }
}

/// A path of a use case as a card, its rail in the colour of how it ends: its head, its label, the main one a dark pill, its condition,
/// its upstreams, the extensions of any step for the main path, where it starts, or the number of steps of the main path, and how it
/// ends, back to a step, fail, or success; where it applies; and its steps, each its number, its text, the interaction contexts that
/// support it, its outcomes, and the extensions that start at it, a chip each. On the page of its use case, `page`, a click on its head
/// folds it, and a chip goes to its extension; elsewhere, on the page of the path, a chip opens the page of its extension.
pub(super) fn path_card(model: &Model, state: State, path: usize, extensions: &[usize], page: Option<&str>) -> Element {
    let item = &model.items[path];
    let label = item.label.clone();
    let main = label == "main";
    let id = path_id(&label);
    let fold = page.map(|page| fold_key(page, &id));
    let folded = fold.as_ref().is_some_and(|fold| state.sections.read().contains(fold));
    let condition = item.name.clone().unwrap_or_default();
    let upstreams = labels_text(&item.upstreams);
    let steps: Vec<usize> = model.parts(model.top(path)).filter(|&step| model.items[step].path == Some(path)).collect();
    let ending = item.field("ending").map(|field| field.value.clone()).unwrap_or_default();
    let back_to = item.field("back_to").map(|field| field.value.clone()).unwrap_or_default();
    let tone = tone(&ending);
    let ending_text = if ending == "back" && !back_to.is_empty() { format!("back to {back_to}") } else { ending.clone() };
    let applies = item.field("applies_in").map(|field| field.value.clone()).unwrap_or_default();
    let anchor = anchor_of(&label);
    let at = match (main, anchor) {
        (true, _) => format!("{} {}", steps.len(), if steps.len() == 1 { "step" } else { "steps" }),
        (false, "*") => "at any step".to_string(),
        (false, step) => format!("at step {step}"),
    };
    let any: Vec<usize> = if main { extensions.iter().copied().filter(|&extension| anchor_of(&model.items[extension].label) == "*").collect() } else { Vec::new() };
    let from = item.file;
    let class = format!("sh-ucpath {tone}{}{}", if main { " main" } else { "" }, if folded { " folded" } else { "" });
    let foldable = fold.is_some();
    let (twisty, action) = if folded { ("twisty", "Expand") } else { ("twisty-open", "Collapse") };
    rsx! {
        div { key: "{id}", id: "{id}", class: "{class}",
            div {
                class: if foldable { "head fold" } else { "head" },
                title: if foldable { "{action} the path" } else { "" },
                onclick: move |_| {
                    if let Some(fold) = &fold {
                        state.toggle_folded(fold);
                    }
                },
                if foldable { span { class: "tw", {icon(twisty)} } }
                span { class: "label", "{label}" }
                if !condition.is_empty() { span { class: "cond", {head_text(model, state, from, &condition)} } }
                if !upstreams.is_empty() { span { class: "ups", "(" {head_text(model, state, from, &upstreams)} ")" } }
                if !any.is_empty() {
                    span { class: "anystep",
                        "at any step"
                        for &extension in any.iter() { {branch_chip(model, state, extension, page)} }
                    }
                }
                span { class: "at", "{at}" }
                if !ending.is_empty() { span { class: "sh-badge {tone}", "{ending_text}" } }
            }
            if !folded {
                if !applies.is_empty() { div { class: "applies", "applies in " {rich(model, state, from, &applies)} } }
                ol { class: "steps",
                    for step in steps { {step_card(model, state, step, &label, extensions, page)} }
                }
            }
        }
    }
}

/// A text in the head of a path, its links opening their items, a click on one not folding the path.
fn head_text(model: &Model, state: State, from: usize, text: &str) -> Element {
    rsx! {
        for (position, segment) in segments(model, text).into_iter().enumerate() {
            match segment {
                Segment::Text(_) | Segment::Code(_) => segment_view(model, state, from, position, segment),
                link => rsx! {
                    span { key: "{position}", onclick: move |event| event.stop_propagation(), {segment_view(model, state, from, position, link)} }
                },
            }
        }
    }
}

/// A step of a path: its number in a circle, its label as its tooltip; its text, its `// TODO` marked, and its upstreams; the interaction
/// contexts that support it and its outcomes; and the extensions that start at it, a chip each.
fn step_card(model: &Model, state: State, step: usize, path_label: &str, extensions: &[usize], page: Option<&str>) -> Element {
    let item = &model.items[step];
    let label = item.label.clone();
    let number = label.strip_prefix(path_label).filter(|number| !number.is_empty()).unwrap_or(&label).to_string();
    let text = match (&item.kind, &item.target) {
        (Kind::ReferenceStep, Some(target)) => format!("[{target}] {}", item.name.clone().unwrap_or_default()),
        _ => item.name.clone().unwrap_or_default(),
    };
    let upstreams = labels_text(&item.upstreams);
    let outcomes = outcomes_text(item);
    let outcome_word = if item.outcomes.len() == 1 { "outcome" } else { "outcomes" };
    // The interaction contexts of the design in which the step is done, by their `supports` and their parts
    let mut supported: Vec<usize> =
        model.links_in[step].iter().map(|&link| model.links[link].from).filter(|&from| model.items[from].kind == Kind::InteractionContext).collect();
    supported.sort_unstable();
    supported.dedup();
    let starting: Vec<usize> = extensions.iter().copied().filter(|&extension| anchor_of(&model.items[extension].label) == label).collect();
    let from = item.file;
    rsx! {
        li { key: "{label}", id: "step-{label}",
            span { class: "n", title: "{label}", "{number}" }
            div { class: "text",
                {inline(model, state, from, &text)}
                if !upstreams.is_empty() { span { class: "upstreams", " (" {rich(model, state, from, &upstreams)} ")" } }
            }
            if !supported.is_empty() || !outcomes.is_empty() {
                div { class: "meta",
                    if !supported.is_empty() {
                        span {
                            "in"
                            for context in supported { {chip(model, state, context)} }
                        }
                    }
                    if !outcomes.is_empty() { span { "{outcome_word} " {rich(model, state, from, &outcomes)} } }
                }
            }
            if !starting.is_empty() {
                div { class: "branches",
                    for &extension in starting.iter() { {branch_chip(model, state, extension, page)} }
                }
            }
        }
    }
}

/// The outcomes of a step as the step writes them: `new` or `deleted`, the Entity, the fields it writes, and its state.
fn outcomes_text(item: &Item) -> String {
    let outcomes: Vec<String> = item
        .outcomes
        .iter()
        .map(|outcome| {
            let change = outcome.change.as_deref().map(|change| format!("{change} ")).unwrap_or_default();
            let fields = match outcome.fields.as_slice() {
                [] => String::new(),
                [field] => format!(".{field}"),
                fields => format!(".({})", fields.join(", ")),
            };
            let state = outcome.state.as_deref().map(|state| format!(" `{state}`")).unwrap_or_default();
            format!("{change}[{}]{fields}{state}", outcome.entity)
        })
        .collect();
    outcomes.join(", ")
}

/// An extension as a chip under the step where it starts, or in the head of the main path: its label and how it ends, `↩ 3` back to
/// step 3, `✕` fail, or `✓` success, in the colour of its ending, its condition as its tooltip; a click goes to its card, open, on the
/// page of its use case, `page`, and opens its page elsewhere, or with Ctrl.
fn branch_chip(model: &Model, state: State, extension: usize, page: Option<&str>) -> Element {
    let item = &model.items[extension];
    let label = item.label.clone();
    let ending = item.field("ending").map(|field| field.value.clone()).unwrap_or_default();
    let back_to = item.field("back_to").map(|field| field.value.clone()).unwrap_or_default();
    let how = match ending.as_str() {
        "back" => format!("↩ {back_to}"),
        "fail" => "✕".to_string(),
        "success" => "✓".to_string(),
        _ => String::new(),
    };
    let ends = if ending == "back" { format!("back to step {back_to}") } else { ending.clone() };
    let condition = plain(model, item.name.as_deref().unwrap_or_default());
    let tip = format!("{label} {condition}: {ends}");
    let tone = tone(&ending);
    let id = path_id(&label);
    let fold = page.map(|page| fold_key(page, &id));
    let open = page_of(model, extension);
    rsx! {
        a {
            key: "{label}",
            class: "sh-branch {tone}",
            title: "{tip}",
            onclick: move |event| {
                event.stop_propagation();
                match &fold {
                    Some(fold) if !event.modifiers().ctrl() => {
                        state.set_folded(fold, false);
                        go_to(&id, PATHS, true);
                    }
                    _ => state.click(&event, open.clone()),
                }
            },
            b { "{label}" }
            if !how.is_empty() { span { "{how}" } }
        }
    }
}

/// A step or a path that cites a requirement, in the head of its card on the page of its use case, `page`: a click goes to it on the
/// page, its path and the section Paths open, and opens its own page with Ctrl.
pub(super) fn cited_chip(model: &Model, state: State, part: usize, page: &str) -> Element {
    let item = &model.items[part];
    let label = item.label.clone();
    let name = item.name.clone().unwrap_or_default();
    let open = page_of(model, part);
    let (id, path) = match item.path {
        Some(path) => (format!("step-{label}"), path_id(&model.items[path].label)),
        None => (path_id(&label), path_id(&label)),
    };
    let folds = [fold_key(page, PATHS), fold_key(page, &path)];
    rsx! {
        a {
            key: "{id}",
            class: "part",
            title: "{name}",
            onclick: move |event| {
                if event.modifiers().ctrl() {
                    state.click(&event, open.clone());
                    return;
                }
                for fold in folds.iter() {
                    state.set_folded(fold, false);
                }
                go_to(&id, PATHS, true);
            },
            "{label}"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchors() {
        assert_eq!(anchor_of("2a"), "2");
        assert_eq!(anchor_of("12b"), "12");
        assert_eq!(anchor_of("2a1a"), "2a1");
        assert_eq!(anchor_of("*a"), "*");
        assert_eq!(anchor_of(""), "");
    }
}
