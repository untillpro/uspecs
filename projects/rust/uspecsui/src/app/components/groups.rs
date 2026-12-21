//! The groups that hold a component of a design system of a product, as the index of its `components/` and its subfolders place it.

use uspecs_model::{DesignOf, Model};

/// The groups that hold a component of a design system of a product, or of the extension of it of a channel, whose design is in
/// `folder`, with its `/`: the names of the subfolders of its `components/` that hold it, from the outermost, each by the title of its
/// index, then of the groups of the index of its own folder, `##`, `###`, and `####`, that place it; and the rank of the innermost, the
/// folders in the order of their paths, then the groups of each index in its order. None, and the last rank, when it is in no group.
pub(super) fn group_of(model: &Model, folder: &str, at: usize) -> (Vec<String>, usize) {
    fn chain<'a>(groups: &'a [uspecs_model::Group], path: &str, rank: &mut usize, found: &mut Vec<&'a uspecs_model::Group>) -> Option<usize> {
        for group in groups {
            let own = *rank;
            *rank += 1;
            found.push(group);
            if group.path == path {
                return Some(own);
            }
            if let Some(inner) = chain(&group.groups, path, rank, found) {
                return Some(inner);
            }
            found.pop();
        }
        None
    }
    let top = format!("{folder}components");
    let file = &model.files[model.items[at].file];
    let own = file.rsplit_once('/').map_or("", |(path, _)| path);
    let Some(below) = own.strip_prefix(&top).filter(|below| below.is_empty() || below.starts_with('/')) else { return (Vec::new(), usize::MAX) };
    let mut names: Vec<String> = Vec::new();
    let mut path = top.clone();
    for part in below.split('/').filter(|part| !part.is_empty()) {
        path = format!("{path}/{part}");
        let title = model.index_by_path.get(&path).map(|&index| model.indexes[index].title.clone()).filter(|title| !title.is_empty());
        names.push(title.unwrap_or_else(|| part.to_string()));
    }
    // The folders under `components/` in the order of their paths, a block of ranks each, wide enough for the groups of any index
    let mut folders: Vec<&str> = model.indexes.iter().map(|index| index.path.as_str()).filter(|path| *path == top || path.starts_with(&format!("{top}/"))).collect();
    folders.sort_by_cached_key(|path| path.split('/').map(uspecs_model::natural).collect::<Vec<_>>());
    // A folder with no index of its own is in no block: its subfolders, if any, are its groups, after all others
    let Some(base) = folders.iter().position(|path| *path == own).map(|at| at * 100_000) else {
        let order = if names.is_empty() { usize::MAX } else { usize::MAX - 1 };
        return (names, order);
    };
    let mut rank = 0;
    let mut found = Vec::new();
    let inner = model.index_by_path.get(own).and_then(|&index| chain(&model.indexes[index].groups, model.place_of(at), &mut rank, &mut found));
    names.extend(found.iter().map(|group| group.name.clone()));
    match (names.is_empty(), inner) {
        (true, _) => (names, usize::MAX),
        (false, Some(inner)) => (names, base + inner),
        (false, None) => (names, base + 99_999),
    }
}

/// The design system of a product, or the extension of it of a channel, whose components a group or a subfolder of `components/`
/// holds, by the path of the group: the path of the design system, and the name of the group of the first level that holds it, as the
/// section Components heads it. None for any other group.
pub(in crate::app) fn components_group(model: &Model, path: &str) -> Option<(String, String)> {
    let (system, rest) = path.split_once("/components/")?;
    model.design_at(system).filter(|design| matches!(design.of, DesignOf::System { .. } | DesignOf::Extension))?;
    let top = format!("{system}/components/{}", rest.split('/').next()?);
    let name = match model.group(&top) {
        Some((_, group)) => group.name.clone(),
        // A subfolder, by the title of its index, as its groups are within it
        None => model.index_by_path.get(&top).map(|&index| model.indexes[index].title.clone()).filter(|title| !title.is_empty()).unwrap_or_else(|| top.rsplit('/').next().unwrap_or_default().to_string()),
    };
    Some((system.to_string(), name))
}
