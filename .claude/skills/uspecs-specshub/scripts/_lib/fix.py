"""The links of a specification, and the `## contents` and the sections of the items of its README.md files, which --fix writes."""

from __future__ import annotations

import os
import re
from pathlib import Path

from .format import (
    CHANNEL_DS_FILES, CONTENTS, CONTENTS_ORDER, DESIGN, DS_FILES, GENERATED, GLOSSARY, GLOSSARY_SENTENCE, GLOSSARY_TITLE, ITEMS, LEGACY, LEGACY_DESCRIPTIONS, NAMED, NAVIGATION, NAVIGATION_SENTENCE, OVERVIEW, OVERVIEW_SENTENCE,
    RENAMED_FIELDS, SECTIONS, SHELL, STATUS, STATUS_KINDS, TOKENS, TOKENS_CSS, TRACEABLE, TYPE,
)
from .load import Item, Loader, field_value, groups_of, variants_of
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
        """What the README.md at `path` says of its folder: its own sentence, or the one that --fix writes for it (BR-28)."""
        doc: Doc | None = next((doc for doc in self.docs if doc.path == path), None)
        if doc is None:
            return description(parse_doc(path)) if path.is_file() else ""
        default: str | None = next((default for readme, default in self.readmes if readme is doc), None)
        written: str = description(doc)
        if default and LEGACY_DESCRIPTIONS.get(written) == default:
            return default
        return written or default or ""

    def folder_contents(self, folder: Path) -> list[tuple[str, str, str]]:
        """What sits next to the README.md of a folder, but item files, as label, relative link, and what it holds, in the order of the format;
        the root lists its overview first, which `entries` leaves out as a dot-file, then its glossary, if any."""
        order: dict[str, int] = {name: index for index, name in enumerate(CONTENTS_ORDER)}
        entries: list[Path] = sorted(
            (entry for entry in self.entries(folder) if entry.is_dir() or entry.suffix == ".feature"),
            key=lambda entry: (order.get(entry.name, len(order)), entry.name),
        )
        result: list[tuple[str, str, str]] = [("Overview", OVERVIEW, OVERVIEW_SENTENCE)] if folder == self.root else []
        if folder == self.root and (folder / GLOSSARY).is_file():
            result.append((GLOSSARY_TITLE, GLOSSARY, GLOSSARY_SENTENCE))
        if self.design_system is not None and folder == self.design_system.file.parent:
            # tokens.css is listed with the tokens it is written from, before --fix writes it
            result += [(name, name, held) for name, held in DS_FILES.items() if (folder / (TOKENS if name == TOKENS_CSS else name)).is_file()]
        if any(folder == system.file.parent for system in self.channel_systems):
            result += [(name, name, held) for name, held in CHANNEL_DS_FILES.items() if (folder / name).is_file()]
        if any(design.file.parent == folder for design in self.ui_designs) and any(item.kind == SHELL and item.file.parent == folder for item in self.items):
            result.append(("Navigation map", NAVIGATION, NAVIGATION_SENTENCE))
        for entry in entries:
            if entry.is_dir():
                result.append((readme_title(entry / "README.md") or entry.name, f"{entry.name}/README.md", self.readme_description(entry / "README.md")))
            else:
                result.append((entry.name, entry.name, feature_title(entry)))
        return result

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
        if kind == "ModelElement":
            elements: list[list[str]] = [[self.link(item), field_value(item, TYPE) or "", item.description] for item in sorted(items, key=lambda item: natural(item.id))]
            return [f"## {title}", "", *table(["ID", "Type", "Definition"], elements), ""]
        if kind == "Variation":
            variations: list[list[str]] = [
                [self.link(item), ", ".join(variants_of(item)), ", ".join(groups_of(item))] for item in sorted(items, key=lambda item: natural(item.id))
            ]
            return [f"## {title}", "", *table(["ID", "Variants", "Groups"], variations), ""]
        headers: list[str] = [
            "ID", "Name", *(["Primary actor"] if kind == "UC" else []), *(["Tag"] if kind == "Component" else []), *(["Status"] if kind in STATUS_KINDS | DESIGN else []),
            *(["Anatomy"] if kind == "InteractionContext" else []),
        ]
        rows: list[list[str]] = []
        for item in sorted(items, key=lambda item: natural(item.id)):
            row: list[str] = [self.link(item), item.name or ""]
            if kind == "UC":
                row.append(field_value(item, "primary_actor") or "")
            if kind == "Component":
                row.append(field_value(item, "tag") or "")
            if kind in STATUS_KINDS | DESIGN:
                row.append(field_value(item, STATUS) or "")
            if kind == "InteractionContext":
                row.append(f"[{item.id}.html]({item.id}.html)")
            rows.append(row)
        return [f"## {title}", "", *table(headers, rows), ""]

    def rewritten(self, doc: Doc, describe: bool = True) -> list[str]:
        """The lines of a README.md with the `## Contents` and the sections of its items that the checker writes, in place of those it wrote
        before, in lowercase; and, with `describe`, the sentence of the skill after its title when it says nothing of what it holds (BR-28)."""
        folder: Path | None = next((folder for listed, folder in self.listing if listed is doc), None)
        index: tuple[Doc, str | None, list[Item]] | None = next((index for index in self.indexes if index[0] is doc), None)
        lines: list[str] = list(doc.lines)
        if folder is not None or index is not None:
            block: list[str] = []
            if folder is not None and (listed := self.folder_contents(folder)):
                entries: list[str] = [f"- [{label}]({target})" + (f": {first_sentence(held)}" if held else "") for label, target, held in listed]
                block += [f"## {CONTENTS}", "", *entries, ""]
            if index is not None:
                block += self.items_block(index[1], index[2])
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
            self.error(doc.path, 1, "BR-17", f"`## {CONTENTS}` or the sections of its items do not list exactly what this folder holds; run with --fix")

    def check_descriptions(self) -> None:
        """Every README.md says what its folder holds in a sentence right after its title (BR-28)."""
        for doc, default in self.readmes:
            if not description(doc):
                fix: str = "run with --fix, which writes the sentence of the skill" if default else "write one that says what its folder holds"
                self.error(doc.path, 1, "BR-28", f"this README.md says nothing of what its folder holds in a sentence right after its title; {fix}")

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
