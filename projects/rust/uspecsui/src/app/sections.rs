//! The sections of the page of an item, or of the product, after its head, its fields, and its body, which has no heading of its own: each
//! under a rule, its heading in capitals and its count, which a click on its head folds; what its kind holds, the conditions and the paths
//! of a use case, the fields of an element, the rows of a Lookup, the drawing and the parts of an interaction context, or the drawing of a
//! component, the states of an Entity, the steps of a Scenario, and the requirements of a use case, the rules of an element, or the grants
//! of an access rule; then how far it is implemented, the use cases of a goal, or the Scenarios of a use case; what it links, what links
//! it, and its problems. Over them, on a page of two sections or more, a bar of them, each with its count, which stays
//! over the page as it scrolls, the section in view marked, and a click going to it, and at its end the icon Collapse all, or Expand all; a
//! page of one section has none, as a bar of one goes nowhere. What is folded is kept while the window is open, by the page, in
//! `State::sections`.

use super::*;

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
      // A section, or a group of the section Components, by the anchor that its frame places beside it, which has a pill in the bar
      scroller.querySelectorAll('.sh-psec, .sh-anchor').forEach(function (section) {
        if (within(scroller, section) <= limit && bar.querySelector('a[data-section="' + section.id + '"]')) shown = section.id;
      });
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

/// The end of the key of a section folded until it is opened, such as Parts of the page of a project, or of a row of the goals, which
/// `State::sections` holds once it is opened, as it holds the key of any other section once it is folded.
const FOLDED_FIRST: char = '+';

/// Whether `State::sections` holds the key of a section or a path to have it folded, or not: held, it is folded, but held, one folded
/// until it is opened is open.
fn held(key: &str, folded: bool) -> bool {
    folded != key.ends_with(FOLDED_FIRST)
}

impl State {
    /// Folds or unfolds a section or a path of a page, by its key, `shop:UC-3#sec-upstream`, or `project/p#sec-parts+` of one folded
    /// until it is opened.
    pub(super) fn set_folded(mut self, key: &str, folded: bool) {
        let hold = held(key, folded);
        if self.sections.peek().contains(key) != hold {
            let mut sections = self.sections.write();
            if hold {
                sections.insert(key.to_string());
            } else {
                sections.remove(key);
            }
        }
    }

    /// Whether a section or a path of a page is folded, by its key, read so that its view follows it.
    pub(super) fn is_folded(self, key: &str) -> bool {
        held(key, self.sections.read().contains(key))
    }

    pub(super) fn toggle_folded(self, key: &str) {
        let folded = held(key, self.sections.peek().contains(key));
        self.set_folded(key, !folded);
    }

    /// Opens every section and path of a page, so that what the panel or the search picks on it is drawn.
    pub(super) fn unfold_page(mut self, page: &Page) {
        let (Page::Item(key) | Page::Hub(key)) = page else { return };
        let prefix = format!("{key}#");
        // A row of a list folded until it is opened is held once it is, and stays as it is, as no item of the page is picked in it
        let folds = |held: &String| held.starts_with(&prefix) && !held.ends_with(FOLDED_FIRST);
        if self.sections.peek().iter().any(folds) {
            self.sections.write().retain(|held| !folds(held));
        }
        // The Parts of a project or of a subsystem, folded until opened, hold a line that the panel or the search may pick
        if matches!(page, Page::Hub(_)) {
            self.set_folded(&format!("{}{FOLDED_FIRST}", fold_key(key, "sec-parts")), false);
        }
    }
}

/// The key of a section or a path of a page in `State::sections`.
pub(super) fn fold_key(page: &str, id: &str) -> String {
    format!("{page}#{id}")
}

/// Scrolls the page to an element of it, by its id, under the bar of the sections, the section `section` marked in the bar, and the
/// element marked for a moment when `flash`.
pub(super) fn go_to(id: &str, section: &str, flash: bool) {
    let (id, section) = (serde_json::to_string(id).unwrap_or_default(), serde_json::to_string(section).unwrap_or_default());
    let _ = document::eval(&format!("window.shGo && window.shGo({id}, {section}, {flash});"));
}

