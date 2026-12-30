//! The filter of the tree: its search, by names or by contents, Starred only, and the workset shown; what the search finds, and its matches,
//! marked in the rows and selected on the page.

use super::*;

/// What the browser shows: the items whose ID or name holds the text, by names, or whose text holds it, by contents; and, with
/// Starred only, those starred, or within a group starred.
pub(in crate::app) struct Filter {
    /// The text searched, in lower case.
    pub(in crate::app) text: String,
    pub(in crate::app) by: SearchBy,
    /// By contents: what matches, by its product, then by the item of the tree that it is in.
    pub(in crate::app) found: Arc<HashMap<String, HashMap<usize, Found>>>,
    /// With Starred only: the items starred, by their keys, and the groups starred, by their keys.
    pub(in crate::app) starred: Option<(BTreeSet<String>, BTreeSet<String>)>,
    /// With a workset shown: its items, by their keys, and its groups, by their keys.
    pub(in crate::app) workset: Option<(BTreeSet<String>, BTreeSet<String>)>,
}

/// Where a group is: within a group starred, with Starred only, and within a group of the workset shown; either shows whole.
#[derive(Clone, Copy, Default)]
pub(in crate::app) struct Within {
    pub(in crate::app) starred: bool,
    pub(in crate::app) workset: bool,
}

impl Filter {
    pub(in crate::app) fn active(&self) -> bool {
        !self.text.is_empty() || self.starred.is_some() || self.workset.is_some()
    }

    /// Where the groups and the items of a group are: within what holds it, or within it, when it is starred, with Starred only, or
    /// in the workset shown.
    pub(in crate::app) fn inner(&self, group: &Group, within: Within) -> Within {
        // A product shows whole when it is starred, or when Products is, whatever products come
        let products = format!("{HUB_STAR}{PRODUCTS}");
        let whole = |list: &Option<(BTreeSet<String>, BTreeSet<String>)>| {
            list.as_ref().is_some_and(|(items, groups)| groups.contains(&group.key) || (group.key.starts_with(PRODUCT_KEY) && items.contains(&products)))
        };
        Within { starred: within.starred || whole(&self.starred), workset: within.workset || whole(&self.workset) }
    }

    /// Whether a group shows whole, with no text: within what Starred only and the workset shown show whole, both, when both are on.
    pub(in crate::app) fn whole(&self, within: Within) -> bool {
        self.text.is_empty() && (self.starred.is_none() || within.starred) && (self.workset.is_none() || within.workset)
    }

    /// Whether an item of a product shows: it holds the text, by Names in its ID, its name, or the ID of an open question or a decision of
    /// it or of its parts, e.g. `Q-12`, and, with Starred only, it is starred, and, with a workset shown, it is in it; or it is `within` a
    /// group starred, or in the workset.
    pub(in crate::app) fn matches(&self, model: &Model, product: &str, index: usize, within: Within) -> bool {
        let item = &model.items[index];
        let text = self.text.is_empty()
            || match self.by {
                SearchBy::Names => {
                    item.qid.to_lowercase().contains(&self.text)
                        || item.name.as_deref().is_some_and(|name| name.to_lowercase().contains(&self.text))
                        // Its parts follow it in the model, as the parser reads them from its file
                        || (index..model.items.len())
                            .take_while(|&part| part == index || model.top(part) == index)
                            .flat_map(|part| model.items[part].questions.iter())
                            .any(|question| question.id.as_deref().is_some_and(|id| id.to_lowercase().contains(&self.text)))
                }
                SearchBy::Contents => self.found.get(product).is_some_and(|found| found.contains_key(&index)),
            };
        if !text {
            return false;
        }
        let key = format!("{product}:{}", item.qid);
        let listed = |list: &Option<(BTreeSet<String>, BTreeSet<String>)>, inside: bool| inside || list.as_ref().is_none_or(|(items, _)| items.contains(&key));
        listed(&self.starred, within.starred) && listed(&self.workset, within.workset)
    }

