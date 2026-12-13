"""The migration of the design of a specification of 0.21 to the classes of 0.22, which the checker runs before it loads it: the kind of each
channel dropped; the design system of a product, `design/ds/`, moved into a folder of its own, `design/ds/<product>/`; the class of each design
system and of each channel design written in `- type:`, and the design system of each channel design in `- ds:`; the shell of each channel,
`Shell.md`, moved into the indexes, where the channel starts into that of its design, its frame into the extension of its design system, or into the
design system, and its themes and its layouts into the design system with the tokens; and the components of a design system linked by its name,
`<name>/<ID>`, in place of `ds/<ID>`. Each step does nothing to what is migrated already."""

from __future__ import annotations

import os
import re
import shutil
import subprocess
from pathlib import Path

from .format import DEFAULT_CHANNEL_DESIGN, DEFAULT_DESIGN_SYSTEM, DESCRIPTIONS, LEGACY_DESCRIPTIONS, index_name

# The kind of a channel before 0.22, and a field of an index, `- name: value`
CHANNEL_KIND: re.Pattern[str] = re.compile(r"- kind: \S+\s*")
INDEX_FIELD: re.Pattern[str] = re.compile(r"- ([a-z_]+):(?: (.*))?")
DS_LIST: re.Pattern[str] = re.compile(r"- ds: (.*)")
# A link to a component of the design system of a product before 0.22, `` [`ds/<ID>`] ``
OLD_COMPONENT: re.Pattern[str] = re.compile(r"\[`ds/([A-Z][A-Za-z0-9]*)`\]")
SHELL: str = "Shell.md"


def git(folder: Path, *args: str) -> bool:
    """Run git in a folder; whether it succeeded."""
    try:
        subprocess.run(["git", "-C", str(folder), *args], capture_output=True, check=True)
        return True
    except (OSError, subprocess.CalledProcessError):
        return False


def tracked(path: Path) -> bool:
    """Whether git tracks a file, or a file in a folder."""
    try:
        result: subprocess.CompletedProcess[bytes] = subprocess.run(["git", "-C", str(path.parent), "ls-files", "--", path.name], capture_output=True, check=True)
        return bool(result.stdout.strip())
    except (OSError, subprocess.CalledProcessError):
        return False


def move(old: Path, new: Path) -> None:
    """Move a file or a folder, by `git mv` when git tracks it."""
    if not (tracked(old) and git(old.parent, "mv", old.name, str(new.resolve()))):
        shutil.move(str(old), str(new))


def remove(path: Path) -> None:
    """Remove a file, by `git rm` when git tracks it."""
    if not (tracked(path) and git(path.parent, "rm", "-q", "-f", path.name)):
        path.unlink(missing_ok=True)


def read(path: Path) -> list[str]:
    return path.read_text(encoding="utf-8").split("\n")


def write(path: Path, lines: list[str]) -> None:
    path.write_text("\n".join(lines), encoding="utf-8", newline="\n")


def head_end(lines: list[str]) -> tuple[int, int]:
    """In the lines of a file, the line after the paragraph that follows its `#` title, and the line after the fields right after it, if any."""
    title: int = next((number for number, line in enumerate(lines) if line.startswith("# ")), -1)
    index: int = title + 1
    while index < len(lines) and not lines[index].strip():
        index += 1
    while index < len(lines) and lines[index].strip() and not lines[index].startswith(("- ", "#", "|", "```", "[")):
        index += 1
    after: int = index
    at: int = index
    while at < len(lines) and not lines[at].strip():
        at += 1
    if at < len(lines) and INDEX_FIELD.fullmatch(lines[at]):
        while at < len(lines) and (lines[at].startswith("- ") or lines[at].startswith("  ")):
            at += 1
        return after, at
    return after, after


def index_fields(lines: list[str]) -> dict[str, tuple[int, str]]:
    """The fields right after the description of an index, by their names, with their lines and values."""
    after, end = head_end(lines)
    fields: dict[str, tuple[int, str]] = {}
    for number in range(after, end):
        if (match := INDEX_FIELD.fullmatch(lines[number])) is not None:
            fields[match.group(1)] = (number, match.group(2) or "")
    return fields


def add_fields(path: Path, added: list[str]) -> None:
    """Add fields to an index, after the fields it has, or after its description with a blank line before."""
    if not added:
        return
    lines: list[str] = read(path)
    after, end = head_end(lines)
    if end > after:
        lines[end:end] = added
    else:
        lines[after:after] = ["", *added]
    write(path, lines)


