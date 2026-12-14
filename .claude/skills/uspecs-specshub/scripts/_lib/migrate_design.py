"""The migration of the design of a specification of 0.21 to the classes of 0.22, which the checker runs before it loads it: the kind of each
channel dropped; the design system of a product, `design/ds/`, moved into a folder of its own, `design/ds/<product>/`; the class of each design
system and of each channel design written in `- type:`, and the design system of each channel design in `- ds:`; the shell of each channel,
`Shell.md`, moved into the indexes, where the channel starts into that of its design, its frame into the extension of its design system, or into the
design system, its upstreams into the file of its frame, when the product holds it, and its themes and its layouts into the design system with
the tokens, and into the channel design; and the components of a design system linked by its name, `<name>/<ID>`, in place of `ds/<ID>`. Of 0.22 to
0.23, the layout that a channel design opens in, `- layout:`, written as the first of its layouts, `- layouts:`. Each step does nothing to what is
migrated already."""

from __future__ import annotations

import os
import posixpath
import re
import shutil
import subprocess
from pathlib import Path

from .format import DEFAULT_CHANNEL_DESIGN, DEFAULT_DESIGN_SYSTEM, DESCRIPTIONS, LEGACY_DESCRIPTIONS, index_name
from .workspace import library_of

# The kind of a channel before 0.22, and a field of an index, `- name: value`
CHANNEL_KIND: re.Pattern[str] = re.compile(r"- kind: \S+\s*")
INDEX_FIELD: re.Pattern[str] = re.compile(r"- ([a-z_]+):(?: (.*))?")
DS_LIST: re.Pattern[str] = re.compile(r"- ds: (.*)")
# A link to a component of the design system of a product before 0.22, `` [`ds/<ID>`] ``
OLD_COMPONENT: re.Pattern[str] = re.compile(r"\[`ds/([A-Z][A-Za-z0-9]*)`\]")
SHELL: str = "Shell.md"
# A definition of a link of Markdown, `[label]: target`, and an entry of `upstreams`, `  - [label]`, with its sub-bullets indented under it
LINK_DEFINITION: re.Pattern[str] = re.compile(r"\[([^\]]+)\]: (\S+)")
UPSTREAM: re.Pattern[str] = re.compile(r"  - \[([^\]]+)\].*")
PART_FIELD: re.Pattern[str] = re.compile(r"(    - part: )(.*)")
# A label of a link written inline, e.g. on the line of `- upstreams: [A], [B]`
INLINE_LABEL: re.Pattern[str] = re.compile(r"\[([^\]]+)\]")
# What the migration could not do, which `uspecs.py fix` prints as notes
NOTES: list[str] = []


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


def link_targets(path: Path) -> dict[str, Path]:
    """The definitions of the links of a file, by their labels, each target resolved from its folder; URLs and anchors aside."""
    found: dict[str, Path] = {}
    for line in read(path):
        if (match := LINK_DEFINITION.fullmatch(line)) is not None and "://" not in match.group(2) and not match.group(2).startswith("#"):
            found[match.group(1)] = (path.parent / match.group(2).split("#")[0]).resolve()
    return found


def upstream_entries(lines: list[str]) -> list[tuple[str, list[str]]]:
    """The entries of `upstreams`, the lines of the field after `- upstreams:`, each its label with its lines, its sub-bullets included."""
    entries: list[tuple[str, list[str]]] = []
    for line in lines:
        if (match := UPSTREAM.fullmatch(line)) is not None:
            entries.append((match.group(1), [line]))
        elif entries and line.startswith("    "):
            entries[-1][1].append(line)
    return entries


