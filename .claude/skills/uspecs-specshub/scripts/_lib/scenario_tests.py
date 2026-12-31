"""The tests of the Scenarios that a branch newly implements, Scenario-BR-9: a part of `uspecs.py check-code <hub>`, before the checks of the projects.
A Scenario is newly implemented when it has a flag now, committed or not, and had none where the branch left the default branch."""

from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path

from .check_code import BASE_ENV, changed_files, default_base, git
from .stale import Written, scenarios_of
from .workspace import Workspace

FEATURE: str = ".feature"
# What states that a test of a Scenario follows, before its name, so that a mention of it in the code is no test
MARK: str = "test:"
# The product of a `.feature` file by its path, in a commit too, where the product may have been in another folder: the folder that holds its
# `verification/`, or the `contexts/` of it; the file may be in a folder of `verification/`
PRODUCT_OF: re.Pattern[str] = re.compile(r"(?:^|/)([^/]+)/(?:contexts/[^/]+/)?verification/(?:[^/]+/)*[^/]+$")


class SearchError(Exception):
    """A folder that git could not search."""


def newly_flagged(workspace: Workspace, base: str | None) -> dict[str, tuple[Path, Written]] | str:
    """The Scenarios of the hub that have a flag now and had none at the merge base, each by its name, `<product>:SC-<n>`, with its file,
    in the order of the files; matched by product and ID, so that one whose file was moved is not new. Or, when the hub cannot be compared, why."""
    toplevel: str | None = git(workspace.root, "rev-parse", "--show-toplevel")
    if toplevel is None:
        return "it is in no repository of git"
    top: Path = Path(toplevel.strip()).resolve()
    reference: str | None = base or default_base(top, workspace)
    if reference is None:
        return "it has no default branch"
    files: list[Path] | None = changed_files(top, reference)
    commit: str | None = git(top, "merge-base", reference, "HEAD")
    if files is None or commit is None:
        return f"`{reference}` is no reference of git there, or git could not compare with it"
    products: list[Path] = [product.resolve() for product in workspace.products]
    before: set[str] = set()
    now: dict[str, tuple[Path, Written]] = {}
    # A flag can only be new in a file that changed, and a file moved is among them at both its paths
    for file in files:
        if file.suffix != FEATURE:
            continue
        rel: str = file.relative_to(top).as_posix()
        product: Path | None = next((product for product in products if product in file.parents), None)
        # A file still there is of the product that holds it, and of none when that is of another hub in the repository, which may have a product
        # of the same name; the product of one that is gone, moved or deleted, is only in its path
        held: re.Match[str] | None = None if file.is_file() else PRODUCT_OF.search(rel)
        owner: str | None = product.name if product is not None else held.group(1) if held is not None else None
        if owner is not None and (old := git(top, "show", f"{commit.strip()}:{rel}")) is not None:
            before |= {f"{owner}:{key}" for key, written in scenarios_of(old).items() if written.flag is not None}
        if product is not None and file.is_file():
            for key, written in scenarios_of(file.read_text(encoding="utf-8")).items():
                if written.flag is not None:
                    now[f"{product.name}:{key}"] = (file, written)
    return {name: found for name, found in now.items() if name not in before}


def specifications(workspace: Workspace) -> list[Path]:
    """What of the hub is a specification, where the name of a Scenario is no test, and the folder of its repositories, each searched on its own."""
    paths: list[Path] = [*workspace.products, *(project.folder for project in workspace.projects), *(deliverable.file for deliverable in workspace.deliverables)]
    if workspace.library is not None:
        paths.append(workspace.library.folder)
    return [*(path.resolve() for path in paths), workspace.root.resolve() / workspace.repos]


def repository_of(folder: Path) -> Path | None:
    """The repository of git that a folder is in, or None."""
    toplevel: str | None = git(folder, "rev-parse", "--show-toplevel")
    return Path(toplevel.strip()).resolve() if toplevel else None


