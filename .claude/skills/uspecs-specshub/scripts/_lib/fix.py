"""The links of a specification, and the `## contents` and the sections of the items of its _index.md files, which the checker writes."""

from __future__ import annotations

import os
import re
from pathlib import Path

from .format import (
    FIX_COMMAND,
    index_name,
    CHANNEL_DS_FILES, CHANNELS, COMPONENT_KINDS, CONTENTS, CONTENTS_ORDER, DESIGN, DESIGN_FOLDER, DS, DS_FILES, IC_KINDS, GENERATED, GLOSSARY, GLOSSARY_SENTENCE, GLOSSARY_TAKEN_SENTENCE, GLOSSARY_TITLE, ITEMS, LEGACY, LEGACY_DESCRIPTIONS, NAMED, NAVIGATION, NAVIGATION_SENTENCE, OVERVIEW, OVERVIEW_SENTENCE,
    RENAMED_FIELDS, SECTIONS, STATUS, STATUS_KINDS, TOKENS, TOKENS_CSS, TRACEABLE, TYPE, TYPE_WORDS, UNGROUPED, WHEN,
)
from .items import Group, Index, Item, field_value, groups_of, variants_of
from .load import Loader
from .model import MODEL
from .md import LABEL, Doc, Section, description, feature_title, first_sentence, natural, parse_doc, prose, readme_title, realign, table


