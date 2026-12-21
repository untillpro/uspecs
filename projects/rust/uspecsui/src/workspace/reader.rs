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

/// The first product of the hub, whose model holds the origins of the Library, as that of each product does.
fn taker_of(root: &Path, config: &Config) -> Option<String> {
    let is_product = |folder: &PathBuf| folder.join("_index.md").is_file() || folder.join("README.md").is_file();
    let named = config.products.iter().flat_map(|products| entries(&root.join(products)).0).find(is_product)?;
    named.file_name().map(|name| name.to_string_lossy().into_owned())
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

/// The Library, with its kinds and their defaults, empty, while its folder is empty or not there.
fn read_library(root: &Path, folder: &str, config: &Config) -> Library {
    let path = root.join(folder);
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
    Library { folder: folder.to_string(), index: read(root, &path.join("_index.md")), kinds, origins, taker: taker_of(root, config) }
}

/// What the scope of a project holds at its root: its folders, each ending in `/`, then its files.
fn scope_of(matcher: &Scope) -> Vec<String> {
    let Ok(entries) = list_dir(matcher, "") else { return Vec::new() };
    entries.into_iter().map(|entry| if entry.dir { format!("{}/", entry.name) } else { entry.name }).collect()
}

/// The folders of the scope of a project that no component holds, the topmost of each: a folder over the path of a component is looked
/// into, and one under it is its own.
fn loose_of(matcher: &Scope, components: &[Component]) -> Vec<String> {
    fn paths<'a>(components: &'a [Component], found: &mut Vec<&'a str>) {
        for component in components {
            found.extend(component.paths.iter().map(|path| path.trim_start_matches("./").trim_end_matches('/')));
            paths(&component.parts, found);
        }
    }
    fn walk(matcher: &Scope, dir: &str, owned: &[&str], found: &mut Vec<String>) {
        for entry in list_dir(matcher, dir).unwrap_or_default().into_iter().filter(|entry| entry.dir) {
            let path = if dir.is_empty() { entry.name } else { format!("{dir}/{}", entry.name) };
            if owned.iter().any(|own| path == *own || path.starts_with(&format!("{own}/"))) {
                continue;
            }
            if owned.iter().any(|own| own.starts_with(&format!("{path}/"))) {
                walk(matcher, &path, owned, found);
            } else {
                found.push(path);
            }
        }
    }
    let mut owned = Vec::new();
    paths(components, &mut owned);
    let mut found = Vec::new();
    // A component at the root holds every folder
    if !owned.iter().any(|own| own.is_empty() || *own == ".") {
        walk(matcher, "", &owned, &mut found);
    }
    found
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
    let part_owners = part_owners(&doc.part_owners);
    let loose = loose_of(&matcher, &components);
    let issues = entries(&file.with_file_name("issues")).1.iter().filter_map(|issue| read(root, issue)).collect();
    Some(Project { name, doc, folder, root: project_root, matcher, scope, components, part_owners, own, loose, issues })
}

/// Reads the specifications hub at a root.
pub fn read_workspace(root: &Path) -> Option<Workspace> {
    let config = config_of(root)?;
    let library = config.library.as_deref().map(|folder| read_library(root, folder, &config));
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
    let mut workspace = Workspace { root: root.to_path_buf(), name, config, library, deliverables, projects, marks: Vec::new(), issues: Vec::new(), problems: Vec::new() };
    workspace.marks = marks(&workspace);
    workspace.issues = code_issues(&workspace);
    Some(workspace)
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