    /// Whether the name of a group, a collection or a topic, holds the text, by names, so that its row shows; with Starred only or a
    /// workset, `within` one that shows whole. A Context is an item, which `matches` finds, and a product has no name to find here.
    pub(in crate::app) fn names(&self, group: &Group, within: Within) -> bool {
        let named = self.by == SearchBy::Names && !self.text.is_empty() && group.head.is_none() && !group.key.starts_with(PRODUCT_KEY);
        named && group.title.to_lowercase().contains(&self.text) && (self.starred.is_none() || within.starred) && (self.workset.is_none() || within.workset)
    }

    /// What matches the search by contents in an item of a product, if anything.
    pub(in crate::app) fn found_in(&self, product: &str, index: usize) -> Option<&Found> {
        self.found.get(product).and_then(|found| found.get(&index))
    }
}

/// What matches the search by contents in an item of the tree and its parts: the matches in its ID and its name, which its row
/// highlights, and its other lines that match, as plain text.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::app) struct Found {
    pub(in crate::app) in_row: usize,
    pub(in crate::app) lines: Vec<String>,
}

impl Found {
    pub(in crate::app) fn matches(&self, text: &str) -> usize {
        self.in_row + self.lines.iter().map(|line| occurrences(line, text)).sum::<usize>()
    }
}

/// The items of the tree whose text holds a text, in lower case: their IDs and names, their descriptions, their fields, their open
/// questions, the steps of a Scenario, and the names, the descriptions, and the fields of their parts, such as the paths and the steps
/// of a use case.
pub(in crate::app) fn search_contents(model: &Model, text: &str) -> HashMap<usize, Found> {
    let mut found: HashMap<usize, Found> = HashMap::new();
    for (index, item) in model.items.iter().enumerate() {
        let top = model.top(index);
        let mut lines: Vec<String> = Vec::new();
        let mut in_row = 0;
        if index == top {
            in_row = occurrences(&item.qid, text) + item.name.as_deref().map_or(0, |name| occurrences(name, text));
        } else if let Some(name) = &item.name {
            let name = plain(model, name);
            lines.push(match item.kind {
                Kind::Path => format!("{}. {name}", item.label),
                Kind::ActionStep | Kind::ReferenceStep => format!("step {}: {name}", item.label),
                _ => format!("{}: {name}", item.id),
            });
        }
        lines.extend(item.description.lines().map(|line| plain(model, line.trim())));
        for field in &item.fields {
            lines.push(format!("{}: {}", spell_key(&field.key), plain(model, &field.value)));
            bullet_lines(model, &field.children, &mut lines);
        }
        lines.extend(item.questions.iter().map(|question| question_words(model, question)));
        lines.extend(item.steps.iter().cloned());
        lines.retain(|line| occurrences(line, text) > 0);
        if in_row > 0 || !lines.is_empty() {
            let entry = found.entry(top).or_default();
            entry.in_row += in_row;
            entry.lines.extend(lines);
        }
    }
    found
}

/// An open question or a decision as one line of text, for Contents: its ID, or `TODO` for a mark of before 0.35, its severity, its kind,
/// who answers it, its question, its quotes, its problem and its readings, its proposed answer, and the decision.
pub(in crate::app) fn question_words(model: &Model, question: &uspecs_model::Question) -> String {
    let mut words: Vec<String> = vec![question.id.clone().unwrap_or_else(|| "TODO".to_string())];
    words.extend(question.severity().map(|severity| severity.word().to_string()));
    words.extend(question.kind().map(str::to_string));
    words.extend(question.owner().map(|owner| format!("{owner}:")));
    words.push(plain(model, &question.text));
    words.extend(question.quotes().iter().chain(question.problem().map(str::to_string).iter()).map(|text| plain(model, text)));
    words.extend(question.readings().iter().map(|text| plain(model, text)));
    words.extend(question.proposed().map(|text| format!("Proposed: {}", plain(model, text))));
    words.extend(question.field("decision").map(|text| format!("Decided: {}", plain(model, text))));
    words.join(" ")
}

pub(in crate::app) fn bullet_lines(model: &Model, bullets: &[Bullet], lines: &mut Vec<String>) {
    for bullet in bullets {
        lines.push(plain(model, &bullet.text));
        bullet_lines(model, &bullet.children, lines);
    }
}