def merge_names(path: Path, key: str, names: list[str]) -> None:
    """Add names to a field of an index that lists names separated by commas, e.g. `themes`, or the field with them."""
    if not names:
        return
    lines: list[str] = read(path)
    fields: dict[str, tuple[int, str]] = index_fields(lines)
    if key in fields:
        number, value = fields[key]
        have: list[str] = [name.strip() for name in value.split(",") if name.strip()]
        lines[number] = f"- {key}: {', '.join(dict.fromkeys([*have, *names]))}"
        write(path, lines)
    else:
        add_fields(path, [f"- {key}: {', '.join(names)}"])


def drop_kinds(product: Path) -> int:
    """Drop `- kind:` from the channels of a product; the number of files changed."""
    changed: int = 0
    channels: Path = product / "channels"
    if not channels.is_dir():
        return 0
    for current, dirs, files in os.walk(channels):
        dirs[:] = sorted(name for name in dirs if not name.startswith("."))
        for name in sorted(files):
            if not name.endswith(".md") or name == index_name():
                continue
            path: Path = Path(current) / name
            lines: list[str] = read(path)
            kept: list[str] = [line for line in lines if not CHANNEL_KIND.fullmatch(line)]
            if kept != lines:
                write(path, kept)
                changed += 1
    return changed


def own_system(product: Path) -> str | None:
    """Move the design system of a product of 0.21, the files of `design/ds/` itself, into `design/ds/<product>/`; the name of its design
    system, if it has one."""
    folder: Path = product / "design" / "ds"
    if not folder.is_dir():
        return None
    if (folder / index_name()).is_file():
        name: str = re.sub(r"[^a-z0-9]+", "-", product.name.lower()).strip("-") or "ds"
        target: Path = folder / name
        target.mkdir()
        for entry in sorted(folder.iterdir()):
            if entry != target:
                move(entry, target / entry.name)
        return name
    systems: list[Path] = [entry for entry in folder.iterdir() if entry.is_dir() and (entry / index_name()).is_file()]
    return systems[0].name if len(systems) == 1 else None


def typed(path: Path, kind: str) -> bool:
    """Write the class of a design system or of a channel design, `- type:`, in its index with none; whether it was added."""
    if not path.is_file() or "type" in index_fields(read(path)):
        return False
    add_fields(path, [f"- type: {kind}"])
    return True


def relink(folder: Path, name: str) -> None:
    """Link the components of a design system by its name, `` [`<name>/<ID>`] ``, in the Markdown files of a folder."""
    if not folder.is_dir():
        return
    for current, dirs, files in os.walk(folder):
        dirs[:] = sorted(entry for entry in dirs if not entry.startswith("."))
        for file in files:
            if not file.endswith(".md"):
                continue
            path: Path = Path(current) / file
            text: str = path.read_text(encoding="utf-8")
            new: str = OLD_COMPONENT.sub(lambda match: f"[`{name}/{match.group(1)}`]", text)
            if new != text:
                path.write_text(new, encoding="utf-8", newline="\n")


def read_shell(path: Path) -> tuple[str, dict[str, list[str]]]:
    """The description of a shell, and its fields, by their names, each with its lines, the sub-bullets of `start` included."""
    lines: list[str] = read(path)
    after, end = head_end(lines)
    title: int = next((number for number, line in enumerate(lines) if line.startswith("# ")), -1)
    text: str = " ".join(line.strip() for line in lines[title + 1 : after] if line.strip())
    fields: dict[str, list[str]] = {}
    current: str | None = None
    for line in lines[after:end]:
        if (match := INDEX_FIELD.fullmatch(line)) is not None:
            name: str = match.group(1)
            fields[name] = [line]
            current = name
        elif current is not None and line.startswith("  "):
            fields[current].append(line)
    return text, fields


def drop_shell_section(path: Path) -> None:
    """Drop `## Shell`, the table of the shell, from the index of a channel design, and the link to `Shell.md`."""
    lines: list[str] = read(path)
    start: int | None = next((number for number, line in enumerate(lines) if line.strip() == "## Shell"), None)
    if start is not None:
        end: int = next((number for number in range(start + 1, len(lines)) if lines[number].startswith("## ") or re.match(r"\[[^\]]+\]: ", lines[number])), len(lines))
        del lines[start:end]
    lines = [line for line in lines if not re.fullmatch(rf"\[[^\]]+\]: {re.escape(SHELL)}", line)]
    write(path, lines)


def replace_description(path: Path, text: str) -> None:
    """Put the description of a shell in place of the sentence that the checker wrote in the index of a channel design."""
    lines: list[str] = read(path)
    after, _ = head_end(lines)
    title: int = next((number for number, line in enumerate(lines) if line.startswith("# ")), -1)
    written: str = " ".join(line.strip() for line in lines[title + 1 : after] if line.strip())
    if written and written not in LEGACY_DESCRIPTIONS and written != DESCRIPTIONS["design channel"]:
        return
    start: int = title + 1
    while start < after and not lines[start].strip():
        start += 1
    lines[start:after] = [text]
    write(path, lines)