/// A section of the page of an item: its id on the page, its heading, its count, none for a section that lists nothing, such as a
/// diagram or a paragraph, whether it is the section that the page is about, Goals on the Product page, Use cases on the page of a goal,
/// and Paths on that of a use case, its action, what it holds, and whether it is folded until it is opened.
pub(super) struct Section {
    pub(super) id: String,
    pub(super) heading: String,
    pub(super) count: Option<usize>,
    pub(super) emphasis: bool,
    pub(super) action: Option<Element>,
    pub(super) body: Element,
    pub(super) folded_first: bool,
    /// What its head shows in place of its count, such as how many of its cards a search shows, `3 of 40`; the bar shows its count.
    pub(super) tally: Option<Element>,
    /// The groups that the bar shows in its place, each by its name and its count, as the groups of the section Components.
    pub(super) groups: Vec<(String, usize)>,
}

impl Section {
    /// A section with no action, which the page is not about.
    pub(super) fn plain(id: impl Into<String>, heading: impl Into<String>, count: usize, body: Element) -> Self {
        Section { id: id.into(), heading: heading.into(), count: Some(count), emphasis: false, action: None, body, folded_first: false, tally: None, groups: Vec::new() }
    }

    /// The same section with no count, as it lists nothing.
    pub(super) fn uncounted(self) -> Self {
        Section { count: None, ..self }
    }

    /// The same section, folded until it is opened.
    pub(super) fn folded_first(self) -> Self {
        Section { folded_first: true, ..self }
    }

    /// The same section, its head showing `tally` in place of its count.
    pub(super) fn tallied(self, tally: Element) -> Self {
        Section { tally: Some(tally), ..self }
    }

    /// The same section, the bar showing a pill per group in its place.
    pub(super) fn grouped(self, groups: Vec<(String, usize)>) -> Self {
        Section { groups, ..self }
    }

    /// Its key in `State::sections`, on the page `page`.
    fn fold(&self, page: &str) -> String {
        let key = fold_key(page, &self.id);
        if self.folded_first { format!("{key}{FOLDED_FIRST}") } else { key }
    }
}

/// The words that start a step of a Scenario.
pub(super) const GHERKIN_WORDS: [&str; 6] = ["Given", "When", "Then", "And", "But", "*"];

/// Whether the body of an item is the rows of a Lookup, a section of its page, and not its body after its fields.
pub(super) fn lookup_rows(item: &Item) -> bool {
    item.kind == Kind::ModelElement && item.element_type() == Some("Lookup") && !item.body.is_empty()
}

