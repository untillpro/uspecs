//! The reading of a specifications hub from its folder: its Library, its deliverables, and its projects, with their components.

use super::*;

/// The path of a file from the root, with `/`.
fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

fn read(root: &Path, path: &Path) -> Option<Doc> {
    std::fs::read_to_string(path).ok().map(|text| parse_doc(&relative(root, path), &text))
}

/// The entries of a folder, by their names: its subfolders, then its Markdown files, the index left out.
fn entries(folder: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(folder) else { return (Vec::new(), Vec::new()) };
    let mut folders = Vec::new();
    let mut files = Vec::new();
    for entry in read.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            folders.push(path);
        } else if name.ends_with(".md") && name != "_index.md" && name != "README.md" {
            files.push(path);
        }
    }
    folders.sort();
    files.sort();
    (folders, files)
}

fn read_set(root: &Path, folder: &Path) -> RuleSet {
    let name = folder.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let index = read(root, &folder.join("_index.md"));
    let (_, files) = entries(folder);
    let topics = files.iter().filter_map(|file| std::fs::read_to_string(file).ok().map(|text| parse_topic(&relative(root, file), &text))).collect();
    RuleSet { name, folder: relative(root, folder), index, topics, empty: false }
}

/// The first product that takes a design system of the Library, `- ds:` of its `design/_index.md` naming one, whose model holds the
/// origins of the Library.
fn taker_of(root: &Path, config: &Config, library: &Path) -> Option<String> {
    for products in &config.products {
        for product in entries(&root.join(products)).0 {
            let index = ["_index.md", "README.md"].iter().find_map(|name| std::fs::read_to_string(product.join("design").join(name)).ok()).unwrap_or_default();
            let names = index.lines().take_while(|line| !line.starts_with("## ")).find_map(|line| line.strip_prefix("- ds:").map(str::to_string)).unwrap_or_default();
            if names.split(',').map(str::trim).any(|name| !name.is_empty() && library.join("design-systems").join(name).is_dir()) {
                return product.file_name().map(|name| name.to_string_lossy().into_owned());
            }
        }
    }
    None
}

/// The files of a folder and of its groups, its subfolders, as the checker loads a Grouped folder, at most `depth` deep: those of each folder
/// before those of its subfolders, each in the order of its name.
fn files_under(folder: &Path, depth: usize) -> Vec<PathBuf> {
    let (folders, mut files) = entries(folder);
    if depth > 0 {
        for sub in &folders {
            files.extend(files_under(sub, depth - 1));
        }
    }
    files
}

fn read_library(root: &Path, folder: &str, config: &Config) -> Option<Library> {
    let path = root.join(folder);
    if !path.is_dir() {
        return None;
    }
    let mut kinds = Vec::new();
    for (kind, title, code, all) in LIBRARY_KINDS {
        let (sets, _) = entries(&path.join(kind));
        let mut sets: Vec<RuleSet> = sets.iter().map(|set| read_set(root, set)).collect();
        // The default first, an empty one where the kind has none, as it holds for all with no rule yet
        sets.sort_by_key(|set| set.name != "default");
        if !all.is_empty() && !sets.iter().any(|set| set.name == "default") {
            sets.insert(0, RuleSet { name: "default".to_string(), folder: format!("{folder}/{kind}/default"), empty: true, ..RuleSet::default() });
        }
        kinds.push(LibraryKind { folder: kind.to_string(), title: title.to_string(), code: code.to_string(), sets });
    }
    let origins = files_under(&path.join("origins"), 8).iter().filter_map(|file| read(root, file)).collect();
    Some(Library { folder: folder.to_string(), index: read(root, &path.join("_index.md")), kinds, origins, taker: taker_of(root, config, &path) })
}

/// What the scope of a project holds at its root: its folders, each ending in `/`, then its files.
fn scope_of(matcher: &Scope) -> Vec<String> {
    let Ok(entries) = list_dir(matcher, "") else { return Vec::new() };
    entries.into_iter().map(|entry| if entry.dir { format!("{}/", entry.name) } else { entry.name }).collect()
}

/// The paths of a line of a component, the words in backticks before what it does.
fn paths_of(head: &str) -> Vec<String> {
    head.split('`').skip(1).step_by(2).map(|path| path.trim().to_string()).filter(|path| !path.is_empty()).collect()
}