def migrate_channel(folder: Path, system: str | None, systems: dict[str, Path]) -> bool:
    """Migrate the design of a channel: its class and its design system in its index, and its shell moved into the indexes; whether it changed."""
    readme: Path = folder / index_name()
    shell: Path = folder / SHELL
    if not readme.is_file():
        return False
    changed: bool = False
    fields: dict[str, tuple[int, str]] = index_fields(read(readme))
    added: list[str] = []
    if "type" not in fields:
        added.append(f"- type: {DEFAULT_CHANNEL_DESIGN}")
    if "ds" not in fields and system is not None:
        added.append(f"- ds: {system}")
    shell_fields: dict[str, list[str]] = {}
    if shell.is_file():
        text, shell_fields = read_shell(shell)
        if "start" in shell_fields and "start" not in fields:
            added += shell_fields["start"]
        drop_shell_section(readme)
        if text:
            replace_description(readme, text)
    if added:
        add_fields(readme, added)
        changed = True
    if shell.is_file():
        target: Path | None = systems.get(system) if system is not None else None
        frame: str = shell_fields.get("component", [""])[0].partition(":")[2].strip()
        extension: Path = folder / "ds" / index_name()
        if frame:
            holder: Path | None = extension if extension.is_file() else (target / index_name() if target is not None else None)
            if holder is not None and "frame" not in index_fields(read(holder)):
                add_fields(holder, [f"- frame: {frame}"])
        for key in ("themes", "layouts"):
            names: list[str] = [name.strip() for name in shell_fields.get(key, [""])[0].partition(":")[2].split(",") if name.strip()]
            if names and target is not None:
                merge_names(target / index_name(), key, names)
        remove(shell)
        changed = True
    return changed


def library_systems(folders: list[Path]) -> dict[str, Path]:
    """The design systems of the Library under the folders, `design-systems/<name>/`, by their names."""
    found: dict[str, Path] = {}
    for top in folders:
        if not top.is_dir():
            continue
        for current, dirs, _ in os.walk(top):
            dirs[:] = sorted(name for name in dirs if not name.startswith("."))
            folder: Path = Path(current)
            if folder.name == "design-systems":
                for entry in sorted(folder.iterdir()):
                    if entry.is_dir() and (entry / index_name()).is_file():
                        found.setdefault(entry.name, entry)
                dirs[:] = []
    return found


def migrate_design(folders: list[Path]) -> tuple[int, int]:
    """Migrate the design of each product under the folders, and the design systems of the Library under them; how many channels and how many
    products, or design systems of the Library, it changed."""
    library: dict[str, Path] = library_systems(folders)
    channels_changed: int = 0
    changed: int = 0
    for name, folder in library.items():
        if typed(folder / index_name(), DEFAULT_DESIGN_SYSTEM):
            relink(folder, name)
            changed += 1
    for top in folders:
        if not top.is_dir():
            continue
        for current, dirs, _ in os.walk(top):
            dirs[:] = sorted(name for name in dirs if not name.startswith("."))
            product: Path = Path(current)
            channels_changed += drop_kinds(product) if (product / "channels" / index_name()).is_file() else 0
            design: Path = product / "design"
            if not (design / index_name()).is_file():
                continue
            dirs[:] = [name for name in dirs if name != "design"]
            had_own: bool = (design / "ds" / index_name()).is_file()
            own: str | None = own_system(product)
            listed: list[str] = []
            for line in read(design / index_name()):
                if line.startswith("## "):
                    break
                if (match := DS_LIST.fullmatch(line)) is not None:
                    listed = [name.strip() for name in match.group(1).split(",") if name.strip()]
            systems: dict[str, Path] = {name: library[name] for name in listed if name in library}
            if own is not None:
                systems[own] = design / "ds" / own
            system: str | None = own if own is not None else (listed[0] if len(listed) == 1 else None)
            product_changed: bool = had_own
            if own is not None and typed(design / "ds" / own / index_name(), DEFAULT_DESIGN_SYSTEM):
                product_changed = True
            if system is not None and (had_own or any(OLD_COMPONENT.search(path.read_text(encoding="utf-8")) for path in design.rglob("*.md"))):
                relink(design, system)
                product_changed = True
            channels: Path = design / "channels"
            for folder in sorted(channels.iterdir()) if channels.is_dir() else []:
                if folder.is_dir() and migrate_channel(folder, system, systems):
                    product_changed = True
            changed += product_changed
    return channels_changed, changed
