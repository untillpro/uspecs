"""The migration that the checker runs before it loads a specification: the index of each folder renamed to the name of the index of the hub, `_index.md`
unless `index:` of `.uspecs/specshub.yml` names `README.md` (BR-11), with the links that name them, and the version raised from 0.20."""

from __future__ import annotations

import os
import re
import subprocess
from pathlib import Path

from .format import INDEX_NAMES, index_name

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
    """Rename the index of each folder under the folders, hidden ones aside, named as the hub does not name it, to the name it does; the renamed
    files, old to new."""
    target: str = index_name()
    others: list[str] = [name for name in INDEX_NAMES if name != target]
    renamed: dict[Path, Path] = {}
    for top in folders:
        if not top.is_dir():
            continue
        for current, dirs, files in os.walk(top):
            dirs[:] = sorted(name for name in dirs if not name.startswith("."))
            folder: Path = Path(current)
            source: str | None = next((name for name in others if name in files), None)
            if source is None or target in files:
                continue
            old: Path = folder / source
            new: Path = folder / target
            if tracked(old):
                subprocess.run(["git", "-C", str(folder), "mv", source, target], capture_output=True, check=True)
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
                if re.match(r"[a-z][a-z0-9+.-]*:", file):
                    return match.group(0)
                new_file: Path | None = renamed.get((path.parent / file).resolve())
                if new_file is None:
                    return match.group(0)
                return match.group(1) + file[: -len(Path(file).name)] + new_file.name + (f"#{anchor}" if anchor else "")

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
    links: int = rewrite_links(root, skip, renamed) if renamed else 0
    # The frontmatter of the root index of a product names the version, wherever under the folders the product is
    indexes: list[Path] = [Path(current) / index_name() for top in folders if top.is_dir() for current, _, files in os.walk(top) if index_name() in files and "/." not in Path(current).as_posix()]
    versions: int = raise_version([*([config] if config else []), *indexes], version)
    return len(renamed), links, versions
