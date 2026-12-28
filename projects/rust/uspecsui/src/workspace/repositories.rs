//! The repositories that the projects of a specifications hub are in: those of `.specshub/repos.yml`, and that of the hub itself; which
//! one a project is in follows from its root, and the web page of its code from that of its repository, with nothing mounted.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use super::{Config, Project, Workspace};
use crate::remote::{self, Host, Placed};
use crate::state::{git, normalize, repo_of};

/// The key of the page of a repository, before its name.
pub const REPOSITORY: &str = "repository/";

/// The ID of the repository of the hub itself when `repos.yml` does not list it: that of no folder, so that it is apart from one listed by
/// the same name, and the same in every checkout, whatever its folder is called.
const OWN: &str = ".";

/// A repository of the hub: its ID, its name, its web page, and its default branch, the last two when they are known.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Repository {
    /// What its page, its star, and its projects know it by: its name, or [`OWN`].
    pub id: String,
    pub name: String,
    pub url: Option<String>,
    pub branch: Option<String>,
    /// The `repos.yml` that lists it, by its path in the hub; empty when none does.
    pub file: String,
}

impl Repository {
    /// The key of its page.
    pub fn page(&self) -> String {
        format!("{REPOSITORY}{}", self.id)
    }
}

/// Where the hub itself is: the web page of its repository, its default branch, and the path of the hub in it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Home {
    url: Option<String>,
    branch: Option<String>,
    path: String,
}

/// The home of each hub read, as asking git for it at every read would slow them all, and a remote hardly changes while the app runs.
static HOMES: LazyLock<Mutex<HashMap<PathBuf, Home>>> = LazyLock::new(Mutex::default);

fn home_of(root: &Path) -> Home {
    if let Some(home) = HOMES.lock().ok().and_then(|homes| homes.get(root).cloned()) {
        return home;
    }
    let home = repo_of(root).map_or_else(Home::default, |(_, path)| Home {
        // Its URL as git has it, as that of `repo_of` has lost its scheme and its port
        url: git(root, &["remote", "get-url", "origin"]).and_then(|remote| web(&remote)),
        branch: git(root, &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]).and_then(|name| name.strip_prefix("origin/").map(str::to_string)),
        path,
    });
    if let Ok(mut homes) = HOMES.lock() {
        homes.insert(root.to_path_buf(), home.clone());
    }
    home
}

/// The web page of a repository, by the URL of its remote in any form: one over HTTP as it is, its scheme and its port too, but for its
/// user and `.git`; one over SSH, whose port is no web page's, over HTTPS; none for one that is on no server, such as a folder.
fn web(url: &str) -> Option<String> {
    let url = url.trim();
    if let Some((scheme, rest)) = url.split_once("://").filter(|(scheme, _)| ["http", "https"].contains(&scheme.to_lowercase().as_str())) {
        let (server, path) = rest.split_once('/')?;
        let server = server.rsplit('@').next().unwrap_or(server).to_lowercase();
        let path = path.trim_end_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path);
        return (!server.is_empty() && !path.is_empty() && !url.contains(char::is_whitespace)).then(|| format!("{}://{server}/{path}", scheme.to_lowercase()));
    }
    let remote = normalize(url);
    let on_server = remote.split_once('/').is_some_and(|(host, path)| host.contains('.') && !host.starts_with('.') && !path.is_empty());
    (on_server && !remote.contains(char::is_whitespace)).then(|| format!("https://{remote}"))
}

/// The web page of a folder of a repository, on a branch, or that of the repository for the whole of it; none for a folder on a host whose
/// pages are not known.
fn code_url(web: &str, branch: Option<&str>, path: &str) -> Option<String> {
    let path = path.trim_matches('/');
    if path.is_empty() {
        return Some(web.to_string());
    }
    if path.split('/').any(|part| part == "..") {
        return None;
    }
    let host = Host::of(&normalize(web))?;
    // `HEAD` is the default branch, as both hosts take it, when its name is not known
    let placed = Placed { web: web.to_string(), host, folder: PathBuf::new(), path: path.to_string(), line: None, is_folder: true };
    Some(remote::url(&placed, branch.unwrap_or("HEAD")))
}

/// The parts of a root that say where it is, `.` left out.
fn parts_of(root: &str) -> Vec<&str> {
    root.split('/').filter(|part| !part.is_empty() && *part != ".").collect()
}

/// The repository that the root of a project names under the folder of the repositories, and its path there; none for a root in the
/// repository of the hub itself.
fn mounted<'a>(repos: &str, root: &'a str) -> Option<(&'a str, String)> {
    let (folder, parts) = (parts_of(repos), parts_of(root));
    let name = parts.get(folder.len()).filter(|_| parts.starts_with(&folder))?;
    Some((name, parts[folder.len() + 1..].join("/")))
}

