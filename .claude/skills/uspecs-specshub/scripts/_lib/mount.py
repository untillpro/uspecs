"""`uspecs.py mount` and `uspecs.py branch`: the code repositories of a workspace in the profile, and `.repos/` links to them (SpecificationsHub).

The store of a repository is a bare clone per URL, `<data>/<host>/<owner>/<repo>.git`, shared by every hub and every checkout of the machine; its
checkouts are worktrees of it, `<data>/<host>/<owner>/<repo>/<branch>`, the default branch the shared one; `.repos/<name>` of a workspace is a link
to one of them, a junction on Windows, which needs no rights, and a symbolic link elsewhere. A folder that is no link is a clone of its own, which
mounting leaves as it is."""

from __future__ import annotations

import hashlib
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

from .workspace import Repository, Workspace

# The folder of the data of uspecs in the profile, as uspecsui keeps its settings in `~/.config/uspecsui` and its state in `~/.local/state/uspecsui`
DATA_ENV: str = "XDG_DATA_HOME"
# A URL as git writes it: `scheme://[user@]host[:port]/path`, or `[user@]host:path`
SCHEME_URL: re.Pattern[str] = re.compile(r"^[a-z][a-z0-9+.-]*://(?:[^@/]+@)?([^/:]+)(?::\d+)?/(.+)$")
SCP_URL: re.Pattern[str] = re.compile(r"^(?:[^@/]+@)?([^/:]{2,}):(.+)$")


class MountError(Exception):
    """A step of mounting that failed, with what git said."""


@dataclass
class Outcome:
    """What mounting did with one repository, a line of the report."""

    name: str
    text: str
    failed: bool = False


def git(folder: Path, *args: str) -> str:
    """The output of a command of git in a folder; MountError with what git said when it fails."""
    try:
        result: subprocess.CompletedProcess[bytes] = subprocess.run(["git", "-C", str(folder), *args], capture_output=True, check=True)
    except OSError as error:
        raise MountError(f"git does not run: {error}") from error
    except subprocess.CalledProcessError as error:
        stderr: bytes = error.stderr if isinstance(error.stderr, bytes) else b""
        raise MountError(f"git {' '.join(args)}: {stderr.decode('utf-8', 'replace').strip()}") from error
    return result.stdout.decode("utf-8")


def succeeds(folder: Path, *args: str) -> bool:
    """Whether a command of git succeeds in a folder."""
    try:
        git(folder, *args)
        return True
    except MountError:
        return False


def data_dir() -> Path:
    """The folder of the repositories in the profile: `$XDG_DATA_HOME/uspecs/repos` when it is absolute, `~/.local/share/uspecs/repos` otherwise."""
    base: str | None = os.environ.get(DATA_ENV)
    root: Path = Path(base) if base and Path(base).is_absolute() else Path.home() / ".local" / "share"
    return root / "uspecs" / "repos"


def key_of(url: str) -> str:
    """The path of a repository under the data folder, from its URL: `<host>/<owner>/<repo>`; a local path is `local/<folder>-<hash>`, by its
    folder and a hash of its whole path, which keeps the paths short."""
    match: re.Match[str] | None = SCHEME_URL.match(url)
    if match is None and not re.match(r"^[A-Za-z]:[\\/]", url):
        match = SCP_URL.match(url)
    if match is not None:
        host, path = match.group(1), match.group(2)
    else:
        whole: str = Path(url).resolve().as_posix()
        name: str = whole.rstrip("/").rsplit("/", 1)[-1]
        name = name[: -len(".git")] if name.endswith(".git") else name
        return f"local/{name}-{hashlib.sha1(whole.lower().encode('utf-8')).hexdigest()[:8]}"
    parts: list[str] = [part for part in path.strip("/").split("/") if part and part not in (".", "..")]
    if parts and parts[-1].endswith(".git"):
        parts[-1] = parts[-1][: -len(".git")]
    return "/".join([host.lower(), *parts])


def store_of(url: str) -> Path:
    """The bare clone of a repository."""
    return data_dir() / f"{key_of(url)}.git"


def checkout_of(url: str, branch: str) -> Path:
    """The worktree of a branch of a repository; the slashes of the name of the branch are folders."""
    return data_dir() / key_of(url) / branch


