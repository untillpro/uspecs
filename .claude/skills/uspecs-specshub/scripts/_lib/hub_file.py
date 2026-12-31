"""What `.specshub/hub.yml` says of a folder, read without loading the hub: where the hub is, its Library, the name of its indexes, its version, and
which folders are its products."""

from __future__ import annotations

import os
import re
from dataclasses import dataclass
from typing import TypeAlias
from pathlib import Path

from .format import INDEX_NAMES, ROOT_ENTRIES, index_name
from .md import parse_doc
from .project import KEBAB

# The folder that marks the root of a hub, and its files
HUB_FOLDER: str = ".specshub"
HUB_YML: str = "hub.yml"
# The folder of a hub and its first file before 0.24, which the checker and uspecsui read until `uspecs.py fix` moves them, and never write
OLD_HUB_FOLDER: str = ".uspecs"
OLD_HUB_YML: str = "specshub.yml"
DEFAULT_REPOS: str = ".repos"
# The folders that a product has right under it, its collections, its design, and its own rules
PRODUCT_FOLDERS: frozenset[str] = frozenset(name for name in ROOT_ENTRIES if not name.endswith(".md"))
# The field of the index of a product that the index of a folder of products has not
PURPOSE: re.Pattern[str] = re.compile(r"^- purpose:", re.MULTILINE)
# The first version whose `hub.yml` alone names the version of the format, and no product of the hub
HUB_ALONE: str = "0.38"
VERSION: re.Pattern[str] = re.compile(r"\d+\.\d+")
# The first version that `uspecs.py fix` raises; a specification of an older one is migrated by hand
FIRST_RAISED: str = "0.20"

YamlValue: TypeAlias = str | list[str | dict[str, str]]


class YamlError(Exception):
    def __init__(self, line: int, message: str) -> None:
        super().__init__(message)
        self.line: int = line


def scalar(text: str) -> str:
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        return text[1:-1]
    return re.sub(r"\s+#.*$", "", text)


def parse_yaml(text: str) -> dict[str, tuple[YamlValue, int]]:
    """The keys of a YAML file in the subset that `.specshub/` uses, with their lines: a scalar, a list `[a, b]`, or a block list of scalars or of
    mappings of scalars."""
    result: dict[str, tuple[YamlValue, int]] = {}
    current: list[str | dict[str, str]] | None = None
    entry: dict[str, str] | None = None
    for number, raw in enumerate(text.splitlines(), 1):
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        indent: int = len(raw) - len(raw.lstrip())
        line: str = raw.strip()
        if indent == 0:
            match = re.fullmatch(r"([A-Za-z_][\w-]*):(?:\s+(.*))?", line)
            if match is None:
                raise YamlError(number, f"`key: value` expected: {line}")
            key: str = match.group(1)
            if key in result:
                raise YamlError(number, f"`{key}` twice")
            value: str = scalar(match.group(2) or "")
            entry = None
            if not value:
                current = []
                result[key] = (current, number)
            elif value.startswith("["):
                if not value.endswith("]"):
                    raise YamlError(number, f"a list on one line ends with `]`: {line}")
                inner: str = value[1:-1].strip()
                result[key] = ([scalar(part) for part in inner.split(",")] if inner else [], number)
                current = None
            else:
                result[key] = (value, number)
                current = None
            continue
        if current is None:
            raise YamlError(number, f"an indented line under a key with a value: {line}")
        if line.startswith("- ") or line == "-":
            item: str = line[1:].strip()
            if pair := re.fullmatch(r"([A-Za-z_][\w-]*):(?:\s+(.*))?", item):
                entry = {pair.group(1): scalar(pair.group(2) or "")}
                current.append(entry)
            else:
                entry = None
                current.append(scalar(item))
        elif (pair := re.fullmatch(r"([A-Za-z_][\w-]*):(?:\s+(.*))?", line)) and entry is not None:
            if pair.group(1) in entry:
                raise YamlError(number, f"`{pair.group(1)}` twice")
            entry[pair.group(1)] = scalar(pair.group(2) or "")
        else:
            raise YamlError(number, f"a line of a list starts with `- `: {line}")
    return result


def config_of(root: Path) -> Path | None:
    """The first file of the hub whose root is a folder, `.specshub/hub.yml`, or `.uspecs/specshub.yml` of a hub before 0.24 that is not migrated
    yet; None when the folder is the root of no hub."""
    for config in (root / HUB_FOLDER / HUB_YML, root / OLD_HUB_FOLDER / OLD_HUB_YML):
        if config.is_file():
            return config
    return None