/// How many times a text, in lower case, is in another, with no regard to case.
pub(in crate::app) fn occurrences(haystack: &str, text: &str) -> usize {
    if text.is_empty() { 0 } else { haystack.to_lowercase().matches(text).count() }
}

/// The parts of a text, each marked whether it is the text searched, in lower case; the whole text, unmarked, when its lower case is
/// not as long as it is.
pub(in crate::app) fn split_matches(haystack: &str, text: &str) -> Vec<(String, bool)> {
    let lower = haystack.to_lowercase();
    if text.is_empty() || lower.len() != haystack.len() {
        return vec![(haystack.to_string(), false)];
    }
    let mut parts = Vec::new();
    let mut at = 0;
    for (start, _) in lower.match_indices(text) {
        let end = start + text.len();
        if !haystack.is_char_boundary(start) || !haystack.is_char_boundary(end) {
            continue;
        }
        if start > at {
            parts.push((haystack[at..start].to_string(), false));
        }
        parts.push((haystack[start..end].to_string(), true));
        at = end;
    }
    if at < haystack.len() {
        parts.push((haystack[at..].to_string(), false));
    }
    parts
}

/// A text with the text searched marked, wherever it is.
pub(in crate::app) fn highlighted(haystack: &str, text: &str) -> Element {
    rsx! {
        for (position, (part, hit)) in split_matches(haystack, text).into_iter().enumerate() {
            if hit {
                mark { key: "{position}", "{part}" }
            } else {
                span { key: "{position}", "{part}" }
            }
        }
    }
}

/// A line that matches, from a little before its first match, so that a long line still shows where it matches.
pub(in crate::app) fn excerpt(line: &str, text: &str) -> String {
    let lower = line.to_lowercase();
    let Some(at) = lower.find(text).filter(|&at| at > 16 && lower.len() == line.len()) else {
        return line.to_string();
    };
    let mut start = at - 12;
    while !line.is_char_boundary(start) {
        start -= 1;
    }
    format!("…{}", &line[start..])
}

/// Selects the match of a text, in lower case, the how-manyeth one on the page of an item, and scrolls it into view, once the page
/// has been drawn; the first, when the page has fewer.
pub(in crate::app) fn select_on_page(text: &str, nth: usize) {
    let text = serde_json::to_string(text).unwrap_or_default();
    let _ = document::eval(&format!(
        r#"setTimeout(() => {{
            const page = document.querySelector('main.page');
            if (!page) return;
            const text = {text};
            let left = {nth}, first = null, chosen = null;
            const walker = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
            for (let node = walker.nextNode(); node && !chosen; node = walker.nextNode()) {{
                const lower = node.nodeValue.toLowerCase();
                for (let at = lower.indexOf(text); at >= 0 && !chosen; at = lower.indexOf(text, at + 1)) {{
                    first = first || [node, at];
                    if (left === 0) chosen = [node, at]; else left -= 1;
                }}
            }}
            const [node, at] = chosen || first || [];
            if (!node) return;
            const range = document.createRange();
            range.setStart(node, at);
            range.setEnd(node, at + text.length);
            const selection = window.getSelection();
            selection.removeAllRanges();
            selection.addRange(range);
            node.parentElement.scrollIntoView({{ block: 'center' }});
        }}, 300);"#
    ));
}

/// The filter of the tree, as its search, Starred only, and the workset shown set it.
pub(in crate::app) fn tree_filter(state: State) -> Filter {
    let by = *state.search_by.read();
    // By contents, the text last searched, so that a key typed builds the tree again only once its search ends
    let typed = if by == SearchBy::Names { state.filter.read().clone() } else { state.found_for.read().clone() };
    let starred = (*state.starred_only.read()).then(|| (state.stars.read().clone(), state.star_groups.read().clone()));
    let workset = state.worksets.read().shown().map(|set| (set.items.iter().cloned().collect(), set.groups.iter().cloned().collect()));
    Filter { text: typed.to_lowercase(), by, found: state.found.read().clone(), starred, workset }
}
