//! The issues of the projects of a specifications hub, for the tab Code issues: each file `issues/I-<n>.md`, read by its title and the
//! fields of its alert (Issue-BR-1), apart from the open questions, as an issue says what would fix the code and has nothing to decide.

use std::path::Path;

use uspecs_model::issue::{read_head, title_of};
use uspecs_model::Severity;

use super::*;

/// An issue of a project: its ID and what is wrong, as its title says, its file from the root of the hub, the page that shows it, and the
/// fields of its alert; its severity none when its alert has none that is known.
#[derive(Clone, Debug, PartialEq)]
pub struct CodeIssue {
    pub project: String,
    pub id: String,
    pub name: String,
    pub file: String,
    pub page: String,
    pub severity: Option<Severity>,
    pub owner: String,
    pub consequence: String,
    pub fix: String,
}

/// The issue in the text of its file, of the project named, its file and its page given.
fn issue_of(project: &str, file: &str, page: &str, text: &str) -> CodeIssue {
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    let at = lines.iter().position(|line| line.starts_with("# ")).unwrap_or(0);
    let (id, name) = lines.get(at).and_then(|line| title_of(line)).unwrap_or_else(|| {
        let name = lines.get(at).and_then(|line| line.strip_prefix("# ")).unwrap_or_default().trim().to_string();
        (String::new(), name)
    });
    let end = lines.iter().skip(at + 1).position(|line| line.starts_with('#')).map_or(lines.len(), |found| at + 1 + found);
    let head = read_head(&lines, (at + 1).min(lines.len()), end);
    let field = |name: &str| head.field(name).unwrap_or_default().to_string();
    CodeIssue {
        project: project.to_string(),
        id,
        name,
        file: file.to_string(),
        page: page.to_string(),
        severity: head.severity(),
        owner: field("owner"),
        consequence: field("consequence"),
        fix: field("fix"),
    }
}

/// The issues of the projects of the hub, project by project, each in the order of its ID, its number taken as a number.
pub fn code_issues(workspace: &Workspace) -> Vec<CodeIssue> {
    let mut found = Vec::new();
    for project in &workspace.projects {
        let page = format!("project/{}", project.name);
        let mut issues: Vec<CodeIssue> = project
            .issues
            .iter()
            .filter_map(|doc| std::fs::read_to_string(workspace.root.join(Path::new(&doc.path))).ok().map(|text| issue_of(&project.name, &doc.path, &page, &text)))
            .collect();
        issues.sort_by_key(|issue| (issue.id.strip_prefix("I-").and_then(|number| number.parse::<u32>().ok()).unwrap_or(u32::MAX), issue.file.clone()));
        found.extend(issues);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_an_issue() {
        let text = "# I-3: A refused charge is retried forever\n\n> [!CAUTION]\n> - owner: [library/JaneDoe]\n> - severity: high\n> - path: `a.go`\n> - consequence: sent again\n> - fix: stop after five\n\nHow it happens.\n";
        let issue = issue_of("backend", "projects/backend/issues/I-3.md", "project/backend", text);
        assert_eq!((issue.id.as_str(), issue.name.as_str()), ("I-3", "A refused charge is retried forever"));
        assert_eq!(issue.severity, Some(Severity::High));
        assert_eq!((issue.owner.as_str(), issue.fix.as_str()), ("[library/JaneDoe]", "stop after five"));
    }
}
