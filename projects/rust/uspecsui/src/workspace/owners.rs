//! The owners of the projects of a specifications hub: the `owner` of each, the `part_owners` of some of its components and subsystems, the
//! one owner of each part, and what a Stakeholder of the Library owns.

use super::*;

/// The field of a project that names the owners of its parts, a list under it.
pub(super) const PART_OWNERS: &str = "part_owners";

/// An owner of some parts of a project: who, as its file writes them, a link to a Stakeholder of the Library, what they answer for, and the
/// labels of their parts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartOwner {
    pub person: String,
    pub responsibility: String,
    pub parts: Vec<String>,
}

/// What a Stakeholder of the Library owns of a project: the project whole, or some parts of it, with what they answer for.
pub struct Owned<'a> {
    pub project: &'a Project,
    pub part: Option<&'a PartOwner>,
}

/// The ID of the origin of the Library that a link names, `[library/JaneDoe]`; none of any other text.
pub fn library_origin(text: &str) -> Option<&str> {
    let id = text.trim().strip_prefix("[library/")?.strip_suffix(']')?;
    (!id.is_empty() && !id.contains([']', '['])).then_some(id)
}

/// The owners of parts in the lines under `- part_owners:`: a bullet per owner, with `responsibility` and `parts` under it.
pub(super) fn part_owners(lines: &[String]) -> Vec<PartOwner> {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let top = lines.iter().map(|line| indent(line)).min().unwrap_or_default();
    let mut found: Vec<PartOwner> = Vec::new();
    for line in lines {
        let Some(text) = line.trim_start().strip_prefix("- ") else { continue };
        if indent(line) == top {
            found.push(PartOwner { person: text.trim().to_string(), ..PartOwner::default() });
        } else if let (Some(owner), Some((key, value))) = (found.last_mut(), text.split_once(':')) {
            match key {
                "responsibility" => owner.responsibility = value.trim().to_string(),
                "parts" => owner.parts = value.split(',').filter_map(|part| part.trim().strip_prefix('[')?.strip_suffix(']')).map(str::to_string).collect(),
                _ => {}
            }
        }
    }
    found
}

/// What the labels of the parts of a subsystem start with, the ID of its file, `payments/`, as `[payments/Bill]`.
fn qualifier(subsystem: &Component) -> Option<String> {
    subsystem.doc.as_ref().map(|doc| format!("{}/", doc_name(doc)))
}

impl Project {
    /// The component or the subsystem that a label of `parts` names: by its name in the file of the project, or by `<subsystem>/<name>` in
    /// the file of a subsystem.
    pub fn part(&self, label: &str) -> Option<&Component> {
        if let Some(part) = self.components.iter().find(|part| part.name == label) {
            return Some(part);
        }
        self.all_components().into_iter().find_map(|subsystem| {
            let name = label.strip_prefix(&qualifier(subsystem)?)?;
            subsystem.parts.iter().find(|part| part.name == name)
        })
    }

    /// The one owner of a component or a subsystem, as the file of the project writes it: who `part_owners` gives it to, else the owner of the
    /// subsystem it is in, else the owner of the project.
    pub fn owner_of(&self, part: &Component) -> Option<&str> {
        self.owner_under(&self.components, "", self.doc.field("owner"), part)
    }

    fn owner_under<'a>(&'a self, parts: &[Component], over: &str, owner: Option<&'a str>, part: &Component) -> Option<&'a str> {
        parts.iter().find_map(|one| {
            let label = format!("{over}{}", one.name);
            let own = self.part_owners.iter().find(|owner| owner.parts.contains(&label)).map(|owner| owner.person.as_str()).or(owner);
            if std::ptr::eq(one, part) { own } else { self.owner_under(&one.parts, &qualifier(one)?, own, part) }
        })
    }
}

impl Library {
    /// The origin of the Library of an ID, the first word of its title, `JaneDoe` or `POS-CODE: The code of the POS`.
    pub fn origin(&self, id: &str) -> Option<&Doc> {
        self.origins.iter().find(|origin| doc_name(origin) == id)
    }
}

impl Workspace {
    /// What a Stakeholder of the Library owns, by their ID: the projects they own whole, then the parts of others.
    pub fn owned(&self, id: &str) -> Vec<Owned<'_>> {
        let whole = self.projects.iter().filter(|project| project.doc.field("owner").and_then(library_origin) == Some(id)).map(|project| Owned { project, part: None });
        let parts = self
            .projects
            .iter()
            .flat_map(|project| project.part_owners.iter().map(move |part| Owned { project, part: Some(part) }))
            .filter(|owned| owned.part.is_some_and(|part| library_origin(&part.person) == Some(id)));
        whole.chain(parts).collect()
    }
}