def library_of(folder: Path) -> Path | None:
    """The folder of the Library of the hub that holds a folder, from `library:` of its `hub.yml`; None when it has none."""
    for root in [folder, *folder.parents]:
        config: Path | None = config_of(root)
        if config is None:
            continue
        try:
            value: tuple[YamlValue, int] | None = parse_yaml(config.read_text(encoding="utf-8")).get("library")
        except YamlError:
            return None
        if value is None or not isinstance(value[0], str) or not value[0]:
            return None
        return root / value[0].strip("/")
    return None


def index_of(folder: Path) -> str | None:
    """The name of the index of every folder of the hub that holds a folder, from `index:` of its `hub.yml`; None when it names none, or
    none of `_index.md` and `README.md`, which `Workspace.load` reports."""
    for root in [folder, *folder.parents]:
        config: Path | None = config_of(root)
        if config is None:
            continue
        try:
            value: tuple[YamlValue, int] | None = parse_yaml(config.read_text(encoding="utf-8")).get("index")
        except YamlError:
            return None
        return value[0] if value is not None and isinstance(value[0], str) and value[0] in INDEX_NAMES else None
    return None


def hub_of(folder: Path) -> tuple[Path, str] | None:
    """The root of the hub that holds a folder, the folder or the nearest above it with `.specshub/hub.yml`, or `.uspecs/specshub.yml` before 0.24,
    and its name from `name:`, "" when it has none or a wrong one, which `Workspace.load` reports; None when no hub holds the folder."""
    for root in [folder, *folder.parents]:
        config: Path | None = config_of(root)
        if config is None:
            continue
        try:
            value: tuple[YamlValue, int] | None = parse_yaml(config.read_text(encoding="utf-8")).get("name")
        except YamlError:
            return root, ""
        name: str = value[0] if value is not None and isinstance(value[0], str) else ""
        return root, name if KEBAB.fullmatch(name) else ""
    return None


@dataclass(frozen=True)
class HubVersion:
    """The version of the format that a hub names for all its specifications, "" when it names none or a wrong one, which `Workspace.load` reports;
    `read` is False when its `hub.yml` could not be read, so that nobody knows which folders it names."""

    config: Path
    version: str
    read: bool = True


def has_purpose(index: Path) -> bool | None:
    """Whether an index has the field `purpose`, as that of a product; None when it cannot be read."""
    try:
        return PURPOSE.search(index.read_text(encoding="utf-8", errors="replace")) is not None
    except OSError:
        return None


def product_folders(path: Path) -> list[Path]:
    """The products of a path of `products:` (SpecificationsHub-BR-2): the folder itself, when its index has a purpose, or when the subfolders with an
    index are all folders that a product has, none a product itself, by a purpose; else its subfolders with an index, a new product with nothing else
    too. What cannot be read stops nothing here, so that the other products are found: a folder whose index alone is there and cannot be read is a
    product, whose load then says so."""
    try:
        subs: list[Path] = [sub for sub in sorted(path.iterdir()) if not sub.name.startswith(".") and os.path.isfile(sub / index_name())]
    except OSError:
        return []
    index: Path = path / index_name()
    if not os.path.isfile(index):
        return subs
    purpose: bool | None = has_purpose(index)
    collections: bool = bool(subs) and all(sub.name in PRODUCT_FOLDERS and not has_purpose(sub / index_name()) for sub in subs)
    return [path] if purpose or collections or (purpose is None and not subs) else subs


def hub_version_of(product: Path) -> HubVersion | None:
    """The version that the hub of a product names; None when no hub names the folder as a product."""
    found: tuple[Path, Path] | None = next(((root, config) for root in [product, *product.parents] if (config := config_of(root)) is not None), None)
    if found is None:
        return None
    root, config = found
    try:
        keys: dict[str, tuple[YamlValue, int]] = parse_yaml(config.read_text(encoding="utf-8"))
    except (YamlError, OSError, UnicodeDecodeError):
        return HubVersion(config, "", read=False)
    paths: YamlValue = keys["products"][0] if "products" in keys else []
    named: list[Path] = [] if isinstance(paths, str) else [root / path.strip("/") for path in paths if isinstance(path, str) and path]
    if not any(folder.resolve() == product.resolve() for path in named for folder in product_folders(path)):
        return None
    version: YamlValue = keys["specshub"][0] if "specshub" in keys else ""
    return HubVersion(config, version if isinstance(version, str) and VERSION.fullmatch(version) else "")


def is_product(folder: Path) -> bool:
    """Whether a folder is that of a product: its hub names it, or, when none does, its index names the version of the format (BR-29)."""
    index: Path = folder / index_name()
    if not index.is_file():
        return False
    hub: HubVersion | None = hub_version_of(folder)
    return (hub is not None and hub.read) or "specshub" in parse_doc(index).frontmatter
