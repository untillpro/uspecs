//! What the approval of an item needs: that it has no open question (SpecificationItem-BR-12 of the format), so that nothing is built from an
//! item with one.

use crate::model::{Kind, Model, Problem};

/// The problems of the approved items, one per item, at its line, as `uspecs.py` words them: the open questions of a use case with those of its
/// paths, the decisions aside.
pub(crate) fn problems(model: &Model) -> Vec<Problem> {
    let mut open = vec![0usize; model.items.len()];
    for (index, item) in model.items.iter().enumerate() {
        let count = item.questions.iter().filter(|question| !question.decided()).count();
        open[index] += count;
        if item.kind == Kind::Path && model.top(index) != index {
            open[model.top(index)] += count;
        }
    }
    let approved = model.items.iter().zip(open).filter(|(item, open)| *open > 0 && item.status() == Some("approved"));
    approved
        .map(|(item, open)| Problem {
            file: model.files[item.file].clone(),
            line: item.line,
            rule: "SpecificationItem-BR-12".to_string(),
            message: format!("an approved item has no open question; {} has {open}", item.qid),
        })
        .collect()
}
