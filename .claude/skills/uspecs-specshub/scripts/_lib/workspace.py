"""A specifications hub, from its root: `.specshub/hub.yml` and `.specshub/repos.yml`, the specifications they name, the repositories, and the checks of its rules."""

from __future__ import annotations

import os
import re
import subprocess
from dataclasses import dataclass
from pathlib import Path

from .crash import Crashes
from .format import INDEX_NAMES, index_name
from .hub_file import DEFAULT_REPOS, HUB_FOLDER, HUB_YML, OLD_HUB_FOLDER, OLD_HUB_YML, VERSION, YamlError, YamlValue, config_of, hub_of, parse_yaml, product_folders
from .md import Doc
from .deliverables import Deliverable, ProductFacts, check_deliverable, check_prd_links, check_product_deliverables, read_deliverable
from .model import CHANGELOG, ENUMS, SPECSHUB, changes_since, version_key
from .library import RuleSet, Library, Taker, check_indexes, check_takers, read_taker
from .owners import check_owners, stakeholders
from .project import KEBAB, Project, Reporter, list_files
from .questions import quote_lines

REPOS_YML: str = "repos.yml"
WORKSPACE_KEYS: list[str] = ["name", "specshub", "products", "deliverables", "projects", "library", "repos", "index"]
WORKSPACE_REQUIRED: list[str] = ["name", "specshub", "products", "deliverables", "projects"]
REPOSITORY_KEYS: list[str] = ["name", "url", "default_branch"]

@dataclass
class Repository:
    name: str
    url: str
    default_branch: str
    line: int


def holds_product(folder: Path) -> bool:
    """Whether a path of `products:` is a product itself, not a folder of them; a folder that the system refuses to list is an error of the system."""
    os.scandir(folder).close()
    return product_folders(folder) == [folder]


def is_deliverable(path: Path) -> bool:
    return path.is_file() and path.suffix == ".md" and path.name != index_name()


def is_project(folder: Path) -> bool:
    return (folder / f"{folder.name}.md").is_file()


