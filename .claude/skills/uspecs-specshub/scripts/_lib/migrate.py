"""The migration that `--fix` runs before it loads a specification: the `README.md` of each folder renamed to `_index.md`, as 0.21 has it (BR-11), with the
links that name them, and the version raised from 0.20."""

from __future__ import annotations

import os
import re
import subprocess
from pathlib import Path

from .format import INDEX, LEGACY_INDEX

# A link of Markdown, inline, `[label](target)`, or a definition, `[label]: target`
LINK_TARGET: re.Pattern[str] = re.compile(r"(\]\(|\]: )([^)\s]+)")
# The version that the migration raises, and the line that names it, in `.uspecs/specshub.yml` and in the frontmatter of a product
FROM_VERSION: str = "0.20"
VERSION_LINE: re.Pattern[str] = re.compile(r'^(specshub:\s*)"?0\.20"?\s*$', re.MULTILINE)


def tracked(path: Path) -> bool:
    """Whether git tracks a file, so that it is renamed by `git mv`."""
    try:
        subprocess.run(["git", "-C", str(path.parent), "ls-files", "--error-unmatch", path.name], capture_output=True, check=True)
        return True
    except (OSError, subprocess.CalledProcessError):
        return False


def rename_indexes(folders: list[Path]) -> dict[Path, Path]:
    """Rename the `README.md` of each folder under the folders, hidden ones aside, to `_index.md`; the renamed files, old to new."""
    renamed: dict[Path, Path] = {}
    for top in folders:
        if not top.is_dir():
            continue
        for current, dirs, files in os.walk(top):
            dirs[:] = sorted(name for name in dirs if not name.startswith("."))
            folder: Path = Path(current)
            if LEGACY_INDEX not in files or INDEX in files:
                continue
            old: Path = folder / LEGACY_INDEX
            new: Path = folder / INDEX
            if tracked(old):
                subprocess.run(["git", "-C", str(folder), "mv", LEGACY_INDEX, INDEX], capture_output=True, check=True)
            else:
                old.rename(new)
            renamed[old.resolve()] = new.resolve()
    return renamed


def rewrite_links(root: Path, skip: set[Path], renamed: dict[Path, Path]) -> int:
    """Rewrite the links of the Markdown files under a root, but those of the folders skipped, that name a renamed file; the number of files changed."""
    changed: int = 0
    for current, dirs, files in os.walk(root):
        dirs[:] = [name for name in dirs if not name.startswith(".") and (Path(current) / name).resolve() not in skip]
        for name in files:
            if not name.endswith(".md"):
                continue
            path: Path = Path(current) / name

            def replace(match: re.Match[str]) -> str:
                target: str = match.group(2)
                file, _, anchor = target.partition("#")
                if not file.endswith(LEGACY_INDEX) or re.match(r"[a-z][a-z0-9+.-]*:", file):
                    return match.group(0)
                if (path.parent / file).resolve() not in renamed:
                    return match.group(0)
                return match.group(1) + file[: -len(LEGACY_INDEX)] + INDEX + (f"#{anchor}" if anchor else "")

            text: str = path.read_text(encoding="utf-8")
            new: str = LINK_TARGET.sub(replace, text)
            if new != text:
                path.write_text(new, encoding="utf-8", newline="\n")
                changed += 1
    return changed


def raise_version(files: list[Path], version: str) -> int:
    """Raise `specshub: "0.20"` to the version of the skill in the files that name it; the number of files changed."""
    changed: int = 0
    for path in files:
        if not path.is_file():
            continue
        text: str = path.read_text(encoding="utf-8")
        new: str = VERSION_LINE.sub(lambda match: f'{match.group(1)}"{version}"', text, count=1)
        if new != text:
            path.write_text(new, encoding="utf-8", newline="\n")
            changed += 1
    return changed


def migrate(root: Path, folders: list[Path], skip: set[Path], config: Path | None, version: str) -> tuple[int, int, int]:
    """Rename the indexes of the folders of the specifications, rewrite the links under the root that name them, and raise the version in the
    indexes renamed and in `specshub.yml`; how many indexes, files of links, and versions it changed."""
    renamed: dict[Path, Path] = rename_indexes(folders)
    if not renamed:
        return 0, 0, 0
    links: int = rewrite_links(root, skip, renamed)
    versions: int = raise_version([*([config] if config else []), *renamed.values()], version)
    return len(renamed), links, versions
