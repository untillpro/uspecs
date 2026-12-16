//! The contradictions of an item with its sources, which it states in `contradicts` of its upstreams (Upstream-BR-4).

use crate::md::{labels, Bullet};
use crate::model::Item;

/// A contradiction of an item with a source: the source, by its label, e.g. `PRD`; the part of it that the upstream names, if any; what
/// the source says; and why the item departs from it, empty when its line does not say.
#[derive(Clone, Debug, PartialEq)]
pub struct Contradiction {
    pub source: String,
    pub part: Option<String>,
    pub says: String,
    pub why: String,
}

impl Item {
    /// What the item states of its sources that it departs from, in the order of its file.
    pub fn contradictions(&self) -> Vec<Contradiction> {
        self.field("upstreams").map_or(Vec::new(), |field| field.children.iter().flat_map(of_upstream).collect())
    }
}

/// The contradictions of an upstream, a sub-bullet of `upstreams`, a line of its `contradicts` each.
fn of_upstream(upstream: &Bullet) -> Vec<Contradiction> {
    let Some(source) = labels(&upstream.text).first().map(|label| label.to_string()) else { return Vec::new() };
    let part = upstream.children.iter().find_map(|field| field.text.strip_prefix("part: ")).map(str::to_string);
    upstream
        .children
        .iter()
        .filter(|field| field.text == "contradicts:")
        .flat_map(|field| &field.children)
        .map(|line| {
            let (says, why) = line.text.split_once("; ").unwrap_or((&line.text, ""));
            Contradiction { source: source.clone(), part: part.clone(), says: says.trim().to_string(), why: why.trim().to_string() }
        })
        .collect()
}