def link_target(path: Path) -> Path | None:
    """Where a link points, a junction or a symbolic link; None when the path is no link."""
    try:
        target: str = os.readlink(path)
    except (OSError, ValueError):
        return None
    if target.startswith("\\\\?\\"):
        target = target[4:]
    return Path(target)


def make_link(link: Path, target: Path) -> None:
    """A link to a folder: a junction on Windows, which needs no rights, a symbolic link elsewhere."""
    link.parent.mkdir(parents=True, exist_ok=True)
    if sys.platform == "win32":
        import _winapi

        _winapi.CreateJunction(str(target), str(link))
    else:
        os.symlink(target, link, target_is_directory=True)


def remove_link(link: Path) -> None:
    """Remove a link, never what it points to."""
    if sys.platform == "win32":
        os.rmdir(link)
    else:
        os.unlink(link)


def same(one: Path, other: Path) -> bool:
    return os.path.normcase(os.path.abspath(one)) == os.path.normcase(os.path.abspath(other))


def ensure_store(repository: Repository) -> Path:
    """The bare clone of a repository, cloned when missing, fetched otherwise; its worktrees whose folders are gone pruned."""
    store: Path = store_of(repository.url)
    if not (store / "HEAD").is_file():
        store.parent.mkdir(parents=True, exist_ok=True)
        git(store.parent, "clone", "--bare", "--quiet", repository.url, store.name)
        # A bare clone maps the branches of origin to its own; its worktrees need `origin/<branch>`
        git(store, "config", "remote.origin.fetch", "+refs/heads/*:refs/remotes/origin/*")
    git(store, "fetch", "--quiet", "--prune", "origin")
    git(store, "worktree", "prune")
    return store


def ensure_checkout(repository: Repository, store: Path, branch: str, start: str | None) -> tuple[Path, bool]:
    """The worktree of a branch, made when missing: on the branch where it is, locally or on origin, or a new one from a start; and whether it
    was made."""
    folder: Path = checkout_of(repository.url, branch)
    if (folder / ".git").exists():
        return folder, False
    folder.parent.mkdir(parents=True, exist_ok=True)
    if succeeds(store, "rev-parse", "--verify", "--quiet", f"refs/heads/{branch}"):
        git(store, "worktree", "add", "--quiet", str(folder), branch)
    elif succeeds(store, "rev-parse", "--verify", "--quiet", f"refs/remotes/origin/{branch}"):
        git(store, "worktree", "add", "--quiet", "--track", "-b", branch, str(folder), f"origin/{branch}")
    else:
        git(store, "worktree", "add", "--quiet", "--no-track", "-b", branch, str(folder), start or f"origin/{repository.default_branch}")
    return folder, True


def pull(repository: Repository, checkout: Path) -> str:
    """Move the checkout of the default branch forward to origin, a fast-forward, only when nothing in it is changed."""
    if git(checkout, "status", "--porcelain").strip():
        return "not pulled, as it has changes"
    before: str = git(checkout, "rev-parse", "HEAD").strip()
    try:
        git(checkout, "merge", "--ff-only", "--quiet", f"origin/{repository.default_branch}")
    except MountError:
        return f"not pulled, as {repository.default_branch} is no fast-forward of origin"
    return "pulled" if git(checkout, "rev-parse", "HEAD").strip() != before else "up to date"


def select(workspace: Workspace, names: list[str]) -> tuple[list[Repository], list[str]]:
    """The repositories named, or all of them; and the names that name none."""
    if not names:
        return list(workspace.repositories), []
    known: dict[str, Repository] = {repository.name: repository for repository in workspace.repositories}
    return [known[name] for name in names if name in known], [name for name in names if name not in known]


def mount(workspace: Workspace, names: list[str], update: bool) -> list[Outcome]:
    """Mount the repositories of a workspace: the bare clone, the checkout of the default branch, and the link of `.repos/` to it; with update,
    each checkout of the default branch pulled."""
    chosen, unknown = select(workspace, names)
    outcomes: list[Outcome] = [Outcome(name, "no repository of repos.yml", True) for name in unknown]
    for repository in chosen:
        try:
            store: Path = ensure_store(repository)
            main, made = ensure_checkout(repository, store, repository.default_branch, None)
            parts: list[str] = [f"{repository.default_branch} checked out at {main}" if made else f"{repository.default_branch} at {main}"]
            if update:
                parts.append(pull(repository, main))
            link: Path = workspace.root / workspace.repos / repository.name
            target: Path | None = link_target(link)
            if target is not None:
                parts.append("linked" if same(target, main) else f"linked to {target}, as it was")
            elif link.exists():
                parts.append(f"{workspace.repos}/{repository.name}/ is a folder of its own, left as it is")
            else:
                make_link(link, main)
                parts.append(f"{workspace.repos}/{repository.name} linked to it")
            outcomes.append(Outcome(repository.name, "; ".join(parts)))
        except (MountError, OSError) as error:
            outcomes.append(Outcome(repository.name, str(error), True))
    return outcomes


