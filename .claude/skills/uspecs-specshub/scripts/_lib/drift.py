"""`uspecs.py drift <hub>`: the parts of each project whose code changed since `read_at`, the commit its specification was read at, so that
they are read again; transitional, until every change of a project goes through its specification first."""

from __future__ import annotations

import re
from pathlib import Path

from .project import GLOB_CHARS, Project, pattern_regex
from .check_code import git
from .workspace import Workspace


def name_of(project: Project, file: Path) -> str:
    """A file of a project by its path from the folder of the project, e.g. `subsystems/payments.md`, both resolved, as its files are."""
    try:
        return file.resolve().relative_to(project.folder.resolve()).as_posix()
    except ValueError:
        return file.name


def parts_of(project: Project) -> tuple[list[tuple[str, list[str]]], list[tuple[str, list[str]]]]:
    """The parts of a project that drift names, each with its paths from the root: each component of each of its files, and each subsystem
    with no file of its own, a part of another file named by that file, e.g. `subsystems/payments.md: Refunds`; then each subsystem with a
    file of its own, by that file, for what its paths hold and none of its parts names."""
    parts: list[tuple[str, list[str]]] = []
    linked: list[tuple[str, list[str]]] = []
    for part in project.parts:
        prefix: str = "" if part is project.main else name_of(project, part.file) + ": "
        parts += [(prefix + entry.name, list(entry.paths)) for entry in part.components]
        parts += [(prefix + entry.name, list(entry.paths)) for entry in part.subsystems if entry.link is None]
        linked += [(name_of(project, part.file.parent / entry.link.split("#")[0]), list(entry.paths)) for entry in part.subsystems if entry.link is not None]
    return parts, linked


def matches(rel: str, paths: list[str]) -> bool:
    """Whether a file, by its path from the root, is under one of the paths, a file, a folder, or a pattern, which a leading `/` anchors at
    the root, as in the scope."""
    folders: list[str] = ["/".join(rel.split("/")[: count + 1]) for count in range(rel.count("/") + 1)]
    for path in paths:
        clean: str = path.strip().removeprefix("./").rstrip("/")
        if GLOB_CHARS.search(clean):
            pattern: re.Pattern[str] = pattern_regex(clean)[0]
            if any(pattern.fullmatch(prefix) for prefix in folders):
                return True
        else:
            plain: str = clean.lstrip("/")
            if plain and (rel == plain or rel.startswith(plain + "/")):
                return True
    return False


def project_drift(project: Project) -> tuple[list[str], int, bool]:
    """The lines of a project, the number of its parts to read again, and whether its drift could not be found, as its code or its commit is
    not there."""
    read_at: str | None = project.read_at
    root: Path | None = project.root
    if read_at is None:
        return [f"{project.id}: not read at a commit, no `- read_at:`"], 0, False
    if project.root_rel is None:
        return [f"{project.id}, read at {read_at}: no valid `- root:`, see the errors of `uspecs.py check`"], 0, True
    if root is None or not root.is_dir():
        return [f"{project.id}, read at {read_at}: its root is not mounted, `{project.root_rel}`; `uspecs.py mount <hub>`"], 0, True
    if git(root, "rev-parse", "--show-toplevel") is None:
        return [f"{project.id}, read at {read_at}: its root is in no repository of git, or git is not there, `{project.root_rel}`"], 0, True
    if git(root, "rev-parse", "--verify", "--quiet", f"{read_at}^{{commit}}") is None:
        return [f"{project.id}, read at {read_at}: no such commit in its repository, or more than one with these digits; fetch it, or give more digits"], 0, True
    if git(root, "merge-base", "--is-ancestor", read_at, "HEAD") is None:
        return [f"{project.id}, read at {read_at}: not an ancestor of HEAD, e.g. after a rebase, or on another branch; read it again, and set `read_at` to a commit of HEAD"], 0, True
    head: str = (git(root, "rev-parse", "--short", "HEAD") or "?").strip()
    # The files changed by the commits since, both paths of a rename, from the root of the project, which `--relative` keeps to its root;
    # changes not committed are not counted, as `read_at` is a commit
    diff: str = git(root, "diff", "--name-only", "--no-renames", "--relative", "-z", read_at, "HEAD") or ""
    changed: list[str] = [name for name in diff.split("\0") if name and project.scope.holds(name)]
    lines: list[str] = []
    matched: set[str] = set()
    parts, linked = parts_of(project)
    count: int = 0
    # The parts first, a file in each whose paths name it; then the subsystems with a file of their own, for the files under their paths that
    # no part names
    for index, (name, paths) in enumerate([*parts, *linked]):
        hits: list[str] = [rel for rel in changed if (index < len(parts) or rel not in matched) and matches(rel, paths)]
        matched.update(hits)
        if hits:
            count += 1
            lines.append(f"  {name}: {', '.join(paths)}, {len(hits)} file{'' if len(hits) == 1 else 's'} changed")
    # The files that no part names, at the root or in a folder new to it, which the project file itself may have to name
    if rest := [rel for rel in changed if rel not in matched]:
        lines.append(f"  {project.file.name}, in no part: {', '.join(rest[:5])}{', ...' if len(rest) > 5 else ''}, {len(rest)} file{'' if len(rest) == 1 else 's'} changed")
    if not lines:
        return [f"{project.id}, read at {read_at}, now {head}: no change"], 0, False
    return [f"{project.id}, read at {read_at}, now {head}:", *lines], count + (1 if rest else 0), False


def drift(workspace: Workspace, names: list[str]) -> tuple[list[str], list[str], bool]:
    """The lines of `uspecs.py drift`, for the projects named or every one; the names that are no project of the hub; and whether the drift of
    a project could not be found."""
    projects: list[Project] = [project for project in workspace.projects if not names or project.id in names]
    unknown: list[str] = [name for name in names if name not in {project.id for project in workspace.projects}]
    lines: list[str] = []
    total: int = 0
    failed: bool = False
    for project in projects:
        found, count, missing = project_drift(project)
        lines += found
        total += count
        failed = failed or missing
    lines.append(f"{len(projects)} project{'' if len(projects) == 1 else 's'}, {total} part{'' if total == 1 else 's'} to read again")
    return lines, unknown, failed