/// The sections of the page of an item, after its head, its fields, and its body: the bar of them, on a page of two or more, then each.
pub(super) fn item_sections(model: &Model, state: State, index: usize) -> Element {
    let item = &model.items[index];
    let page = key_of(model, index);
    let parts: Vec<usize> = model.parts(index).collect();
    let mut own: Vec<usize> = vec![index];
    own.extend(&parts);
    let mut sections: Vec<Section> = Vec::new();
    // What its kind holds
    if item.kind == Kind::UseCase {
        sections.extend(use_case_sections(model, state, index, &page));
    }
    if item.kind == Kind::Stakeholder && item.qid.starts_with("library/") {
        sections.extend(owns_section(state, &item.id));
    }
    if let Some((count, body)) = fields_table(model, state, index) {
        sections.push(Section::plain("sec-fields", "Fields", count, body));
    }
    if lookup_rows(item) {
        sections.push(Section::plain("sec-rows", "Rows", body_rows(&item.body), body_view(model, state, item.file, &item.body)));
    }
    if matches!(item.kind, Kind::InteractionContext | Kind::Component)
        && let Some((count, body)) = drawing_view(model, index)
    {
        sections.push(Section::plain("sec-drawing", "Drawing", count, body));
    }
    if item.kind == Kind::InteractionContext
        && let Some((count, body)) = parts_view(model, state, index)
    {
        sections.push(Section::plain("sec-parts", "Parts", count, body));
    }
    if let Some((count, body)) = states_view(model, state, index) {
        sections.push(Section::plain("sec-states", "States", count, body));
    }
    if item.kind == Kind::Scenario && !item.steps.is_empty() {
        let count = item.steps.iter().filter(|step| step.split_once(' ').is_some_and(|(word, _)| GHERKIN_WORDS.contains(&word))).count();
        sections.push(Section::plain("sec-steps", "Steps", count, gherkin_steps(&item.steps)));
    }
    let requirements: Vec<usize> =
        parts.iter().copied().filter(|&part| matches!(model.items[part].kind, Kind::UCRequirement | Kind::BusinessRule | Kind::EntityGrant | Kind::ChannelGrant)).collect();
    if !requirements.is_empty() {
        // On the page of a use case, a step or a path that a requirement cites goes to it on the page
        let at = (item.kind == Kind::UseCase).then_some(page.as_str());
        let (id, heading) = match item.kind {
            Kind::UseCase => ("sec-requirements", "Requirements"),
            Kind::AccessRule => ("sec-grants", "Entity grants"),
            Kind::Channel => ("sec-grants", "Channel grants"),
            _ => ("sec-rules", "Rules"),
        };
        let body = rsx! {
            for &part in requirements.iter() { {statement(model, state, part, at)} }
        };
        sections.push(Section::plain(id, heading, requirements.len(), body));
    }
    // How far it is implemented: the goals that refine a goal, and its use cases, and the Scenarios of a use case, each in place of its rows of Downstream
    let measured = match item.kind {
        Kind::ProductGoal => {
            sections.extend(sub_goals_section(model, state, index, &page));
            use_cases_section(model, state, index, &page).map(|section| (Kind::UseCase, section))
        }
        Kind::UseCase => scenarios_section(model, state, index).map(|section| (Kind::Scenario, section)),
        _ => None,
    };
    let listed = measured.as_ref().map(|(kind, _)| *kind);
    sections.extend(measured.map(|(_, section)| section));
    // What it departs from in its sources, which it states
    sections.extend(contradictions_section(model, state, index));
    // What it traces to and what traces to it, then what it names and what names it, with no link of Tracing
    let (upstream, names) = link_targets(model, &own);
    let (mut downstream, named_by) = link_sources(model, index, &own);
    downstream.retain(|(top, _)| Some(model.items[*top].kind) != listed && !(item.kind == Kind::ProductGoal && model.items[*top].kind == Kind::ProductGoal));
    if !upstream.is_empty() {
        sections.push(Section::plain("sec-upstream", "Upstream", upstream.len(), links_table(model, state, upstream)));
    }
    if !downstream.is_empty() {
        sections.push(Section::plain("sec-downstream", "Downstream", downstream.len(), linked_by_table(model, state, downstream)));
    }
    if !names.is_empty() {
        sections.push(Section::plain("sec-names", "Names", names.len(), links_table(model, state, names)));
    }
    if !named_by.is_empty() {
        sections.push(Section::plain("sec-named-by", "Named by", named_by.len(), linked_by_table(model, state, named_by)));
    }
    let problems: Vec<usize> = (0..model.problems.len()).filter(|&position| model.problem_items[position].is_some_and(|owner| own.contains(&owner))).collect();
    if !problems.is_empty() {
        // `problems`, as a problem picked in the panel scrolls to it
        sections.push(Section::plain("problems", "Format errors", problems.len(), problems_list(model, state, &problems)));
    }
    sections_view(state, &page, sections)
}

/// A pill of the bar: the id of what it goes to, its name, its count, whether in bold, the key of its section in `State::sections`, and
/// the group of the section Components that it goes to, if it is one.
struct Pill {
    id: String,
    heading: String,
    count: Option<usize>,
    emphasis: bool,
    fold: String,
    group: Option<String>,
}

/// Sections of a page, by the key of the page: the bar of them, on a page of two or more pills, or with a group, then each; a section
/// with groups has a pill per group in the bar, in its place, and the bar shows for one group too, as a group row of the tree goes to it.
pub(super) fn sections_view(state: State, page: &str, sections: Vec<Section>) -> Element {
    let mut bar: Vec<Pill> = Vec::new();
    for section in &sections {
        let fold = section.fold(page);
        if section.groups.is_empty() {
            bar.push(Pill { id: section.id.clone(), heading: section.heading.clone(), count: section.count, emphasis: section.emphasis, fold, group: None });
        } else {
            for (at, (name, count)) in section.groups.iter().enumerate() {
                let id = format!("{}-group-{at}", section.id);
                bar.push(Pill { id, heading: name.clone(), count: Some(*count), emphasis: false, fold: fold.clone(), group: Some(name.clone()) });
            }
        }
    }
    let keys: Vec<String> = sections.iter().map(|section| section.fold(page)).collect();
    let shown = bar.len() > 1 || bar.iter().any(|pill| pill.group.is_some());
    rsx! {
        if shown {
            nav { class: "sh-secbar", "aria-label": "Sections",
                for pill in bar {
                    {bar_link(state, page, pill)}
                }
                {sections_toggle(state, keys)}
            }
        }
        for section in sections {
            {section_view(state, page, section)}
        }
    }
}

