"""`uspecs.py check-code <hub>`: the checks of the projects that the changes touch, ProjectSpecification-BR-5."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

from .project import Project
from .workspace import Repository, Workspace

# The base of the diff, a reference of git, in place of the default branch of each repository
BASE_ENV: str = "USPECS_BASE"


def git(folder: Path, *args: str) -> str | None:
    """The output of a command of git in a folder, or None when it fails."""
    try:
        result: subprocess.CompletedProcess[bytes] = subprocess.run(["git", "-C", str(folder), *args], capture_output=True, check=True)
    except (OSError, subprocess.CalledProcessError):
        return None
    return result.stdout.decode("utf-8")


def default_base(top: Path, workspace: Workspace) -> str | None:
    """The default branch of a repository: from `repos.yml` for a mounted one, from `origin/HEAD` for the repository of the hub; its remote
    branch when there is one."""
    branch: str | None = None
    # A mounted repository, a link of `.repos/` to a checkout in the profile, or a folder of its own; its default branch from `repos.yml`
    mounted: Repository | None = next((repository for repository in workspace.repositories if (workspace.root / workspace.repos / repository.name).resolve() == top), None)
    if mounted is not None:
        branch = mounted.default_branch
    else:
        head: str | None = git(top, "symbolic-ref", "--short", "refs/remotes/origin/HEAD")
        if head:
            return head.strip()
        branch = next((name for name in ("main", "master") if git(top, "rev-parse", "--verify", "--quiet", name) is not None), None)
    if branch is None:
        return None
    remote: str = f"origin/{branch}"
    return remote if git(top, "rev-parse", "--verify", "--quiet", remote) is not None else branch


def changed_files(top: Path, base: str) -> list[Path] | None:
    """The files of a repository changed since its merge base with a reference, committed or not, and those git does not track but does not
    ignore, a file moved at its old path too, as it leaves a project there; None when the reference is unknown, or git fails."""
    merge_base: str | None = git(top, "merge-base", base, "HEAD")
    if merge_base is None:
        return None
    diff: str | None = git(top, "diff", "--no-renames", "--name-only", "-z", merge_base.strip())
    others: str | None = git(top, "ls-files", "--others", "--exclude-standard", "-z")
    if diff is None or others is None:
        return None
    names: set[str] = {name for name in (diff + others).split("\0") if name}
    return sorted((top / name).resolve() for name in names)


def touched(workspace: Workspace, base: str | None) -> tuple[dict[str, list[str]], list[str]]:
    """The files changed in each project, by its ID, as paths from its root; and the problems of the repositories, e.g. an unknown base."""
    tops: dict[Path, list[Project]] = {}
    for project in workspace.projects:
        root: Path | None = project.root
        if root is None or not root.is_dir():
            continue
        toplevel: str | None = git(root, "rev-parse", "--show-toplevel")
        if toplevel:
            tops.setdefault(Path(toplevel.strip()).resolve(), []).append(project)
    result: dict[str, list[str]] = {}
    problems: list[str] = []
    for top, projects in tops.items():
        reference: str | None = base or default_base(top, workspace)
        files: list[Path] | None = changed_files(top, reference) if reference else None
        if files is None:
            why: str = f"`{reference}` is no reference of git there, or git could not compare with it" if reference else "it has no default branch"
            problems.append(f"{workspace.rel(top) or '.'}: no base for the diff, as {why}; name one by --base or {BASE_ENV}")
            continue
        for project in projects:
            root = (project.root or workspace.root).resolve()
            for file in files:
                if root in file.parents:
                    rel: str = file.relative_to(root).as_posix()
                    if project.scope.holds(rel):
                        result.setdefault(project.id, []).append(rel)
    return result, problems


def run_checks(workspace: Workspace, names: list[str], base: str | None) -> int:
    """Run the checks of the projects named, all of them; or, with no name, of the projects that the changes touch, those that the files changed
    trigger; in the order of the projects and of their checks, from the root of each, stopping at the first that fails."""
    by_id: dict[str, Project] = {project.id: project for project in workspace.projects}
    if unknown := [name for name in names if name not in by_id]:
        print(f"error: no project {', '.join(unknown)}; the projects: {', '.join(by_id)}", file=sys.stderr)
        return 2
    plan: list[tuple[Project, list[str] | None]] = []
    if names:
        plan = [(by_id[name], None) for name in names]
    else:
        changes, problems = touched(workspace, base or os.environ.get(BASE_ENV) or None)
        for problem in problems:
            print(f"error: {problem}", file=sys.stderr)
        if problems:
            return 2
        plan = [(project, changes[project.id]) for project in workspace.projects if project.id in changes]
    runs: list[tuple[Project, list[str]]] = []
    for project, changed in plan:
        commands: list[str] = [check.command for check in project.checks if changed is None or check.triggered(changed)]
        print(f"project {project.id}: " + (f"{len(changed)} file(s) changed, " if changed is not None else "") + f"{len(commands)} of {len(project.checks)} check(s)")
        if commands:
            runs.append((project, commands))
    for project, _ in runs:
        if project.root is None or not project.root.is_dir():
            workspace.error(project.file, project.root_line, "ProjectSpecification-BR-5", f"the code of {project.id} is not there, `{project.root_rel}`, and its checks cannot run")
        for tool in project.tools:
            if tool.command and shutil.which(tool.command) is None:
                workspace.error(project.file, tool.line, "ProjectSpecification-BR-5", f"{tool.name} is not installed: no `{tool.command}` on the PATH")
    if workspace.errors:
        return 1
    count: int = 0
    for project, commands in runs:
        for command in commands:
            print(f"run: {project.id}: {command}", flush=True)
            sys.stderr.flush()
            code: int = subprocess.run(command, shell=True, cwd=project.root).returncode
            count += 1
            if code != 0:
                line: int = next(check.line for check in project.checks if check.command == command)
                workspace.error(project.file, line, "ProjectSpecification-BR-5", f"`{command}` failed, exit code {code}; fix what it reports, then run uspecs.py check-code again")
                return 1
    print(f"{count} check(s) passed" if count else "no check to run")
    return 0
