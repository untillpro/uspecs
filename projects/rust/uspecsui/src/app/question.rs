//! An open question or a decision as a box of its own, as GitHub draws its alert: its rail and its head in the colour of its severity,
//! high a danger, medium and low a warning, or a decision quieter, in the colour of an information.

use super::*;
use uspecs_model::{Question, Severity};

/// The tone of the box of a question: `high`, `warning` for medium and low, as their alert is one, or `decided`.
pub(super) fn question_tone(question: &Question) -> &'static str {
    if question.decided() {
        "decided"
    } else if question.severity() == Some(Severity::High) {
        "high"
    } else {
        "warning"
    }
}

/// The icon of the alert of a question, as GitHub draws one: a caution for high, a warning for medium and low, an information for a decision.
fn alert_icon(question: &Question) -> Element {
    crate::icons::icon(match question_tone(question) {
        "decided" => "info",
        "high" => "caution",
        _ => "warning",
    })
}

/// A quote of an open question split into where it is, an item, a step, or both, and its words, in their double quotes; all words when it
/// names no place.
fn quote_parts(quote: &str) -> (&str, &str) {
    match quote.find('"') {
        Some(at) => (quote[..at].trim().trim_end_matches([',', ':']).trim(), &quote[at..]),
        None => ("", quote),
    }
}

/// An open question or a decision, its texts drawn by `text`, with their links: its head, its ID, its severity, its kind, and who answers
/// it, or, for a decision, Decided, who, and when; its question; then its quotes, its problem, the readings of an ambiguity, and its
/// proposed answer, or the decision and its sources, Decided by agent when an agent took it from them. `focused` marks the one picked in the panel, `todo-focus`, which the panel scrolls to.
pub(super) fn question_box(question: &Question, key: &str, focused: bool, text: &dyn Fn(&str) -> Element) -> Element {
    let id = question.id_or_empty().to_string();
    let class = format!("sh-question {}{}", question_tone(question), if focused { " focus" } else { "" });
    let anchor = if focused { "todo-focus" } else { "" };
    if question.decided() {
        let (by, on, decision) = (question.field("decided_by").unwrap_or_default(), question.field("decided_on").unwrap_or_default(), question.field("decision").unwrap_or_default());
        let sources = question.sources();
        return rsx! {
            div { key: "{key}", class: "{class}", id: "{anchor}",
                div { class: "q-head",
                    {alert_icon(question)}
                    span { class: "q-id", "{id}" }
                    span { class: "q-word", "Decided" }
                    if question.by_agent() { span { class: "q-agent", "by agent" } }
                    else if !by.is_empty() { span { "by " {text(by)} } }
                    if !on.is_empty() { span { "on {on}" } }
                }
                p { class: "q-question", {text(&question.text)} }
                if !decision.is_empty() { p { class: "q-decision", {text(decision)} } }
                if !sources.is_empty() {
                    p { class: "q-sources", span { class: "q-label", "Derived from" } }
                    ul {
                        for (at, source) in sources.iter().enumerate() {
                            li { key: "{at}", {text(source)} }
                        }
                    }
                }
            }
        };
    }
    let severity = question.severity().map_or("", Severity::word);
    let (kind, owner) = (question.kind().unwrap_or_default(), question.field("owner").unwrap_or_default());
    let quotes = question.quotes();
    let (problem, readings, proposed) = (question.problem().unwrap_or_default(), question.readings(), question.proposed().unwrap_or_default());
    rsx! {
        div { key: "{key}", class: "{class}", id: "{anchor}",
            div { class: "q-head",
                {alert_icon(question)}
                span { class: "q-id", "{id}" }
                if !severity.is_empty() { span { class: "q-word", "{severity}" } }
                if !kind.is_empty() { span { class: "q-kind", "{kind}" } }
                if !owner.is_empty() { span { {text(owner)} } }
            }
            p { class: "q-question", {text(&question.text)} }
            for (at, quote) in quotes.iter().enumerate() {
                blockquote { key: "quote-{at}",
                    if !quote_parts(quote).0.is_empty() { span { class: "q-where", {text(quote_parts(quote).0)} } }
                    {text(quote_parts(quote).1)}
                }
            }
            if !problem.is_empty() { p { class: "q-problem", {text(problem)} } }
            if !readings.is_empty() {
                ul { class: "q-readings",
                    for (at, reading) in readings.iter().enumerate() {
                        li { key: "{at}", class: if reading.trim() == uspecs_model::question::MORE { "more" } else { "" }, {text(reading)} }
                    }
                }
            }
            if !proposed.is_empty() {
                p { class: "q-proposed",
                    span { class: "q-label", "Proposed" }
                    " "
                    {text(proposed)}
                }
            }
        }
    }
}

/// The open question of the item `holder`, by its key, that the panel picked last, by its place among the questions of the item.
pub(super) fn focused_question(model: &Model, state: State, holder: usize) -> Option<usize> {
    let key = key_of(model, holder);
    state.todo_focus.read().as_ref().filter(|(focus, _)| *focus == key).map(|(_, n)| *n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_split() {
        assert_eq!(quote_parts("step 4a1, \"System shows it\""), ("step 4a1", "\"System shows it\""));
        assert_eq!(quote_parts("[R-1]: \"A tip\""), ("[R-1]", "\"A tip\""));
        assert_eq!(quote_parts("\"Alone\""), ("", "\"Alone\""));
    }
}
