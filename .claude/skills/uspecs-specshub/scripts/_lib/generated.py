"""The files that the checker writes in full, marked as generated in `.gitattributes` of their repository (BR-31), so that a review shows what
people wrote: git asked by `git check-attr`, which reads every `.gitattributes`, and the exact path of each file not marked added to the one at the
root of the repository by `uspecs.py fix`; outside git, or with no git, nothing is checked."""

from __future__ import annotations

import subprocess
from pathlib import Path

ATTRIBUTE: str = "linguist-generated"
GITATTRIBUTES: str = ".gitattributes"
MARK: str = f"{ATTRIBUTE}=true"


def repository_of(folder: Path) -> Path | None:
    """The root of the git repository that holds a folder, or None outside git or with no git."""
    try:
        done: subprocess.CompletedProcess[str] = subprocess.run(
            ["git", "-C", str(folder), "rev-parse", "--show-toplevel"], capture_output=True, text=True, encoding="utf-8", check=False
        )
    except OSError:
        return None
    if done.returncode != 0 or not done.stdout.strip():
        return None
    return Path(done.stdout.strip()).resolve()


def relative(path: Path, root: Path) -> str | None:
    """The path of a file from the root of its repository, with `/`, or None when the repository does not hold it."""
    try:
        return path.resolve().relative_to(root).as_posix()
    except ValueError:
        return None


def unmarked(paths: list[Path], folder: Path) -> list[Path]:
    """The files among `paths` that the repository of `folder` holds and does not mark as generated, by any `.gitattributes`."""
    root: Path | None = repository_of(folder)
    if root is None:
        return []
    names: dict[str, Path] = {}
    for path in paths:
        name: str | None = relative(path, root)
        if name is not None:
            names[name] = path
    if not names:
        return []
    try:
        done: subprocess.CompletedProcess[str] = subprocess.run(
            ["git", "-C", str(root), "check-attr", "-z", "--stdin", ATTRIBUTE],
            input="\0".join(names) + "\0", capture_output=True, text=True, encoding="utf-8", check=False,
        )
    except OSError:
        return []
    if done.returncode != 0:
        return []
    fields: list[str] = done.stdout.split("\0")
    marked: set[str] = {fields[i] for i in range(0, len(fields) - 2, 3) if fields[i + 2] in ("set", "true")}
    return [path for name, path in names.items() if name not in marked]


def pattern(name: str) -> str:
    """The pattern of `.gitattributes` that matches one file of the repository and no other: anchored at its root, quoted where it has a space."""
    anchored: str = "/" + name
    if any(char in anchored for char in ' "\\'):
        return '"' + anchored.replace("\\", "\\\\").replace('"', '\\"') + '"'
    return anchored


def mark(paths: list[Path], folder: Path, under: Path) -> int:
    """Add the exact path of each file of `paths` not marked as generated to `.gitattributes` at the root of the repository of `folder`, and remove
    the lines that this adds for files under `under` that are gone; return how many lines changed."""
    root: Path | None = repository_of(folder)
    if root is None:
        return 0
    file: Path = root / GITATTRIBUTES
    text: str = ""
    if file.is_file():
        with file.open(encoding="utf-8", newline="") as handle:
            text = handle.read()
    newline: str = "\r\n" if "\r\n" in text else "\n"
    lines: list[str] = text.splitlines()
    prefix: str | None = relative(under, root)
    kept: list[str] = []
    removed: int = 0
    for line in lines:
        target: str = line[: -len(MARK)].strip().strip('"') if line.endswith(" " + MARK) else ""
        if target.startswith("/") and prefix is not None and (target[1:] + "/").startswith(prefix.rstrip("/") + "/") and not (root / target[1:]).exists():
            removed += 1
            continue
        kept.append(line)
    added: list[str] = []
    for path in unmarked(paths, folder):
        name: str | None = relative(path, root)
        if name is not None:
            added.append(f"{pattern(name)} {MARK}")
    if not added and not removed:
        return 0
    body: str = newline.join(kept + added)
    file.write_text(body + newline if body else "", encoding="utf-8", newline="")
    return len(added) + removed