class Fixer(Loader):
    """The links of a specification, its `## contents`, and the sections of its items."""

    # --- links

    def resolve(self, label: str) -> Item | None:
        if label.startswith("`"):
            qid: str = label.strip("`")
            item: Item | None = self.by_qid.get(qid) or self.qualified.get(qid)
            return item if item is not None and item.kind in NAMED else None
        item = self.by_qid.get(label)
        return item if item is not None and item.kind in TRACEABLE else None

    def target(self, label: str, from_path: Path) -> str | None:
        item: Item | None = self.resolve(label)
        if item is None:
            return None
        fragment: str = "" if item.anchor is None or item.kind in ("ActionStep", "ReferenceStep") else f"#{item.anchor}"
        if item.file == from_path:
            return fragment or item.file.name
        return os.path.relpath(item.file, from_path.parent).replace(os.sep, "/") + fragment

    def definitions(self, labels: list[tuple[str, int]], from_path: Path) -> dict[str, str]:
        result: dict[str, str] = {}
        for label, _ in labels:
            if label not in result and (target := self.target(label, from_path)) is not None:
                result[label] = target
        return result

    def targets(self, doc: Doc) -> dict[str, str]:
        return self.definitions(doc.labels, doc.path)

    def link(self, item: Item) -> str:
        return f"[`{item.qid}`]" if item.kind in NAMED else f"[{item.qid}]"

    def unclash(self, lines: list[str], around: list[str] | None = None) -> list[str]:
        """Generated lines where an element whose label is another label of the file but for case is linked by its qualified ID, since Markdown matches labels ignoring case (BR-22); `around` is the rest of the file."""
        spellings: dict[str, set[str]] = {}
        for _, line in prose([*lines, *(around or [])]):
            for label in LABEL.findall(line):
                spellings.setdefault(label.casefold(), set()).add(label)
        renames: dict[str, str] = {}
        for labels in spellings.values():
            for label in labels if len(labels) > 1 else ():
                if (item := self.resolve(label)) is not None and item.container is not None and "/" not in label:
                    renames[f"[{label}]"] = f"[`{item.container.qid}/{item.id}`]"
        if not renames:
            return lines
        pattern: re.Pattern[str] = re.compile("|".join(re.escape(label) for label in renames) + r"(?![(\[:])")
        fenced: set[int] = set(range(len(lines))) - {index for index, _ in prose(lines)}
        return realign([line if index in fenced else pattern.sub(lambda match: renames[match.group(0)], line) for index, line in enumerate(lines)])

    # --- contents

    def readme_description(self, path: Path) -> str:
        """What the _index.md at `path` says of its folder: its own sentence, or the one that the checker writes for it (BR-28)."""
        doc: Doc | None = next((doc for doc in self.docs if doc.path == path), None)
        if doc is None:
            return description(parse_doc(path)) if path.is_file() else ""
        default: str | None = next((default for readme, default in self.readmes if readme is doc), None)
        written: str = description(doc)
        if default and LEGACY_DESCRIPTIONS.get(written) == default:
            return default
        return written or default or ""

    def folder_contents(self, folder: Path) -> list[tuple[str, str, str]]:
        """What sits next to the _index.md of a folder, but item files and `.feature` files, which its index lists, as label, relative link, and what
        it holds, in the order of the format; the root lists its overview first, which `entries` leaves out as a dot-file, then its glossary, if any."""
        order: dict[str, int] = {name: index for index, name in enumerate(CONTENTS_ORDER)}
        entries: list[Path] = sorted(
            (entry for entry in self.entries(folder) if entry.is_dir()),
            key=lambda entry: (order.get(entry.name, len(order)), entry.name),
        )
        result: list[tuple[str, str, str]] = [("Overview", OVERVIEW, OVERVIEW_SENTENCE)] if folder == self.root else []
        if folder == self.root and (folder / GLOSSARY).is_file():
            result.append((GLOSSARY_TITLE, GLOSSARY, GLOSSARY_SENTENCE if self.glossary_link is None else GLOSSARY_TAKEN_SENTENCE))
        if any(folder == system.file.parent for system in self.design_systems):
            # tokens.css is listed with the tokens it is written from, before the checker writes it
            result += [(name, name, held) for name, held in DS_FILES.items() if (folder / (TOKENS if name == TOKENS_CSS else name)).is_file()]
        if any(folder == system.file.parent for system in self.extensions):
            result += [(name, name, held) for name, held in CHANNEL_DS_FILES.items() if (folder / name).is_file()]
        if any(design.file.parent == folder and MODEL.is_a(design.kind, "UIChannelDesign") for design in self.channel_designs):
            result.append(("Navigation map", NAVIGATION, NAVIGATION_SENTENCE))
        for entry in entries:
            if folder == self.root / DESIGN_FOLDER and entry.name == DS:
                # `ds/` has no index of its own: each of its design systems is listed by its own
                for system in sorted(self.entries(entry), key=lambda system: system.name):
                    if (system / index_name()).is_file():
                        result.append((readme_title(system / index_name()) or system.name, f"{DS}/{system.name}/{index_name()}", self.readme_description(system / index_name())))
                continue
            result.append((readme_title(entry / index_name()) or entry.name, f"{entry.name}/{index_name()}", self.readme_description(entry / index_name())))
        return result

    def channels_block(self) -> list[str]:
        """The sections of `design/channels/_index.md`, which the checker writes whole: the channels that have a design, in the groups of
        `channels/_index.md`, with the class of the design of each and the design systems it draws with, `extended` when it has an extension."""
        designs: dict[str, Item] = {design.id: design for design in self.channel_designs}
        index: Index | None = next((index for index in self.indexes if index.doc.path == self.root / CHANNELS / index_name()), None)

        def rows(keys: list[str]) -> list[str]:
            chosen: list[Item] = [designs[key] for key in keys if key in designs]
            listed: list[list[str]] = []
            for design in sorted(chosen, key=lambda design: natural(design.id)):
                system: Item | None = self.system_of_design.get(design)
                systems: list[str] = [*([system.id] if system is not None else []), *(["extended"] if any(extension.container is design for extension in self.extensions) else [])]
                listed.append([f"[`{design.id}`]({design.id}/{index_name()})", design.kind, ", ".join(systems)])
            return table(["Channel", "Type", "Design systems"], listed) if listed else []

        block: list[str] = []
        placed: set[str] = set()

        def section(group: Group) -> list[str]:
            placed.update(group.keys)
            inner: list[str] = [line for each in group.groups for line in section(each)]
            table_lines: list[str] = rows(group.keys)
            if not table_lines and not inner:
                return []
            return [group.heading, "", *([*table_lines, ""] if table_lines else []), *inner]

        for group in index.groups if index is not None else []:
            block += section(group)
        rest: list[str] = [key for key in designs if key not in placed]
        if rest and (table_lines := rows(rest)):
            block = [f"## {UNGROUPED if block else ITEMS}", "", *table_lines, "", *block]
        return block

    def contents_section(self, doc: Doc) -> Section | None:
        return next((section for section in doc.sections if section.level == 2 and section.title == CONTENTS), None)

    def items_block(self, kind: str | None, items: list[Item]) -> list[str]:
        """`## items`, a table of the items of a folder of one kind; or, in a folder of several kinds, `kind` None, a section per kind."""
        if kind is None:
            return [line for each, section in SECTIONS.items() for line in self.items_table(section, each, [item for item in items if item.kind == each])]
        return self.items_table(ITEMS, kind, items)

    def items_table(self, title: str, kind: str, items: list[Item]) -> list[str]:
        if not items:
            return []
        return [f"## {title}", "", *self.kind_table(kind, items), ""]

    def kind_table(self, kind: str, items: list[Item]) -> list[str]:
        """The table of items of one kind, sorted by ID, with the columns of their kind."""
        if kind == "ModelElement":
            elements: list[list[str]] = [[self.link(item), field_value(item, TYPE) or "", item.description] for item in sorted(items, key=lambda item: natural(item.id))]
            return table(["ID", "Type", "Definition"], elements)
        if kind == "Variation":
            variations: list[list[str]] = [
                [self.link(item), ", ".join(variants_of(item)), ", ".join(groups_of(item))] for item in sorted(items, key=lambda item: natural(item.id))
            ]
            return table(["ID", "Variants", "Groups"], variations)
        headers: list[str] = [
            "ID", "Name", *(["Primary actor"] if kind == "UC" else []), *(["When", "Tag"] if kind in COMPONENT_KINDS else []), *(["Status"] if kind in STATUS_KINDS | DESIGN else []),
            *(["Anatomy"] if kind in IC_KINDS else []),
        ]
        rows: list[list[str]] = []
        for item in sorted(items, key=lambda item: natural(item.id)):
            row: list[str] = [self.link(item), item.name or ""]
            if kind == "UC":
                row.append(field_value(item, "primary_actor") or "")
            if kind in COMPONENT_KINDS:
                row.extend([field_value(item, WHEN) or "", field_value(item, "tag") or ""])
            if kind in STATUS_KINDS | DESIGN:
                row.append(field_value(item, STATUS) or "")
            if kind in IC_KINDS:
                row.append(f"[{item.id}.html]({item.id}.html)")
            rows.append(row)
        return table(headers, rows)

    def grouped_table(self, index: Index, keys: list[str]) -> list[str]:
        """The table of the rows of a Grouped index that `keys` name, sorted by ID: in a folder of one kind, the columns of its kind; in a folder of
        several kinds, a column Type, and the status where its kinds have one; a `.feature` file by a link, and the name of its Feature."""
        items: dict[str, Item] = {item.qid or item.id: item for item in index.items}
        features: dict[str, Path] = {path.name: path for path in index.features}
        chosen: list[Item] = [items[key] for key in keys if key in items]
        if index.kind not in (None, "Feature"):
            return self.kind_table(index.kind, chosen) if chosen else []
        typed: bool = index.kind is None
        status: bool = any(item.kind in STATUS_KINDS for item in index.items)
        rows: list[tuple[str, list[str]]] = [
            (item.id, [self.link(item), *([TYPE_WORDS.get(item.kind, item.kind)] if typed else []), item.name or "", *([field_value(item, STATUS) or ""] if status else [])])
            for item in chosen
        ]
        rows += [
            (key, [f"[{key}]({key})", *([TYPE_WORDS["Feature"]] if typed else []), feature_title(features[key]), *([""] if status else [])])
            for key in keys if key in features
        ]
        headers: list[str] = ["ID", *(["Type"] if typed else []), "Name", *(["Status"] if status else [])]
        return table(headers, [row for _, row in sorted(rows, key=lambda row: natural(row[0]))]) if rows else []

    def grouped_block(self, folder: Path, index: Index) -> list[str]:
        """The sections of the _index.md of a Grouped folder below its body: `## Contents`, its subfolders; `## Items`, or `## Ungrouped` once it has
        a group, the items in no group; then its groups, each header as the person wrote it, with the table of the rows they placed in it."""
        block: list[str] = []
        if listed := self.folder_contents(folder):
            block += [f"## {CONTENTS}", "", *[f"- [{label}]({target})" + (f": {first_sentence(held)}" if held else "") for label, target, held in listed], ""]
        placed: set[str] = set()

        def collect(group: Group) -> None:
            placed.update(group.keys)
            for inner in group.groups:
                collect(inner)

        for group in index.groups:
            collect(group)
        rest: list[str] = [key for key in [*(item.qid or item.id for item in index.items), *(path.name for path in index.features)] if key not in placed]
        if rest:
            block += [f"## {UNGROUPED if index.groups else ITEMS}", "", *self.grouped_table(index, rest), ""]

        def section(group: Group) -> list[str]:
            rows: list[str] = self.grouped_table(index, group.keys)
            return [group.heading, "", *([*group.other, ""] if group.other else []), *([*rows, ""] if rows else []), *(line for inner in group.groups for line in section(inner))]

        for group in index.groups:
            block += section(group)
        return block

    def rewritten(self, doc: Doc, describe: bool = True) -> list[str]:
        """The lines of an _index.md with the `## Contents` and the sections of its items that the checker writes, in place of those it wrote
        before, in lowercase; and, with `describe`, the sentence of the skill after its title when it says nothing of what it holds (BR-28)."""
        folder: Path | None = next((folder for listed, folder in self.listing if listed is doc), None)
        index: Index | None = next((index for index in self.indexes if index.doc is doc), None)
        lines: list[str] = list(doc.lines)
        if doc is self.channels_index:
            at: int = next((number for number, line in enumerate(lines) if line.startswith("## ")), len(lines))
            head: list[str] = lines[:at]
            while head and not head[-1].strip():
                head.pop()
            sections: list[str] = self.channels_block()
            lines = [*head, "", *sections] if sections else head
        elif index is not None and index.grouped and folder is not None:
            at: int = next((number for number, line in enumerate(lines) if line.startswith("## ")), len(lines))
            head: list[str] = lines[:at]
            while head and not head[-1].strip():
                head.pop()
            sections: list[str] = self.unclash(self.grouped_block(folder, index), head)
            lines = [*head, "", *sections] if sections else head
        elif folder is not None or index is not None:
            block: list[str] = []
            if folder is not None and (listed := self.folder_contents(folder)):
                entries: list[str] = [f"- [{label}]({target})" + (f": {first_sentence(held)}" if held else "") for label, target, held in listed]
                block += [f"## {CONTENTS}", "", *entries, ""]
            if index is not None:
                block += self.items_block(index.kind, index.items)
            for section in reversed([section for section in doc.sections if section.level == 2 and section.title in GENERATED | LEGACY]):
                del lines[section.start - 1 : section.end]
            block = self.unclash(block, lines)
            at: int = next((number for number, line in enumerate(lines) if line.startswith("## ")), len(lines))
            if at == len(lines):
                while lines and not lines[-1].strip():
                    lines.pop()
                lines = [*lines, "", *block] if block else lines
            else:
                lines = [*lines[:at], *block, *lines[at:]]
        default: str | None = next((default for readme, default in self.readmes if readme is doc), None)
        if describe and default and LEGACY_DESCRIPTIONS.get(written := description(doc)) == default:
            lines = [default if line.strip() == written else line for line in lines]
        if describe and default and not description(doc) and doc.sections and doc.sections[0].level == 1:
            title: int = doc.sections[0].line
            lines = [*lines[:title], "", default, *([] if title < len(lines) and not lines[title].strip() else [""]), *lines[title:]]
        return lines

    def check_generated(self, doc: Doc) -> None:
        def trimmed(lines: list[str]) -> list[str]:
            return "\n".join(lines).rstrip().split("\n")

        if trimmed(self.rewritten(doc, describe=False)) != trimmed(doc.lines):
            self.error(doc.path, 1, "BR-17", f"`## {CONTENTS}` or the sections of its items do not list exactly what this folder holds; run `{FIX_COMMAND}`")

    def check_descriptions(self) -> None:
        """Every _index.md says what its folder holds in a sentence right after its title (BR-28)."""
        for doc, default in self.readmes:
            if not description(doc):
                fix: str = f"run `{FIX_COMMAND}`, which writes the sentence of the skill" if default else "write one that says what its folder holds"
                self.error(doc.path, 1, "BR-28", f"this index says nothing of what its folder holds in a sentence right after its title; {fix}")

    def renamed(self, doc: Doc, lines: list[str]) -> list[str]:
        """The lines of the file of an item with the fields its element renamed under their new names, e.g. the `roles` of a Channel as `actors`."""
        none: dict[str, str] = {}
        renames: dict[str, str] = next((RENAMED_FIELDS[item.kind] for item in self.items if item.file == doc.path and item.kind in RENAMED_FIELDS), none)
        if not renames:
            return lines
        return [re.sub(r"^- (\w+):", lambda match: f"- {renames.get(match.group(1), match.group(1))}:", line) for line in lines]

    def fix(self) -> int:
        changed: int = 0
        for doc in self.docs:
            lines: list[str] = self.renamed(doc, self.rewritten(doc))
            targets: dict[str, str] = self.definitions([(label, index + 1) for index, line in prose(lines) for label in LABEL.findall(line)], doc.path)
            text: str = "\n".join(lines).rstrip() + "\n"
            if targets:
                text += "\n" + "\n".join(f"[{label}]: {target}" for label, target in targets.items()) + "\n"
            if text != doc.path.read_text(encoding="utf-8"):
                doc.path.write_text(text, encoding="utf-8", newline="\n")
                changed += 1
        return changed