def branch_repositories(workspace: Workspace, branch: str, names: list[str]) -> list[Outcome]:
    """Give repositories a worktree of a branch, and point their links to it; a folder of `.repos/` that is no link is refused."""
    chosen, unknown = select(workspace, names)
    outcomes: list[Outcome] = [Outcome(name, "no repository of repos.yml", True) for name in unknown]
    for repository in chosen:
        link: Path = workspace.root / workspace.repos / repository.name
        target: Path | None = link_target(link)
        if target is None and link.exists():
            outcomes.append(Outcome(repository.name, f"{workspace.repos}/{repository.name}/ is a folder of its own, not a link; not branched", True))
            continue
        try:
            store: Path = ensure_store(repository)
            folder, made = ensure_checkout(repository, store, branch, None)
            if target is not None:
                remove_link(link)
            make_link(link, folder)
            outcomes.append(Outcome(repository.name, f"{branch} {'checked out at' if made else 'at'} {folder}; {workspace.repos}/{repository.name} linked to it"))
        except (MountError, OSError) as error:
            outcomes.append(Outcome(repository.name, str(error), True))
    return outcomes


def branch_hub(workspace: Workspace, branch: str) -> tuple[Path | None, list[Outcome]]:
    """A worktree of the repository of the hub on a branch, in the profile, from the checkout that it is run in, and its repositories mounted there;
    the root of the hub in it."""
    root: Path = workspace.root
    try:
        top: Path = Path(git(root, "rev-parse", "--show-toplevel").strip())
        url: str = git(top, "remote", "get-url", "origin").strip() if succeeds(top, "remote", "get-url", "origin") else top.as_posix()
        folder: Path = checkout_of(url, branch)
        made: bool = False
        if not (folder / ".git").exists():
            folder.parent.mkdir(parents=True, exist_ok=True)
            remote: bool = succeeds(top, "remote", "get-url", "origin")
            if remote:
                git(top, "fetch", "--quiet", "origin")
            if succeeds(top, "rev-parse", "--verify", "--quiet", f"refs/heads/{branch}"):
                git(top, "worktree", "add", "--quiet", str(folder), branch)
            elif remote and succeeds(top, "rev-parse", "--verify", "--quiet", f"refs/remotes/origin/{branch}"):
                git(top, "worktree", "add", "--quiet", "--track", "-b", branch, str(folder), f"origin/{branch}")
            else:
                head: str = git(top, "symbolic-ref", "--quiet", "--short", "refs/remotes/origin/HEAD").strip() if remote and succeeds(top, "symbolic-ref", "--quiet", "refs/remotes/origin/HEAD") else "HEAD"
                git(top, "worktree", "add", "--quiet", "--no-track", "-b", branch, str(folder), head)
            made = True
    except (MountError, OSError) as error:
        return None, [Outcome(".", str(error), True)]
    hub: Path = folder / Path(os.path.relpath(root, top))
    outcomes: list[Outcome] = [Outcome(".", f"{branch} {'checked out at' if made else 'at'} {folder}")]
    other = Workspace(hub)
    other.load()
    outcomes += mount(other, [], False)
    return hub, outcomes


def checkout_state(workspace: Workspace, repository: Repository) -> str:
    """How a repository is mounted: `link`, to the checkout of its default branch, `branch <name>`, `clone`, a folder of its own, or `not mounted`."""
    link: Path = workspace.root / workspace.repos / repository.name
    target: Path | None = link_target(link)
    if target is None:
        return "clone" if link.is_dir() else "not mounted"
    if same(target, checkout_of(repository.url, repository.default_branch)):
        return "link"
    try:
        current: str = git(link, "branch", "--show-current").strip()
    except MountError:
        return "link, broken"
    return f"branch {current}" if current else "link"