def places(workspace: Workspace) -> tuple[list[Path], list[str]]:
    """The folders with the code of the hub: the hub itself, its repositories, and the code of its projects that a search of those does not reach,
    outside them, or in a repository of its own within one, which `git grep` leaves out; and the repositories, or the code of the projects, that
    are not there."""
    folders: list[Path] = [workspace.root.resolve()]
    missing: list[str] = []
    mounted: list[Path] = []
    for repository in workspace.repositories:
        folder: Path = workspace.root / workspace.repos / repository.name
        mounted.append(folder)
        if folder.is_dir():
            folders.append(folder.resolve())
        else:
            missing.append(repository.name)
    for project in workspace.projects:
        root: Path | None = project.root
        if root is None:
            continue
        if not root.is_dir():
            # Of a repository that is not there, that is said already
            if not any(root == folder or folder in root.parents for folder in mounted):
                missing.append(project.root_rel or project.id)
            continue
        code: Path = root.resolve()
        repository_of_code: Path | None = repository_of(code)
        if not any((code == folder or folder in code.parents) and repository_of(folder) == repository_of_code for folder in folders):
            folders.append(code)
    return folders, missing


def named_in(folder: Path, names: list[str], excluded: list[Path]) -> set[str]:
    """The names of Scenarios, of those given, that a file of a folder marks as tested, `test:<product>:SC-<n>`, tracked by git or not, but ignored,
    and but Markdown and what is excluded; each whole, so that `test:shop:SC-4` is not found in `test:shop:SC-41`."""
    inside: list[str] = [path.relative_to(folder).as_posix() for path in excluded if folder in path.parents]
    tracked: bool = git(folder, "rev-parse", "--show-toplevel") is not None
    command: list[str] = ["git", "-C", str(folder), "grep", "--no-color", "--untracked" if tracked else "--no-index", "-I", "-h", "-F"]
    command += [part for name in names for part in ("-e", MARK + name)]
    command += ["--", ".", ":(exclude,icase)*.md", *(f":(exclude,literal){path}" for path in inside)]
    try:
        result: subprocess.CompletedProcess[bytes] = subprocess.run(command, capture_output=True, check=False)
    except OSError as problem:
        raise SearchError(str(problem)) from problem
    # 1 is that nothing was found
    if result.returncode not in (0, 1):
        raise SearchError(result.stderr.decode("utf-8", "replace").strip())
    text: str = result.stdout.decode("utf-8", "replace")
    return {name for name in names if re.search(rf"(?<![\w-]){re.escape(MARK + name)}(?!\w)", text) is not None}


def check_scenario_tests(workspace: Workspace, base: str | None) -> int:
    """Report each Scenario newly implemented that no test names, but one tagged `@manual`; 0 when there is none, 1 when there is, and 2 when the
    hub cannot be compared with its default branch, or a folder cannot be searched."""
    new: dict[str, tuple[Path, Written]] | str = newly_flagged(workspace, base or os.environ.get(BASE_ENV) or None)
    if isinstance(new, str):
        print(f"error: the hub: no base for the Scenarios newly implemented, as {new}; name one by --base or {BASE_ENV}", file=sys.stderr)
        return 2
    wanted: list[str] = [name for name, (_, written) in new.items() if not written.manual]
    # Said when there is none too, so that a run before the flags are set is not taken for a pass
    names: str = ", ".join(name if name in wanted else f"{name} (manual)" for name in new)
    print(f"{len(new)} Scenario(s) newly implemented" + (f": {names}" if names else ", no test looked for"), flush=True)
    folders, missing = places(workspace)
    excluded: list[Path] = specifications(workspace)
    left: list[str] = wanted
    for folder in folders:
        if not left:
            break
        try:
            found: set[str] = named_in(folder, left, excluded)
        except SearchError as problem:
            print(f"error: {workspace.rel(folder)}: git could not search it for the tests of the Scenarios: {problem}", file=sys.stderr)
            return 2
        left = [name for name in left if name not in found]
    for name in left:
        file, written = new[name]
        searched: str = f"`{MARK}{name}` was not found; not searched, as not there: {', '.join(missing)}" if missing else f"no test names it, `{MARK}{name}`"
        workspace.error(file, written.line, "Scenario-BR-9", f"{name} is newly implemented, and {searched}")
    return 1 if left else 0