def merged_entry(have: list[str], added: list[str]) -> list[str]:
    """An entry of `upstreams` with the parts of another entry of the same upstream added to its `part`, each once, and its other sub-bullets kept;
    an entry with no `part` rests on the whole upstream, so when either has none, the merged one has none."""
    parts: list[str] = [part.strip() for line in added if (match := PART_FIELD.fullmatch(line)) is not None for part in match.group(2).split(",") if part.strip()]
    lines: list[str] = list(have)
    at: int | None = next((number for number, line in enumerate(lines) if PART_FIELD.fullmatch(line)), None)
    if at is None:
        return lines
    if not parts:
        return lines[:at] + lines[at + 1 :]
    match: re.Match[str] | None = PART_FIELD.fullmatch(lines[at])
    if match is not None:
        known: list[str] = [part.strip() for part in match.group(2).split(",") if part.strip()]
        lines[at] = match.group(1) + ", ".join(dict.fromkeys([*known, *parts]))
    return lines


def shell_upstreams(field: list[str]) -> list[tuple[str, list[str]]]:
    """The entries of `upstreams` of a shell, the lines of its field: the labels written inline on `- upstreams:`, each an entry of its own, then
    those of its sub-bullets."""
    inline: str = field[0].partition(":")[2] if field else ""
    return [(label, [f"  - [{label}]"]) for label in INLINE_LABEL.findall(inline)] + upstream_entries(field[1:])


def move_upstreams(added: list[tuple[str, list[str]]], targets: dict[str, Path], frame: Path) -> None:
    """Add the upstreams of a shell, its entries, to the file of the frame of its channel: an upstream that the frame has gets the parts of the
    shell added, any other its entry, and the definition of each link it adds, from the targets of the links of the shell, from the folder of the
    frame."""
    lines: list[str] = read(frame)
    fields: dict[str, tuple[int, str]] = index_fields(lines)
    upstreams: list[str] = ["- upstreams:", *(line for _, entry in added for line in entry)]
    if "upstreams" in fields:
        start: int = fields["upstreams"][0]
        end: int = start + 1
        while end < len(lines) and lines[end].startswith("  "):
            end += 1
        entries: list[tuple[str, list[str]]] = upstream_entries(lines[start + 1 : end])
        labels: list[str] = [label for label, _ in entries]
        for label, entry in added:
            if label in labels:
                index: int = labels.index(label)
                entries[index] = (label, merged_entry(entries[index][1], entry))
            else:
                entries.append((label, entry))
        lines[start + 1 : end] = [line for _, entry in entries for line in entry]
    else:
        after, end = head_end(lines)
        first: int = after
        while end > after and not lines[first].strip():
            first += 1
        lines[first:first] = upstreams if end > after else ["", *upstreams]
    defined: set[str] = {match.group(1) for line in lines if (match := LINK_DEFINITION.fullmatch(line)) is not None}
    definitions: list[str] = [
        f"[{label}]: {posixpath.normpath(os.path.relpath(targets[label], frame.parent).replace(os.sep, '/'))}"
        for label, _ in added if label in targets and label not in defined
    ]
    if definitions:
        while lines and not lines[-1].strip():
            lines.pop()
        lines += [*([""] if not any(LINK_DEFINITION.fullmatch(line) for line in lines[-1:]) else []), *definitions, ""]
    write(frame, lines)


def names_field(lines: list[str], key: str) -> list[str]:
    """The names of a field of an index that lists them, separated by commas, e.g. `layouts`, each its first word, without a size."""
    value: str = index_fields(lines).get(key, (0, ""))[1]
    return [entry.split()[0] for entry in value.split(",") if entry.strip()]