/// Gives each project its repository and the web page of its code, and the repositories of the hub, by name, case aside: those that
/// `repos.yml` lists, with a project or not, one that only a root names, and that of the hub itself, when a project is in it: the one
/// listed by its URL, or one more, by the name of the hub.
pub(super) fn place_projects(root: &Path, hub: &str, config: &Config, projects: &mut [Project]) -> Vec<Repository> {
    let listed = uspecs_model::repositories_of(root);
    let own = projects.iter().any(|project| mounted(&config.repos, &project.root).is_none());
    let home = if own { home_of(root) } else { Home::default() };
    let file = uspecs_model::hub_config(root).and_then(|hub| Some(hub.parent()?.strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/")));
    place(listed, &file.map_or_else(String::new, |folder| format!("{folder}/repos.yml")), &home, hub, config, projects)
}

fn place(listed: Vec<uspecs_model::Repository>, file: &str, home: &Home, hub: &str, config: &Config, projects: &mut [Project]) -> Vec<Repository> {
    let mut found: Vec<Repository> =
        listed.into_iter().map(|one| Repository { id: one.name.clone(), url: web(&one.url), branch: Some(one.default_branch), name: one.name, file: file.to_string() }).collect();
    // The hub may list its own repository too: known by its URL, or, with no remote to tell it by, by its name
    let own = found.iter().find(|one| match &home.url {
        Some(url) => one.url.as_ref().is_some_and(|other| normalize(other) == normalize(url)),
        None => one.name == hub,
    });
    let own = own.map_or_else(|| OWN.to_string(), |one| one.id.clone());
    for project in projects.iter_mut() {
        if let Some((name, path)) = mounted(&config.repos, &project.root) {
            let known = found.iter().find(|one| one.id == name).cloned();
            project.repository = name.to_string();
            project.url = known.as_ref().and_then(|one| code_url(one.url.as_deref()?, one.branch.as_deref(), &path));
            if known.is_none() {
                found.push(Repository { id: name.to_string(), name: name.to_string(), ..Repository::default() });
            }
        } else {
            let path = parts_of(&home.path).into_iter().chain(parts_of(&project.root)).collect::<Vec<_>>().join("/");
            project.repository = own.clone();
            project.url = home.url.as_deref().and_then(|url| code_url(url, home.branch.as_deref(), &path));
            if !found.iter().any(|one| one.id == own) {
                found.push(Repository { id: own.clone(), name: hub.to_string(), url: home.url.clone(), branch: home.branch.clone(), file: String::new() });
            }
        }
    }
    found.sort_by_cached_key(|one| (one.name.to_lowercase(), one.name.clone()));
    found
}

impl Workspace {
    pub fn repository(&self, id: &str) -> Option<&Repository> {
        self.repositories.iter().find(|one| one.id == id)
    }

    /// The name of the repository that a project is in.
    pub fn repository_name(&self, project: &Project) -> String {
        self.repository(&project.repository).map_or_else(|| project.repository.clone(), |one| one.name.clone())
    }

    /// The projects in a repository, by name, case aside.
    pub fn projects_of(&self, repository: &str) -> Vec<&Project> {
        let mut projects: Vec<&Project> = self.projects.iter().filter(|project| project.repository == repository).collect();
        projects.sort_by_cached_key(|project| project.name.to_lowercase());
        projects
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(name: &str, root: &str) -> Project {
        Project { name: name.into(), root: root.into(), ..Project::default() }
    }

    fn listed(name: &str, url: &str) -> uspecs_model::Repository {
        uspecs_model::Repository { name: name.into(), url: url.into(), default_branch: "main".into() }
    }

    fn config() -> Config {
        Config { repos: ".repos".into(), ..Config::default() }
    }

    #[test]
    fn a_root_tells_the_repository() {
        assert_eq!(mounted(".repos", ".repos/kitchen/web/"), Some(("kitchen", "web".to_string())));
        assert_eq!(mounted(".repos", "./.repos/kitchen"), Some(("kitchen", String::new())));
        assert_eq!(mounted("code/repos", "code/repos/kitchen/.github/"), Some(("kitchen", ".github".to_string())));
        assert_eq!(mounted(".repos", "code/backend/"), None);
        assert_eq!(mounted(".repos", "./"), None);
        assert_eq!(mounted(".repos", ".repos/"), None);
    }

    #[test]
    fn the_repositories_and_the_urls_of_a_hub() {
        let mut projects = vec![project("ordering", "code/backend/"), project("Web", ".repos/kitchen/web/"), project("devops", ".repos/kitchen/"), project("lost", ".repos/gone/")];
        let home = Home { url: Some("https://github.com/acme/shop".into()), branch: None, path: "docs".into() };
        let repositories = place(vec![listed("payments", "https://github.com/acme/payments"), listed("kitchen", "git@github.com:acme/kitchen.git")], ".specshub/repos.yml", &home, "Shop", &config(), &mut projects);
        let names: Vec<&str> = repositories.iter().map(|one| one.name.as_str()).collect();
        assert_eq!(names, ["gone", "kitchen", "payments", "Shop"]);
        assert_eq!(repositories[1].url.as_deref(), Some("https://github.com/acme/kitchen"));
        let urls: Vec<Option<&str>> = projects.iter().map(|project| project.url.as_deref()).collect();
        assert_eq!(
            urls,
            [
                Some("https://github.com/acme/shop/tree/HEAD/docs/code/backend"),
                Some("https://github.com/acme/kitchen/tree/main/web"),
                Some("https://github.com/acme/kitchen"),
                None
            ]
        );
        let workspace = Workspace { projects, repositories, ..Workspace::default() };
        let named = |repository: &str| -> Vec<String> { workspace.projects_of(repository).iter().map(|project| project.name.clone()).collect() };
        assert_eq!(named("kitchen"), ["devops", "Web"]);
        assert_eq!(named(OWN), ["ordering"]);
        assert!(named("payments").is_empty());
        assert_eq!(workspace.repository("kitchen").map(Repository::page).as_deref(), Some("repository/kitchen"));
    }

    #[test]
    fn a_hub_that_no_project_is_in_and_one_that_lists_itself() {
        let mut projects = vec![project("web", ".repos/kitchen/")];
        let repositories = place(vec![listed("kitchen", "https://github.com/acme/kitchen")], "", &Home::default(), "shop", &config(), &mut projects);
        assert_eq!(repositories.len(), 1);
        let mut projects = vec![project("ordering", "./")];
        let repositories = place(vec![listed("shop", "https://github.com/acme/shop")], "", &Home::default(), "shop", &config(), &mut projects);
        assert_eq!(repositories.len(), 1);
        assert_eq!(projects[0].repository, "shop");
    }

    #[test]
    fn the_repository_of_the_hub_is_told_by_its_url() {
        let home = Home { url: Some("https://github.com/acme/shop".into()), branch: None, path: String::new() };
        // In a folder of another name
        let mut projects = vec![project("ordering", "./")];
        let repositories = place(vec![listed("shop", "git@github.com:acme/shop.git")], "", &home, "worktree", &config(), &mut projects);
        assert_eq!(repositories.len(), 1);
        assert_eq!(projects[0].repository, "shop");
        // Another one, listed by the name of the folder, stays apart
        let mut projects = vec![project("ordering", "./"), project("web", ".repos/shop/")];
        let repositories = place(vec![listed("shop", "https://github.com/other/shop")], "", &home, "shop", &config(), &mut projects);
        assert_eq!(repositories.len(), 2);
        assert_eq!([projects[0].repository.as_str(), projects[1].repository.as_str()], [OWN, "shop"]);
    }

    #[test]
    fn web_pages() {
        assert_eq!(web("https://user:token@github.com/acme/kitchen.git").as_deref(), Some("https://github.com/acme/kitchen"));
        assert_eq!(web("http://git.acme.test:3000/shop/kitchen.git").as_deref(), Some("http://git.acme.test:3000/shop/kitchen"));
        assert_eq!(web("ssh://git@gitlab.acme.test:2222/shop/kitchen.git").as_deref(), Some("https://gitlab.acme.test/shop/kitchen"));
        assert_eq!(code_url("http://gitlab.acme.test:8080/shop/kitchen", Some("main"), "web").as_deref(), Some("http://gitlab.acme.test:8080/shop/kitchen/-/tree/main/web"));
        assert_eq!(web("C:/code/kitchen"), None);
        assert_eq!(web("../kitchen"), None);
        // On another host, the page of the repository alone is known
        assert_eq!(code_url("https://bitbucket.org/acme/kitchen", Some("main"), "").as_deref(), Some("https://bitbucket.org/acme/kitchen"));
        assert_eq!(code_url("https://bitbucket.org/acme/kitchen", Some("main"), "web"), None);
        assert_eq!(code_url("https://gitlab.com/acme/kitchen", Some("main"), "web").as_deref(), Some("https://gitlab.com/acme/kitchen/-/tree/main/web"));
    }
}