/// A section in the bar, or a group of the section Components: its name and its count, the one that the page is about in bold; a click
/// opens the section and goes to it, or opens the group and goes to it.
fn bar_link(state: State, page: &str, pill: Pill) -> Element {
    let Pill { id, heading, count, emphasis, fold, group } = pill;
    let page = page.to_string();
    rsx! {
        a {
            // By the page too, so that a pill of a group is not reused on another page, with what the script of the frame set on it
            key: "{page}#{id}",
            class: if emphasis { "emphasis" } else { "" },
            "data-section": "{id}",
            "data-group": group.clone(),
            title: "Go to {heading}",
            onclick: move |_| match &group {
                Some(name) => reach_group(state, &page, name),
                None => {
                    state.set_folded(&fold, false);
                    go_to(&id, &id, false);
                }
            },
            "{heading}"
            if let Some(count) = count {
                span { class: "n", "{count}" }
            }
        }
    }
}

/// Collapse all, an icon at the end of the bar, which folds every section of the page to its head, by `keys`, theirs in
/// `State::sections`, or Expand all, while every one is folded, which opens them; what is folded inside a section, such as the paths in
/// Paths, keeps how it is, as its keys are not among these.
fn sections_toggle(state: State, keys: Vec<String>) -> Element {
    let folded = !keys.is_empty() && keys.iter().all(|key| state.is_folded(key));
    let (name, label) = if folded { ("expand-all", "Expand all sections") } else { ("collapse-all", "Collapse all sections") };
    rsx! {
        button {
            class: "sh-iconbtn all",
            title: "{label}",
            aria_label: "{label}",
            onclick: move |_| {
                for key in keys.iter() {
                    state.set_folded(key, !folded);
                }
            },
            {icon(name)}
        }
    }
}

/// A section of the page: a rule over it, its head, a twisty, its heading, its count, and its action, which a click folds, or Enter or
/// Space on its twisty; then, open, what it holds.
fn section_view(state: State, page: &str, section: Section) -> Element {
    let fold = section.fold(page);
    let folded = state.is_folded(&fold);
    let keyed = fold.clone();
    let data_fold = fold.clone();
    let class = format!("sh-psec{}{}", if section.emphasis { " emphasis" } else { "" }, if folded { " folded" } else { "" });
    let (twisty, action) = if folded { ("twisty", "Expand") } else { ("twisty-open", "Collapse") };
    let Section { id, heading, count, action: act, body, tally, .. } = section;
    rsx! {
        section { key: "{id}", id: "{id}", class: "{class}", "data-fold": "{data_fold}",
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
                if let Some(tally) = tally {
                    {tally}
                } else if let Some(count) = count {
                    span { class: "sh-count", "{count}" }
                }
                if let Some(act) = act { {act} }
            }
            // Folded, its body is drawn hidden, so that Find in the page counts what it holds, and unfolds it when it steps there; but a
            // drawing, or the thumbnails of the components, a frame of its own that Find does not read, which fits its width as it is
            // drawn, and is drawn only when it shows
            if !folded || (id != "sec-drawing" && id != COMPONENTS_SECTION) {
                div { class: "sec-body", hidden: folded, {body} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_folded_first_is_held_once_opened() {
        // Any other section is held once folded
        assert!(held("p#sec-flows", true));
        assert!(!held("p#sec-flows", false));
        // Parts, folded until it is opened, is held once opened, and not while folded, as at first
        assert!(held("p#sec-parts+", false));
        assert!(!held("p#sec-parts+", true));
    }
}