def open_layout(readme: Path, systems: dict[str, Path]) -> bool:
    """Write the layout that a channel design of 0.22 opens in, `- layout:`, as the first of its layouts, `- layouts:`, then the other layouts of
    its design system; whether it changed. With no `- layouts:` and its design system not found, the field is kept, and a note says so, as
    writing the one layout would narrow the channel to it."""
    lines: list[str] = read(readme)
    fields: dict[str, tuple[int, str]] = index_fields(lines)
    if "layout" not in fields:
        return False
    number, opens = fields["layout"]
    named: str = fields.get("ds", (0, ""))[1].strip()
    own: Path = readme.parent.parent.parent / "ds" / named
    system: Path | None = systems.get(named) or (own if named and (own / index_name()).is_file() else None)
    if "layouts" not in fields and system is None:
        NOTES.append(f"{readme.parent.name}/{index_name()}: `- layout: {opens.strip()}` is kept, as its design system `{named}` is not found; write `- layouts:`, the layout it opens in first, by hand, or run `fix` on the root of the workspace")
        return False
    others: list[str] = names_field(read(system / index_name()), "layouts") if system is not None and (system / index_name()).is_file() else []
    if "layouts" in fields:
        others = names_field(lines, "layouts")
        lines[fields["layouts"][0]] = f"- layouts: {', '.join(dict.fromkeys([opens.strip(), *others]))}"
    layouts: list[str] = list(dict.fromkeys([opens.strip(), *others])) if opens.strip() else others
    if "layouts" in fields or not layouts:
        del lines[number]
    else:
        lines[number] = f"- layouts: {', '.join(layouts)}"
    write(readme, lines)
    return True


def migrate_channel(folder: Path, system: str | None, systems: dict[str, Path]) -> bool:
    """Migrate the design of a channel: its class and its design system in its index, and its shell moved into the indexes; whether it changed."""
    readme: Path = folder / index_name()
    shell: Path = folder / SHELL
    if not readme.is_file():
        return False
    changed: bool = open_layout(readme, systems)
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
        # The themes and the layouts of the shell are those its channel offers, of those of its design system
        added += [shell_fields[key][0] for key in ("themes", "layouts") if key in shell_fields and key not in fields]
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
        # The upstreams of the shell go to the file of its frame, when the product holds it; a component of the Library has none
        entries: list[tuple[str, list[str]]] = shell_upstreams(shell_fields.get("upstreams", []))
        if entries:
            label: str = frame.strip("[]") if frame.startswith("[") and frame.endswith("]") else ""
            # The links of the shell into `design/ds/` of 0.21 point where `own_system` moved the files from, into `design/ds/<product>/`
            old_ds: Path = (folder.parent.parent / "ds").resolve()
            moved: Path | None = target.resolve() if target is not None and target.resolve().parent == old_ds else None
            targets: dict[str, Path] = {
                name: moved / path.relative_to(old_ds) if moved is not None and not path.exists() and path.is_relative_to(old_ds) and not path.is_relative_to(moved) else path
                for name, path in link_targets(shell).items()
            }
            frame_file: Path | None = targets.get(label)
            product: Path = folder.parent.parent.parent.resolve()
            if frame_file is not None and frame_file.is_file() and frame_file.is_relative_to(product):
                move_upstreams(entries, targets, frame_file)
            else:
                NOTES.append(f"{product.name}/design/channels/{folder.name}/{SHELL}: its upstreams are dropped, as its frame is no file of the product; put them where the product says what it was read from: " + "; ".join(line.strip() for _, entry in entries for line in entry))
        for key in ("themes", "layouts"):
            names: list[str] = [name.strip() for name in shell_fields.get(key, [""])[0].partition(":")[2].split(",") if name.strip()]
            if names and target is not None:
                merge_names(target / index_name(), key, names)
        remove(shell)
        changed = True
    return changed


def library_systems(folders: list[Path]) -> dict[str, Path]:
    """The design systems of the Library under the folders, `design-systems/<name>/`, by their names, and those of the Library of the workspace
    that holds each folder, `library:` of its `specshub.yml`, when only a product is migrated."""
    found: dict[str, Path] = {}
    tops: list[Path] = list(folders)
    for top in folders:
        library: Path | None = library_of(top.resolve()) if top.is_dir() else None
        if library is not None and library.is_dir() and library not in tops:
            tops.append(library)
    for top in tops:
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
    NOTES.clear()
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