/// The components and the subsystems of a project, or of a subsystem with a file: the name of each, before its paths, and what it is,
/// after its first `: `; a subsystem linked to a file of its own read from it, with its own, at most eight deep.
fn components_of(root: &Path, file: &Path, doc: &Doc, depth: usize) -> Vec<Component> {
    let mut found = Vec::new();
    for title in ["Components", "Subsystems"] {
        let Some(section) = doc.section(title) else { continue };
        for (offset, line) in section.lines.iter().enumerate() {
            let Some(text) = line.strip_prefix("- ") else { continue };
            let (head, what) = text.split_once(": ").unwrap_or((text, ""));
            let first = head.split(',').next().unwrap_or(head).trim();
            // A subsystem of a file of its own is a link, `[Payments](subsystems/payments.md)`
            let (name, target) = match first.strip_prefix('[').and_then(|rest| rest.split_once("](")) {
                Some((name, rest)) => (name, rest.split(')').next()),
                None => (first, None),
            };
            let (parts, own) = match (target, depth < 8) {
                (Some(target), true) => {
                    let sub = file.parent().map(|parent| join(parent, target)).unwrap_or_default();
                    match read(root, &sub) {
                        Some(sub_doc) => (components_of(root, &sub, &sub_doc, depth + 1), Some(sub_doc)),
                        None => (Vec::new(), None),
                    }
                }
                _ => (Vec::new(), None),
            };
            found.push(Component {
                name: name.to_string(),
                paths: paths_of(head),
                what: what.trim().to_string(),
                path: doc.path.clone(),
                line: section.first + offset,
                subsystem: title == "Subsystems",
                parts,
                doc: own,
            });
        }
    }
    found
}

fn read_project(root: &Path, file: &Path) -> Option<Project> {
    let doc = read(root, file)?;
    let name = doc_name(&doc).to_string();
    let folder = file.parent().map(|parent| relative(root, parent)).unwrap_or_default();
    let project_root = doc.field("root").unwrap_or_default().trim_matches('`').to_string();
    let matcher = Arc::new(Scope::new(&join(root, &project_root), &scope_lines(&doc)));
    let scope = scope_of(&matcher);
    let components = components_of(root, file, &doc, 0);
    let own = ["code-rules", "spec-rules"]
        .iter()
        .map(|sub| file.with_file_name(sub))
        .filter(|sub| sub.is_dir())
        .map(|sub| read_set(root, &sub))
        .filter(|set| set.rules().next().is_some())
        .collect();
    Some(Project { name, doc, folder, root: project_root, matcher, scope, components, own })
}

/// Reads the specifications hub at a root.
pub fn read_workspace(root: &Path) -> Option<Workspace> {
    let config = config_of(root)?;
    let library = config.library.as_deref().and_then(|folder| read_library(root, folder, &config));
    let mut deliverables = Vec::new();
    for folder in &config.deliverables {
        let (_, files) = entries(&root.join(folder));
        deliverables.extend(files.iter().filter_map(|file| read(root, file)));
    }
    let mut projects = Vec::new();
    for folder in &config.projects {
        let (folders, files) = entries(&root.join(folder));
        for sub in folders {
            let name = sub.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
            projects.extend(read_project(root, &sub.join(format!("{name}.md"))));
        }
        projects.extend(files.iter().filter_map(|file| read_project(root, file)));
    }
    projects.sort_by(|a, b| a.name.cmp(&b.name));
    let name = root.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    Some(Workspace { root: root.to_path_buf(), name, config, library, deliverables, projects })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_and_their_paths() {
        let doc = parse_doc(
            "p/p.md",
            "# p\n\nA project.\n\n## Components\n\n- Hub, `src/hub.rs`, `src/watch.rs`: the products\n- App, `src/app/`: the window\n\n## Subsystems\n\n- [Payments](subsystems/payments.md), `payments/`: settles\n",
        );
        let components = components_of(Path::new("."), Path::new("p/p.md"), &doc, 0);
        assert_eq!(components.len(), 3);
        assert_eq!(components[0].paths, ["src/hub.rs", "src/watch.rs"]);
        assert_eq!(components[0].line, 7);
        assert!(components[2].subsystem);
        assert_eq!(components[2].name, "Payments");
        let project = Project { components, ..Project::default() };
        assert_eq!(project.component_of("src/app/tree.rs").map(|one| one.name.as_str()), Some("App"));
        assert_eq!(project.component_of("src/watch.rs").map(|one| one.name.as_str()), Some("Hub"));
        assert_eq!(project.component_of("src/"), None);
        assert_eq!(project.component("Payments").map(|one| one.paths.clone()), Some(vec!["payments/".to_string()]));
    }
}
