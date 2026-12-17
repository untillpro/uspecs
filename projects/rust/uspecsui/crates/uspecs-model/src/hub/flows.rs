//! The flows of a project, a subsystem, or a product: the nodes and the arrows of the Mermaid flowcharts of a section, and its foundation
//! parts.

use std::collections::{BTreeMap, BTreeSet};

use super::*;

pattern!(NODE, r#"^(\w+)\s*(\[\("[^"]*"\)\]|\[\["[^"]*"\]\]|\(\["[^"]*"\]\)|\["[^"]*"\])?(?::::(\w+))?$"#);
pattern!(EDGE, r"\s*-->(?:\|([^|]*)\|)?\s*");
pattern!(SHAPE, r#"^[\[(]+"|"[\])]+$"#);

pub(super) const MAX_LABEL_ITEMS: usize = 3;
/// A foundation part has arrows with more of the other parts than this, and with more than a third of them.
pub(super) const FOUNDATION: usize = 4;

pub(super) struct Node {
    pub(super) label: String,
    pub(super) shape: String,
    pub(super) class: Option<String>,
}

#[derive(Default)]
pub(super) struct Chart {
    pub(super) nodes: BTreeMap<String, Node>,
    /// The labels of the edges, with their lines.
    pub(super) labels: Vec<(usize, String)>,
    /// The nodes that an edge links.
    pub(super) linked: BTreeSet<String>,
    /// The arrows, each with its line, its sender, and its receiver.
    pub(super) arrows: Vec<(usize, String, String)>,
}

/// How many items the label of an edge names, `...` aside.
pub(super) fn label_items(label: &str) -> usize {
    label.split(',').map(str::trim).filter(|item| !item.is_empty() && *item != "...").count()
}

/// The flowcharts of `lines[start..end]`.
pub(super) fn flowchart(lines: &[String], start: usize, end: usize) -> Chart {
    let mut chart = Chart::default();
    let mut inside = false;
    for (index, line) in lines.iter().enumerate().take(end).skip(start) {
        let line = line.trim();
        if line.starts_with("```") {
            inside = line.starts_with("```mermaid");
            continue;
        }
        if !inside || line.is_empty() || ["flowchart", "graph", "classDef", "%%", "class "].iter().any(|word| line.starts_with(word)) {
            continue;
        }
        chart.labels.extend(EDGE.captures_iter(line).map(|caps| (index + 1, caps.get(1).map_or("", |label| label.as_str()).to_string())));
        let pieces: Vec<&str> = EDGE.split(line).collect();
        let mut ends: Vec<String> = Vec::new();
        for piece in &pieces {
            let Some(node) = NODE.captures(piece.trim()) else { continue };
            let id = node[1].to_string();
            if pieces.len() > 1 {
                chart.linked.insert(id.clone());
            }
            let shape = node.get(2).map_or("", |shape| shape.as_str()).to_string();
            if !shape.is_empty() || !chart.nodes.contains_key(&id) {
                let label = if shape.is_empty() { id.clone() } else { SHAPE.replace_all(&shape, "").into_owned() };
                chart.nodes.insert(id.clone(), Node { label, shape, class: node.get(3).map(|class| class.as_str().to_string()) });
            }
            ends.push(id);
        }
        chart.arrows.extend(ends.windows(2).map(|pair| (index + 1, pair[0].clone(), pair[1].clone())));
    }
    chart
}

/// The foundation parts of a file, by the IDs of their nodes, each with how many other parts it has arrows with.
pub(super) fn foundations(arrows: &[(usize, String, String)], parts: &BTreeSet<&str>) -> BTreeMap<String, usize> {
    let mut linked: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (_, sender, receiver) in arrows {
        if sender != receiver && parts.contains(sender.as_str()) && parts.contains(receiver.as_str()) {
            linked.entry(sender).or_default().insert(receiver);
            linked.entry(receiver).or_default().insert(sender);
        }
    }
    let others = parts.len().saturating_sub(1);
    linked.into_iter().filter(|(_, with)| with.len() > FOUNDATION && 3 * with.len() > others).map(|(node, with)| (node.to_string(), with.len())).collect()
}