class Workspace(Reporter):
    """A specifications hub, from its root: the folder with `.specshub/`, or with `.uspecs/` before 0.24."""

    def __init__(self, root: Path, crashes: Crashes | None = None) -> None:
        super().__init__(root, crashes)
        self.config: Path = config_of(root) or root / HUB_FOLDER / HUB_YML
        self.repos_file: Path = self.config.parent / REPOS_YML
        self.repos: str = DEFAULT_REPOS
        self.repositories: list[Repository] = []
        self.products: list[Path] = []
        self.deliverables: list[Deliverable] = []
        self.projects: list[Project] = []
        # The projects that did not load, by a crash, whose checks would find wrong what was never read
        self.unread: set[Path] = set()
        # Whether every deliverable and every project was found and read, as what names one that was not is no error
        self.deliverables_whole: bool = True
        self.projects_listed: bool = True
        # The same of the repositories
        self.repositories_whole: bool = True
        self.library: Library | None = None
        self.takers: list[Taker] = []
        # The files of the projects whose link definitions `uspecs.py fix` wrote
        self.defined: int = 0
        # The name of the hub, `name:` of `hub.yml`, which names the counters of the IDs of its products and its rule sets
        self.name: str = ""
        # False when the hub is written in a newer version of the format than the skill, which then checks nothing more
        self.supported: bool = True

    @staticmethod
    def holds(folder: Path) -> bool:
        return config_of(folder) is not None

    def load(self) -> None:
        if self.config.parent.name == OLD_HUB_FOLDER:
            self.notes.append(f"{self.rel(self.config)}:1: the folder of a hub before 0.24; run `uspecs.py fix` on the root of the hub, which moves it to `{HUB_FOLDER}/{HUB_YML}`, with `{REPOS_YML}`")
        for path in sorted(self.config.parent.iterdir()):
            if path.name not in (self.config.name, REPOS_YML):
                self.error(path, 1, "SpecificationsHub-BR-1", f"`{self.config.parent.name}/` holds `{self.config.name}` and `{REPOS_YML}` alone")
        try:
            config: dict[str, tuple[YamlValue, int]] = parse_yaml(self.config.read_text(encoding="utf-8"))
        except YamlError as problem:
            self.error(self.config, problem.line, "SpecificationsHub-BR-1", str(problem))
            return
        for key, (_, line) in config.items():
            if key not in WORKSPACE_KEYS:
                self.error(self.config, line, "SpecificationsHub-BR-1", f"`{key}` is no key of {self.config.name}; its keys: {', '.join(WORKSPACE_KEYS)}")
        for key in WORKSPACE_REQUIRED:
            if key not in config:
                example: str = (
                    f'`specshub: "{SPECSHUB}"`'
                    if key == "specshub"
                    else f"`name: {self.root.name}`, in kebab-case, unique among the hubs of the repository"
                    if key == "name"
                    else f"`{key}: [specs/{key}]`, or `{key}: []` for none"
                )
                self.error(self.config, 1, "SpecificationsHub-BR-1", f"no `{key}:`, e.g. {example}")
        if not self.check_version(config.get("specshub")):
            self.supported = False
            return
        if "name" in config:
            name, line = config["name"]
            if not isinstance(name, str) or not KEBAB.fullmatch(name):
                self.error(self.config, line, "SpecificationsHub-BR-1", "`name` is the name of the hub, in kebab-case, e.g. `ordering`")
            else:
                self.name = name
                with self.crashes.at(self.config, line):
                    self.check_name(line)
        if "repos" in config:
            repos, line = config["repos"]
            if not isinstance(repos, str) or not repos or repos.startswith(("/", "..")):
                self.error(self.config, line, "SpecificationsHub-BR-1", "`repos` is a folder, a path from the root of the hub")
            else:
                self.repos = repos.strip("/")
        if "index" in config:
            name, line = config["index"]
            if not isinstance(name, str) or name not in INDEX_NAMES:
                self.error(self.config, line, "SpecificationsHub-BR-1", f"`index` names the index of every folder of the specifications: {' or '.join(f'`{n}`' for n in INDEX_NAMES)}")
        self.repositories_whole = False
        with self.crashes.at(self.repos_file):
            self.load_repositories()
            self.repositories_whole = True
        with self.crashes.at(self.config):
            self.products = self.specifications(config, "products")
        with self.crashes.at(self.config):
            self.check_product_ids()
        kinds: frozenset[str] = ENUMS.get("DeliverableKind", frozenset())
        known: int = len(self.crashes.found)
        with self.crashes.at(self.config):
            for file in self.specifications(config, "deliverables"):
                with self.crashes.at(file):
                    self.deliverables.append(read_deliverable(file, self, kinds))
        self.deliverables_whole = len(self.crashes.found) == known
        folders: list[Path] = []
        self.projects_listed = False
        with self.crashes.at(self.config):
            folders = self.specifications(config, "projects")
            self.projects_listed = True
        for folder in folders:
            project = Project(folder, self.root, self)
            self.projects.append(project)
            self.unread.add(project.folder)
            with self.crashes.at(project.file):
                project.load()
                self.unread.remove(project.folder)
        if "library" in config:
            path, line = config["library"]
            library_folder: Path = self.root / path.strip("/") if isinstance(path, str) else self.root
            if not isinstance(path, str) or not path or path.startswith(("/", "..")):
                self.error(self.config, line, "SpecificationsHub-BR-1", "`library` is a folder, a path from the root of the hub, e.g. `specs/library`")
            elif not library_folder.is_dir():
                self.error(self.config, line, "SpecificationsHub-BR-2", f"`{path}` of `library` is no folder")
            else:
                self.library = Library(library_folder, self)
                with self.crashes.at(library_folder / index_name()):
                    self.library.load()
        taking: list[tuple[str, Path, Path, bool]] = [(folder.name, folder / index_name(), folder, True) for folder in self.products]
        taking += [(project.id, project.file, project.folder, False) for project in self.projects]
        for name, file, folder, of_product in taking:
            with self.crashes.at(file):
                self.takers.append(read_taker(name, file, folder, of_product, self))

    def check_name(self, line: int) -> None:
        """The name of the hub once among the hubs of its repository, which share the branch of the counters of the IDs (SpecificationsHub-BR-1)."""
        done: subprocess.CompletedProcess[str] = subprocess.run(
            ["git", "-C", str(self.root), "ls-files", "--full-name", "--", f":(top,glob)**/{HUB_FOLDER}/{HUB_YML}", f":(top){HUB_FOLDER}/{HUB_YML}", f":(top,glob)**/{OLD_HUB_FOLDER}/{OLD_HUB_YML}", f":(top){OLD_HUB_FOLDER}/{OLD_HUB_YML}"],
            capture_output=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
        if done.returncode != 0:
            return
        top: str = subprocess.run(["git", "-C", str(self.root), "rev-parse", "--show-toplevel"], capture_output=True, encoding="utf-8", check=False).stdout.strip()
        if not top:
            return
        for listed in sorted(set(done.stdout.split())):
            other: Path = Path(top) / listed
            if other.resolve() == self.config.resolve() or not other.is_file():
                continue
            found: tuple[Path, str] | None = hub_of(other.parent.parent)
            if found is not None and found[0].resolve() != self.root.resolve() and found[1] == self.name:
                self.error(self.config, line, "SpecificationsHub-BR-1", f"`name: {self.name}` names the hub `{listed}` of the repository too")

    def check_product_ids(self) -> None:
        """The ID of each product, the name of its folder, in kebab-case, once among the products of the hub (ProductSpecification-BR-1)."""
        seen: dict[str, Path] = {}
        for folder in self.products:
            if not KEBAB.fullmatch(folder.name):
                self.error(folder / index_name(), 1, "ProductSpecification-BR-1", f"`{folder.name}/`: the ID of a product is the name of its folder, in kebab-case")
            elif folder.name in seen:
                self.error(folder / index_name(), 1, "ProductSpecification-BR-1", f"`{folder.name}` is the ID of `{self.rel(seen[folder.name])}` too")
            else:
                seen[folder.name] = folder

    def taker(self, folder: Path) -> Taker | None:
        """The product or the project of a folder, with the rules it takes."""
        for taker in self.takers:
            if taker.file.parent.resolve() == folder.resolve():
                return taker
        return None

    def check_version(self, value: tuple[YamlValue, int] | None) -> bool:
        """The version of the format that `hub.yml` names, against the one the skill writes (BR-29); False when it is newer."""
        if value is None:
            return True
        version, line = value
        if not isinstance(version, str) or not VERSION.fullmatch(version):
            self.error(self.config, line, "BR-29", f"`specshub` is the version of the format, `specshub: \"{SPECSHUB}\"`")
            return True
        if version_key(version) > version_key(SPECSHUB):
            self.error(self.config, line, "BR-29", f"SpecsHub {version}, and the skill writes {SPECSHUB}; update the skill to check it")
            return False
        if version_key(version) < version_key(SPECSHUB):
            changes: list[str] = changes_since(version, CHANGELOG)
            self.notes.append(f"{self.rel(self.config)}:{line}: SpecsHub {version}, and the skill writes {SPECSHUB}; migrate it, and raise its version; the changes since {version}, from CHANGELOG.md:" + "".join(f"\n  - {change}" for change in changes))
        return True

    def load_repositories(self) -> None:
        if not self.repos_file.is_file():
            return
        try:
            config: dict[str, tuple[YamlValue, int]] = parse_yaml(self.repos_file.read_text(encoding="utf-8"))
        except YamlError as problem:
            self.error(self.repos_file, problem.line, "SpecificationsHub-BR-1", str(problem))
            return
        for key, (_, line) in config.items():
            if key != "repos":
                self.error(self.repos_file, line, "SpecificationsHub-BR-1", f"`{key}` is no key of {REPOS_YML}; it has `repos` alone")
        if "repos" not in config:
            self.error(self.repos_file, 1, "SpecificationsHub-BR-1", f"no `repos:`, the list of the repositories; or no {REPOS_YML}")
            return
        entries, line = config["repos"]
        if isinstance(entries, str):
            self.error(self.repos_file, line, "SpecificationsHub-BR-1", "`repos` is a list")
            return
        seen: set[str] = set()
        for position, entry in enumerate(entries):
            at: int = line + 1 + position
            if not isinstance(entry, dict):
                self.error(self.repos_file, at, "SpecificationsHub-BR-1", f"a repository has {', '.join(REPOSITORY_KEYS)}: {entry}")
                continue
            for key in entry:
                if key not in REPOSITORY_KEYS:
                    self.error(self.repos_file, at, "SpecificationsHub-BR-1", f"`{key}` is no key of a repository; its keys: {', '.join(REPOSITORY_KEYS)}")
            missing: list[str] = [key for key in REPOSITORY_KEYS if not entry.get(key)]
            if missing:
                self.error(self.repos_file, at, "SpecificationsHub-BR-1", f"a repository with no {', '.join(missing)}")
                continue
            if entry["name"] in seen or "/" in entry["name"]:
                self.error(self.repos_file, at, "SpecificationsHub-BR-1", f"`{entry['name']}`: the name of a repository is a folder, once")
                continue
            seen.add(entry["name"])
            self.repositories.append(Repository(entry["name"], entry["url"], entry["default_branch"], at))

    def specifications(self, config: dict[str, tuple[YamlValue, int]], key: str) -> list[Path]:
        """The folders of the specifications that a key names: each path is one, or a folder of them."""
        if key not in config:
            return []
        paths, line = config[key]
        if isinstance(paths, str):
            self.error(self.config, line, "SpecificationsHub-BR-1", f"`{key}` is a list of paths, `[]` for none")
            return []
        holds = holds_product if key == "products" else is_project if key == "projects" else is_deliverable

        def check(spec: Path) -> bool:
            """Whether a path is a specification; one that could not be read is, so that it alone is not checked."""
            with self.crashes.at(spec):
                return holds(spec)
            return True

        found: list[Path] = []
        for path in paths:
            if not isinstance(path, str) or not path:
                self.error(self.config, line, "SpecificationsHub-BR-1", f"`{key}` is a list of paths")
                continue
            folder: Path = self.root / path.strip("/")
            kind: str = key.rstrip("s")
            if not folder.is_dir() and not (key == "deliverables" and check(folder)):
                self.error(self.config, line, "SpecificationsHub-BR-2", f"`{path}` of `{key}` is no folder" + (", and no deliverable" if key == "deliverables" else ""))
                continue
            known: int = len(self.crashes.found)
            itself: bool = check(folder)
            named: list[Path] = [folder] if itself else []
            if not itself or len(self.crashes.found) > known:
                # When the folder could not be read, what it holds tells whether it is a folder of them
                named = (product_folders(folder) if key == "products" else [sub for sub in sorted(folder.iterdir()) if check(sub)]) or named
            if not named:
                more: str = "; the index of a product named by its own path has a `purpose`" if key == "products" else ""
                self.error(self.config, line, "SpecificationsHub-BR-2", f"`{path}` of `{key}` is no {kind} specification, and holds none{more}")
            for spec in named:
                if spec.resolve() in {other.resolve() for other in found}:
                    self.error(self.config, line, "SpecificationsHub-BR-2", f"`{self.rel(spec)}` is reached twice by `{key}`")
                else:
                    found.append(spec)
        return found

    # --- checks

    def check(self, products: list[ProductFacts], fix: bool = False) -> int:
        """The checks across the specifications; the number of indexes of rule sets that the checker wrote."""
        if not self.supported:
            return 0
        for taker in self.takers:
            with self.crashes.at(taker.file):
                check_takers(self.library, [taker], self)
        rule_sets: list[RuleSet] = [*(self.library.rule_sets.values() if self.library else []), *(own for taker in self.takers for own in taker.own)]
        written: int = 0
        for rule_set in rule_sets:
            with self.crashes.at(rule_set.folder / index_name()):
                written += check_indexes([rule_set], fix, self)
        by_file: dict[Path, Project] = {project.file.resolve(): project for project in self.projects}
        deliverables: dict[Path, Deliverable] = {deliverable.file.resolve(): deliverable for deliverable in self.deliverables}
        for deliverable in self.deliverables if self.projects_listed else []:
            with self.crashes.at(deliverable.file):
                check_deliverable(deliverable, self, set(by_file))
        levels: list[Path] = [*deliverables, *(project.folder.resolve() for project in self.projects)]
        for facts in products:
            if self.deliverables_whole:
                with self.crashes.at(facts.folder / "deliverables.md"):
                    check_product_deliverables(facts, self, deliverables)
            with self.crashes.at(facts.folder / index_name()):
                check_prd_links(facts, self, levels)
        with self.crashes.at(self.config):
            self.check_levels(products)
        for project in self.read_projects():
            with self.crashes.at(project.file):
                self.check_project(project, by_file)
        # With the origins of the Library not read, no owner is known, and none is wrong
        with self.crashes.at(self.config):
            people: dict[str, Path] = stakeholders(self.library.folder if self.library else None)
            for project in self.read_projects():
                with self.crashes.at(project.file):
                    self.defined += check_owners(project, people, fix)
        with self.crashes.at(self.config):
            self.check_overlaps()
        return written

    def read_projects(self) -> list[Project]:
        """The projects that loaded, as one that did not would claim files and links that are not its own."""
        return [project for project in self.projects if project.folder not in self.unread]

    def check_project(self, project: Project, by_file: dict[Path, Project]) -> None:
        """The checks of a project, then, with its code there, of its paths and of what its components cover."""
        project.check(by_file)
        if project.root_rel is None:
            return
        names: set[str] = {repository.name for repository in self.repositories}
        parts: list[str] = project.root_rel.strip("/").split("/")
        if "/".join(parts[: len(self.repos.split("/"))]) == self.repos:
            rest: list[str] = parts[len(self.repos.split("/")) :]
            if not rest or (rest[0] not in names and self.repositories_whole):
                self.error(project.file, project.root_line, "SpecificationsHub-BR-3", f"`{project.root_rel}` is under `{self.repos}/`, and names no repository of {REPOS_YML}" + (f"; its repositories: {', '.join(sorted(names))}" if names else ""))
                return
            if not (project.root or self.root).is_dir():
                self.notes.append(f"{self.rel(project.file)}:{project.root_line}: the code of {project.id} is not there, `{project.root_rel}`; mount {rest[0]} to check its paths and their coverage, ProjectSpecification-BR-3 and BR-6")
                return
        elif not (project.root or self.root).is_dir():
            self.error(project.file, project.root_line, "ProjectSpecification-BR-3", f"`{project.root_rel}` is no folder of the hub")
            return
        for check in (project.check_paths, project.check_coverage):
            with self.crashes.at(project.file):
                check()

    def check_levels(self, products: list[ProductFacts]) -> None:
        """Each level links the one under it alone: a project no deliverable and no product, a deliverable no product."""
        above_project: list[Path] = [facts.folder.resolve() for facts in products] + [deliverable.file.resolve() for deliverable in self.deliverables]
        sources: list[tuple[Path, Doc, list[Path], str]] = []
        for project in self.read_projects():
            for part in project.parts:
                sources.append((part.file, part.doc, above_project, "a project links no deliverable and no product"))
            for issue in project.issues:
                sources.append((issue.file, issue.doc, above_project, "a project links no deliverable and no product"))
        for deliverable in self.deliverables:
            if deliverable.doc is not None:
                sources.append((deliverable.file, deliverable.doc, [facts.folder.resolve() for facts in products], "a deliverable links no product"))
        for file, doc, above, message in sources:
            # The quote of an open question may link any item of the hub, as it goes once the question is decided
            quoting: set[int] = quote_lines(doc.lines)
            for target, line in doc.links:
                if re.match(r"[a-z]+:", target) or target.startswith("#") or line in quoting:
                    continue
                resolved: Path = (file.parent / target.split("#")[0]).resolve()
                if any(resolved == level or level in resolved.parents for level in above):
                    self.error(file, line, "SpecificationsHub-BR-4", f"{target}: {message}; the level above links it")

    def check_overlaps(self) -> None:
        """A file of a repository is in the scope of one project at most."""
        owner: dict[Path, Project] = {}
        reported: set[tuple[str, str]] = set()
        for project in self.read_projects():
            for file in project.scoped_files():
                other: Project | None = owner.get(file)
                if other is None:
                    owner[file] = project
                elif (other.id, project.id) not in reported:
                    reported.add((other.id, project.id))
                    self.error(project.file, project.root_line, "ProjectSpecification-BR-2", f"{self.rel(file)} is in the scope of {other.id} and of {project.id}; leave it out of one with a `!` pattern in its `## Scope`")

    # --- uspecs.py repos

    def repos_text(self, name: str | None) -> tuple[str, bool]:
        """The repositories with where they are mounted, the repository of the hub first, `.`; with a name, or `.`, the folders of that repository
        that no project covers. False when it names none."""
        from .mount import checkout_state

        mounted: str = self.repos + "/"
        if name is None:
            own: list[str] = [project.id for project in self.projects if project.root_rel and not project.root_rel.startswith(mounted)]
            out: list[str] = [f"# The repositories of the hub, {self.rel(self.repos_file)} mounted in {self.repos}/", ""]
            out.append(f"- . (hub): its own; projects: {', '.join(own) or 'none'}")
            for repository in self.repositories:
                folder: Path = self.root / self.repos / repository.name
                covering: list[str] = [project.id for project in self.projects if project.root_rel and project.root_rel.strip("/").startswith(f"{self.repos}/{repository.name}")]
                state: str = checkout_state(self, repository)
                out.append(f"- {repository.name}: {repository.url}, {repository.default_branch}, {state}; projects: {', '.join(covering) or 'none'}")
            return "\n".join(out) + "\n", True
        if name == ".":
            folder = self.root
        else:
            repository: Repository | None = next((repository for repository in self.repositories if repository.name == name), None)
            if repository is None:
                return "", False
            folder = self.root / self.repos / repository.name
        if not folder.is_dir():
            return f"{name} is not mounted, {self.rel(folder)}/\n", True
        covered: set[Path] = set()
        for project in self.projects:
            covered.update(project.scoped_files())
        files: list[str] = [rel for rel in list_files(folder) if name != "." or not rel.startswith(mounted)]
        uncovered: set[str] = {rel for rel in files if (folder / rel).resolve() not in covered}
        totals: dict[str, int] = {}
        missing: dict[str, int] = {}
        for rel in files:
            parts: list[str] = rel.split("/")
            for depth in range(len(parts)):
                prefix: str = "/".join(parts[:depth])
                totals[prefix] = totals.get(prefix, 0) + 1
                if rel in uncovered:
                    missing[prefix] = missing.get(prefix, 0) + 1
        out = [f"# The files of {name} that no project covers, {len(uncovered)} of {len(files)}", ""]
        full: set[str] = {prefix for prefix, count in totals.items() if missing.get(prefix, 0) == count}
        for rel in sorted(uncovered):
            parts = rel.split("/")
            prefixes: list[str] = ["/".join(parts[:depth]) for depth in range(len(parts))]
            top: str | None = next((prefix for prefix in prefixes if prefix in full), None)
            line: str = rel if top is None else (top + "/" if top else "./")
            if line not in out:
                out.append(line)
        return "\n".join(out) + "\n", True
