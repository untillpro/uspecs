"""The reading of the files of a specification into items: the reporting of what is wrong, the items, their fields and upstreams, and the
indexes of the folders that hold them."""

from __future__ import annotations

import os
import re
from collections import Counter
from collections.abc import Callable
from pathlib import Path

from .crash import Crashes
from .format import (
    index_name, index_missing, CHANNELS, COMPONENTS, CONTENTS, DECIDED, DESCRIPTIONS, DESIGN, DESIGN_FOLDER, DS, FLAGS, GENERATED, GLOSSARY, GROUP_HEADING,
    GROUP_LEVELS, IC, LANGUAGE, LEGACY, LIBRARY_QUALIFIER, LOWER_KEBAB, MANY_ITEMS, PREFIXED, ENTITY_GRANTS, CHANNEL_GRANTS, OLD_GRANTS, RULES, TYPE, TYPED, UPSTREAMS,
)
from .items import Drawing, Field, Group, Index, Item, Term, Upstream, group_path, mark_of, todo_texts
from .questions import questions_in
from .md import (
    FIELD_TEXT, INLINE_LINK, LABEL, LINK_LIST, Bullet, Doc, Section, first_paragraph, item_head, natural, parse_bullets, parse_doc, table_cells,
)
from .model import MODEL, Tracing


class ItemLoader:
    """The reading of the files of a specification into items."""

    def __init__(self, root: Path, tracing: Tracing, crashes: Crashes | None = None) -> None:
        self.root: Path = root
        self.crashes: Crashes = crashes or Crashes()
        self.tracing: Tracing = tracing
        self.errors: list[tuple[str, int, str, str]] = []
        # What a rule asks for and is still to do, which is no error, e.g. the Scenarios of an approved use case
        self.pending: list[tuple[str, int, str, str]] = []
        # What the checker says before its errors, such as a specification of an older version of the format
        self.notes: list[str] = []
        self.items: list[Item] = []
        self.docs: list[Doc] = []
        self.product: Item | None = None
        # The model of the product, `model/` at the root: the container of its elements, which is no item
        self.model: Item | None = None
        self.by_qid: dict[str, Item] = {}
        # Each element of a context or of the product by its qualified ID, also when its ID is unique, e.g. `payment/Payment`
        self.qualified: dict[str, Item] = {}
        self.listing: list[tuple[Doc, Path]] = []
        self.indexes: list[Index] = []
        # Every _index.md, with the sentence of the skill that the checker writes after its title when it says nothing of what it holds (BR-28)
        self.readmes: list[tuple[Doc, str | None]] = []
        # The design: the design of each channel in `design/channels/`, of the class its `- type:` says, and the design systems that the channels draw
        # with, of the product, `design/ds/<name>/`, and of the Library that it takes, as the containers of their items, which are no items themselves
        self.channel_designs: list[Item] = []
        self.design_systems: list[Item] = []
        # The extensions of the design systems, `<Channel>/ds/`, each contained by the design of its channel, of the class of the one it extends
        self.extensions: list[Item] = []
        # The design system that each channel design names
        self.system_of_design: dict[Item, Item] = {}
        # The parts of each design system, by its folder: the `.css` and the `.js` files in `components/`, from which the checker writes its bundles
        self.ds_parts: dict[Path, list[Path]] = {}
        # The design systems of the Library that the product takes, `- ds: <name>, <name>` of `design/_index.md`, with the line of each
        self.library_ds: list[tuple[str, Path, int]] = []
        # The folders of the design systems of the Library that the product takes, with their names
        self.library_systems: dict[Path, str] = {}
        # `origins/` of the Library, loaded with its design systems, whose components link them as their upstreams, each `library/<ID>`
        self.library_origins: Path | None = None
        # `design/channels/_index.md`, whose sections the checker writes from the groups of `channels/_index.md`
        self.channels_index: Doc | None = None
        # The glossary, `glossary.md`, if any, and its terms, which are no items
        self.glossary: Doc | None = None
        self.terms: list[Term] = []
        # The link of the glossary of an ExternalSpec that the glossary takes whole, if it does, with its line (Glossary-BR-3)
        self.glossary_link: tuple[int, str] | None = None

    # --- reporting

    def rel(self, path: Path) -> str:
        try:
            return path.relative_to(self.root).as_posix()
        except ValueError:
            # A file of the Library of the hub, outside the specification, by its path from it
            return Path(os.path.relpath(path, self.root)).as_posix()

    def error(self, path: Path, line: int, rule: str, message: str) -> None:
        """Report a violation of a rule of the skill, named by its ID, e.g. `ActionStep-BR-2`."""
        self.errors.append((self.rel(path), line, rule, message))

    def item_error(self, item: Item, rule: str, message: str) -> None:
        self.error(item.file, item.line, rule, message)

    def item_todo(self, item: Item, rule: str, message: str) -> None:
        """Report what a rule of the skill asks for and is still to do, a `todo:` line and no error."""
        self.pending.append((self.rel(item.file), item.line, rule, message))

    def report_todos(self) -> list[str]:
        """The `todo:` lines: the `// TODO` marks of each item and term, then what the rules ask for and is still to do, and how many marks have no
        kind yet."""
        texts: list[str] = [text for item in self.items for text in item.todos] + [text for term in self.terms for text in term.todos]
        plain: int = sum(1 for text in texts if mark_of(text).kind is None)
        no_kind: list[str] = (
            [
                f"todo: {index_name()}:1: uspecs-specshub/BR-23: {plain} of {len(texts)} `// TODO` have no kind yet; accepted for now, each gets the kind of "
                "its semantic problem when its item is next read by BR-32"
            ]
            if plain
            else []
        )
        def asked(holder: Item | Term) -> int:
            return len(holder.todos) + sum(1 for question in holder.questions if not question.decided)

        return [
            f"todo: {self.rel(item.file)}:{item.line}: {item.qid}: {asked(item)} open question(s)"
            for item in self.items
            if asked(item)
        ] + [f"todo: {GLOSSARY}:{term.line}: the term {term.name}: {asked(term)} open question(s)" for term in self.terms if asked(term)] + [
            f"todo: {file}:{line}: uspecs-specshub/{rule}: {message}" for file, line, rule, message in self.pending
        ] + no_kind

    # --- loading

    def entries(self, folder: Path) -> list[Path]:
        """The files and folders in a folder, in the natural order of their names, so that BR-2 comes before BR-10."""
        return sorted((entry for entry in folder.iterdir() if not entry.name.startswith(".")), key=lambda entry: natural(entry.name))

    def doc(self, path: Path) -> Doc:
        doc: Doc = parse_doc(path)
        self.docs.append(doc)
        return doc

    def check_title(self, doc: Doc) -> Section | None:
        if not doc.sections or doc.sections[0].level != 1:
            self.error(doc.path, 1, "BR-14", "a file starts with its `#` title")
            return None
        for section in doc.sections[1:]:
            if section.level == 1:
                self.error(doc.path, section.line, "BR-14", "a file has one `#` title")
        return doc.sections[0]

    def split_title(self, doc: Doc, section: Section) -> tuple[str, str | None]:
        """The ID and the name of the title of an item: `<ID>: <name>`, or the ID alone."""
        item_id, colon, name = section.title.partition(": ")
        if not colon:
            item_id, name = section.title, ""
        if " " in item_id:
            self.error(doc.path, section.line, "SpecificationItem-BR-4", "the title of an item is `<ID>: <name>`, or its ID alone")
        return item_id, name.strip() or None

    def make_item(self, doc: Doc, section: Section, kind: str, container: Item | None = None) -> Item:
        item_id, name = self.split_title(doc, section)
        item = Item(kind, item_id, doc.path, section.line, name, section.anchor, container)
        self.read_fields(doc, section, item)
        item.todos = todo_texts(doc.lines[section.start - 1 : section.end])
        item.questions = questions_in(doc.lines[section.start - 1 : section.end], section.start)
        self.items.append(item)
        return item

    def read_fields(self, doc: Doc, section: Section, item: Item) -> int:
        """Read the description and the fields of an item; return the index of the line after them."""
        item.description, bullets, after = item_head(doc, section)
        if not item.description and bullets and first_paragraph(doc, after, section.end)[0]:
            self.item_error(item, "SpecificationItem-BR-5", "the description is the first paragraph, right after the title, before the fields")
        for bullet in bullets:
            match = FIELD_TEXT.fullmatch(bullet.text)
            if match is None:
                self.error(doc.path, bullet.line, "SpecificationItem-BR-7", "a field is written `- field: value`")
                continue
            key: str = match.group(1)
            value: str = (match.group(2) or "").strip()
            if key in item.fields:
                self.error(doc.path, bullet.line, "SpecificationItem-BR-7", f"`{key}` is written twice")
                continue
            item.fields[key] = Field(value, bullet.line, bullet)
            if key == UPSTREAMS:
                item.upstreams = self.read_upstreams(doc, value, bullet)
        return after

    def read_upstreams(self, doc: Doc, value: str, bullet: Bullet) -> list[Upstream]:
        result: list[Upstream] = []
        if value:
            if not LINK_LIST.fullmatch(value):
                self.error(doc.path, bullet.line, "Upstream-BR-2", "upstreams are links separated by commas")
            result.extend(self.upstream(doc, label, bullet.line) for label in LABEL.findall(value))
        for child in bullet.children:
            match = re.fullmatch(r"\[([^\]]+)\]", child.text)
            if match is None:
                self.error(doc.path, child.line, "Upstream-BR-2", "an upstream with a `part`, a `description`, or a `contradicts` is a link, with its fields below it")
                continue
            upstream: Upstream = self.upstream(doc, match.group(1), child.line)
            seen: set[str] = set()
            for detail in child.children:
                name: str = detail.text.partition(":")[0]
                if name in seen:
                    self.error(doc.path, detail.line, "Upstream-BR-2", f"an upstream has `{name}` once")
                seen.add(name)
                detail_match = re.fullmatch(r"(part|description): (.+)", detail.text)
                if re.match(r"contradicts\b", detail.text):
                    self.read_contradicts(doc, upstream, detail)
                elif detail_match is None:
                    self.error(doc.path, detail.line, "Upstream-BR-2", "an upstream has only a `part`, a `description`, and a `contradicts`")
                elif detail_match.group(1) == "part":
                    upstream.part = detail_match.group(2)
                else:
                    upstream.description = detail_match.group(2)
            result.append(upstream)
        if not value and not bullet.children:
            self.error(doc.path, bullet.line, "SpecificationItem-BR-7", "`upstreams` has no value")
        return result

    def read_contradicts(self, doc: Doc, upstream: Upstream, bullet: Bullet) -> None:
        """The contradictions of an item with a source, `- contradicts:` of its upstream, a sub-bullet each: what the source says, then, after `; `,
        why the item departs from it."""
        upstream.contradicts_line = bullet.line
        if bullet.text != "contradicts:" or not bullet.children:
            self.error(doc.path, bullet.line, "Upstream-BR-4", "`- contradicts:` has nothing after it, and a sub-bullet per contradiction: `- <what the source says>; <why the item departs from it>`")
        for child in bullet.children:
            says, _, why = child.text.partition("; ")
            if not says.strip() or not why.strip() or child.children:
                self.error(doc.path, child.line, "Upstream-BR-4", "a contradiction is one line: what the source says, then, after `; `, why the item departs from it")
            upstream.contradicts.append(child.text)

    def upstream(self, doc: Doc, label: str, line: int) -> Upstream:
        return Upstream(label.strip("`"), line, quoted=label.startswith("`"))

    def load_subfolders(self, folder: Path, load: Callable[[Path], None]) -> None:
        """A Grouped folder, read by `load`, and each of its subfolders, a Grouped of its own, named in lowercase kebab-case (BR-25)."""
        collection: bool = folder.parent == self.root or folder.parent.parent == self.root / "contexts"
        if not collection and not LOWER_KEBAB.fullmatch(folder.name):
            self.error(folder, 0, "BR-25", "a subfolder is named in lowercase kebab-case")
        load(folder)
        for entry in self.entries(folder):
            if entry.is_dir():
                self.load_subfolders(entry, load)

    def load_item_folder(self, folder: Path, kind: str, container: Item | None = None) -> None:
        """A Grouped of one kind: a file per item, named by its ID, its subfolders, and an index that indexes them."""
        items: list[Item] = []
        for entry in self.entries(folder):
            if entry.name == index_name() or entry.is_dir():
                continue
            if entry.is_file() and entry.suffix == ".md":
                if (item := self.load_item_file(self.doc(entry), kind, container)) is not None:
                    items.append(item)
            else:
                self.error(entry, 0, "BR-12", f"`{folder.name}/` holds its index, a file per item, and its subfolders")
        self.register_index(folder, kind, items, grouped=True)

    def load_kinds_folder(self, folder: Path, name: str) -> None:
        """A Grouped of several kinds, `name` at the root, or one of its subfolders: a file per item, whose kind the prefix of its ID tells, or
        its `type` (BR-24), or in `verification/`, the `.feature` files of Scenarios alone; and an index that indexes them."""
        items: list[Item] = []
        features: list[Path] = []
        prefixes: dict[str, str] = PREFIXED.get(name, {})
        for entry in self.entries(folder):
            if entry.name == index_name() or entry.is_dir():
                continue
            if name == "verification" and entry.is_file() and entry.suffix == ".feature":
                self.load_feature(entry, True)
                features.append(entry)
            elif entry.is_file() and entry.suffix == ".md" and (name in TYPED or entry.stem.split("-")[0] in prefixes):
                kind: str = TYPED[name][0] if name in TYPED else prefixes[entry.stem.split("-")[0]]
                if (item := self.load_item_file(self.doc(entry), kind)) is not None:
                    if name in TYPED:
                        item.kind = self.typed(item, TYPED[name][1]) or kind
                    items.append(item)
            else:
                kinds: str = ", ".join(f"`{prefix}-`" for prefix in prefixes)
                holds: str = "the `.feature` files of Scenarios" if name == "verification" else "a file per item" + (f" whose ID starts with {kinds}" if prefixes else "")
                self.error(entry, 0, "BR-12", f"`{folder.name}/` holds its index, {holds}, and its subfolders")
        # A folder of one kind, `knowledge/`, has the table of its kind, with no column Type
        own: set[str] = set(prefixes.values())
        one: str | None = next(iter(own)) if len(own) == 1 and name != "verification" and name not in TYPED else None
        self.register_index(folder, one, items, grouped=True, features=features)

    def typed(self, item: Item, types: tuple[str, ...]) -> str | None:
        """The type that the file of an item says in `- type:`, one of `types` (BR-24)."""
        value: Field | None = item.fields.get(TYPE)
        if value is None or value.value not in types:
            self.error(item.file, value.line if value is not None else item.line, "BR-24", f"the file of {item.id} says its type in `- {TYPE}:`, one of: {', '.join(types)}")
            return None
        return value.value

    def load_item_file(self, doc: Doc, kind: str, container: Item | None = None) -> Item | None:
        title: Section | None = self.check_title(doc)
        if title is None:
            return None
        item: Item = self.make_item(doc, title, kind, container)
        item.anchor = None
        if doc.path.stem != item.id:
            self.error(doc.path, title.line, "BR-13", "the file of an item is named by its ID")
        in_rules: bool = False
        in_grants: bool = False
        in_drawing: bool = False
        drawn: bool = "drawing" in MODEL.rows.get(kind, {})
        for section in doc.sections[1:]:
            if section.level == 2:
                in_drawing = drawn and section.title == "Drawing"
            if drawn and section.level == 2 and section.title in ("Drawing", "Parts"):
                self.read_design_section(doc, section, item)
            elif in_drawing and section.level == 3:
                self.read_design_section(doc, section, item)
            elif kind == "ModelElement" and not in_rules and section.level == 2 and section.title == RULES:
                in_rules = True
            elif in_rules and section.level == 3:
                rule: Item = self.make_item(doc, section, "BusinessRule")
                rule.element = item
                rule.mentions = [(label, line) for label, line in doc.labels if section.line <= line <= section.end]
            elif kind == "AccessRule" and not in_grants and section.level == 2 and section.title == OLD_GRANTS:
                self.error(doc.path, section.line, "AccessRule-BR-1", f"the grants of an AccessRule are under `## {ENTITY_GRANTS}`, since 0.19")
                in_grants = True
            elif kind in ("AccessRule", "Channel") and not in_grants and section.level == 2 and section.title == (ENTITY_GRANTS if kind == "AccessRule" else CHANNEL_GRANTS):
                in_grants = True
            elif in_grants and section.level == 3:
                grant: Item = self.make_item(doc, section, "EntityGrant" if kind == "AccessRule" else "ChannelGrant")
                grant.rule = item
            else:
                self.error(doc.path, section.line, "BR-16", f"the file of an item holds its title, its description, its fields, and its body; a ModelElement adds `## {RULES}`, a `###` rule each, an AccessRule `## {ENTITY_GRANTS}`, a `###` entity grant each, a Channel `## {CHANNEL_GRANTS}`, a `###` channel grant each, and an InteractionContext `## Drawing`, with a `###` per named drawing when it has them, and `## Parts`")
        if kind == "AccessRule" and not in_grants:
            self.error(doc.path, title.line, "AccessRule-BR-1", f"an AccessRule holds `## {ENTITY_GRANTS}`, with a `###` entity grant each")
        return item

    def in_specification(self, path: Path) -> Path:
        """A path as the specification has it: one in a design system of the Library that the product takes, as in `design/ds/<name>/`, and one
        in the origins of the Library as in `library/origins/`, a folder that no product has."""
        for folder, name in self.library_systems.items():
            if path.is_relative_to(folder):
                return self.root / DESIGN_FOLDER / DS / name / path.relative_to(folder)
        if self.library_origins is not None and path.is_relative_to(self.library_origins):
            return self.root / LIBRARY_QUALIFIER / "origins" / path.relative_to(self.library_origins)
        return path

    def default_description(self, folder: Path) -> str | None:
        """The sentence of the skill for the _index.md of a folder of a fixed kind, of the root, of a context, or of the design; none for a subfolder (BR-28)."""
        parts: tuple[str, ...] = self.in_specification(folder).relative_to(self.root).parts
        if len(parts) == 1:
            return DESCRIPTIONS.get(parts[0])
        if len(parts) == 3 and parts[0] == "contexts":
            return DESCRIPTIONS.get(f"context {parts[2]}")
        if parts[:2] == (DESIGN_FOLDER, DS):
            # A design system, `ds/<name>/`, and its `components/`
            return DESCRIPTIONS["design ds"] if len(parts) == 3 else DESCRIPTIONS["design components"] if parts[3:] == (COMPONENTS,) else None
        if parts[:2] == (DESIGN_FOLDER, CHANNELS):
            # `channels/`, a channel, or in a channel its design system, `<Channel>/ds/`, with `components/`, or its interaction contexts, `<Channel>/ic/`
            if len(parts) == 2:
                return DESCRIPTIONS["design channels"]
            if len(parts) == 3:
                return DESCRIPTIONS["design channel"]
            if parts[3:] == (DS, COMPONENTS):
                return DESCRIPTIONS["design components"]
            if len(parts) == 4:
                return DESCRIPTIONS["design channel ds"] if parts[3] == DS else DESCRIPTIONS["design ic"] if parts[3] == IC else None
        return None

    def read_design_section(self, doc: Doc, section: Section, item: Item) -> None:
        """`## Drawing` of an InteractionContext, or a named drawing, a `###` under it, each with its `html` block, or its `## Parts`, a bullet each."""
        lines: list[str] = doc.lines[section.start : section.end]
        if section.title == "Drawing" or section.level == 3:
            if section.level == 2:
                item.drawing_line = section.line
            opening: int | None = next((index for index, line in enumerate(lines) if line.strip() == "```html"), None)
            closing: int | None = next((index for index, line in enumerate(lines) if opening is not None and index > opening and line.strip() == "```"), None)
            drawn: str | None = "\n".join(lines[opening + 1 : closing]) if opening is not None and closing is not None else None
            item.drawings.append(Drawing(section.title if section.level == 3 else None, drawn, section.line))
            return
        first: int | None = next((index for index, line in enumerate(lines) if line.startswith("- ")), None)
        if first is not None:
            bullets, _ = parse_bullets(doc.lines, section.start + first, section.end)
            item.part_bullets.extend(bullets)

    def register_index(self, folder: Path, kind: str | None, items: list[Item], grouped: bool = False, features: list[Path] | None = None) -> None:
        """The _index.md of a folder of item files: its title, a body, `## Contents`, and the sections of its items that the checker writes; a
        Grouped folder adds its groups, `##` headers, `###` and `####` within them, whose tables the checker writes from the rows the person placed."""
        readme: Path = folder / index_name()
        if not readme.is_file():
            self.error(folder, 0, "BR-11", index_missing())
            return
        doc: Doc = self.doc(readme)
        self.check_title(doc)
        self.readmes.append((doc, self.default_description(folder)))
        index = Index(doc, kind, items, grouped, features or [])
        if grouped:
            index.groups = self.read_groups(doc, index)
            if index.groups and any(entry.is_dir() for entry in self.entries(folder)):
                self.error(doc.path, index.groups[0].line, "Grouped-BR-3", "a folder holds groups or subfolders, not both; make the groups subfolders, or the subfolders groups")
        else:
            for section in doc.sections[1:]:
                if not (section.level == 2 and section.title in GENERATED | LEGACY):
                    self.error(doc.path, section.line, "BR-15", f"this index holds its title, a body, `## {CONTENTS}`, and the sections of its items that the checker writes; each item has a file of its own")
        if grouped and len(items) + len(index.features) > MANY_ITEMS:
            self.notes.append(f"{self.rel(folder)}/ holds {len(items) + len(index.features)} items, more files than the page of a folder of GitHub lists; an agent reads it by uspecs.py index, and the folder can grow on")
        self.indexes.append(index)
        self.listing.append((doc, folder))

    def index_keys(self, index: Index) -> dict[str, str]:
        """What the rows of an index may name, by the text of their first cell without its brackets: the qualified ID and the ID of each item, and the
        name of each `.feature` file; each to the key of its row."""
        keys: dict[str, str] = {}
        for item in index.items:
            keys[item.id] = item.qid or item.id
            keys[item.qid or item.id] = item.qid or item.id
        for path in index.features:
            keys[path.name] = path.name
        return keys

    def read_groups(self, doc: Doc, index: Index) -> list[Group]:
        """The groups of a Grouped _index.md: every `##` section but those the checker writes, the `###` within one, and the `####` within a `###`,
        with the rows the person placed in them; a group is `Name: description` (Group-BR-2), and three levels at most (Group-BR-1). Its rows are
        read once the qualified IDs are known, see `resolve_rows`."""
        groups: list[Group] = []
        # The open group of each level, `##` first; a section the checker writes closes them all
        open_groups: list[Group] = []
        for section in doc.sections[1:]:
            if section.level == 2 and section.title in GENERATED | LEGACY:
                open_groups = []
                continue
            if section.level > GROUP_LEVELS:
                self.error(doc.path, section.line, "Group-BR-1", "a group is a `##` header of the index, a `###` within one, or a `####` within a `###`; no group is deeper")
                continue
            if section.level - 2 > len(open_groups):
                outer: str = "#" * (section.level - 1)
                self.error(doc.path, section.line, "Group-BR-1", f"a `{'#' * section.level}` group is within a `{outer}` group; a section the checker writes holds none")
                continue
            if not GROUP_HEADING.fullmatch(section.title):
                self.error(doc.path, section.line, "Group-BR-2", "the header of a group is its name, `: `, and what it holds, e.g. `## POS: what the product takes from the POS`")
            group = Group(doc.lines[section.line - 1], section.line, section.level)
            for offset, line in enumerate(doc.lines[section.start : section.end]):
                if not line.strip():
                    continue
                if not line.lstrip().startswith("|"):
                    group.other.append(line)
                    continue
                cells: list[str] = table_cells(line)
                if not cells or set(cells[0]) <= set("-: ") or cells[0] in ("ID", "Feature"):
                    continue
                group.rows.append((cells[0], section.start + offset + 1))
            del open_groups[max(section.level - 2, 0) :]
            siblings: list[Group] = open_groups[-1].groups if open_groups else groups
            if any(group_path(other.heading) == group_path(group.heading) for other in siblings):
                self.error(doc.path, section.line, "Group-BR-3", f"another group within the same group or folder has the path `{group_path(group.heading)}`, its name in kebab-case")
            siblings.append(group)
            open_groups.append(group)
        return groups

    def resolve_rows(self, index: Index) -> None:
        """The keys of the rows of the groups of an index, once the qualified IDs are known, since the checker writes an element whose ID another
        context also has by its qualified ID, e.g. ``[`payments/Bill`]``; an item is a row once, and every row names one (Grouped-BR-1)."""
        known: dict[str, str] = self.index_keys(index)
        seen: set[str] = set()

        def resolve(group: Group) -> None:
            for cell, line in group.rows:
                key: str | None = self.row_key(cell, known)
                if key is None:
                    self.error(index.doc.path, line, "Grouped-BR-1", f"the row names no item of this folder: {cell}")
                elif key in seen:
                    self.error(index.doc.path, line, "Grouped-BR-1", f"{key} is a row of the index once, in no group or in one group")
                else:
                    seen.add(key)
                    group.keys.append(key)
            for inner in group.groups:
                resolve(inner)

        for group in index.groups:
            resolve(group)

    def row_key(self, cell: str, known: dict[str, str]) -> str | None:
        """The key of the row whose first cell is `cell`: a label, e.g. `[BR-3]` or ``[`POS`]``, or a link to a `.feature` file."""
        if link := INLINE_LINK.search(cell):
            return known.get(Path(link.group(1)).name)
        if label := LABEL.search(cell):
            return known.get(label.group(1).strip("`"))
        return None

    def load_feature(self, path: Path, product_level: bool) -> None:
        tags: list[tuple[str, int]] = []
        # The line of the Scenario being read, and the lines of its `When` steps, for Scenario-BR-6
        current: int | None = None
        whens: list[int] = []

        def one_when() -> None:
            if current is not None and len(whens) != 1:
                found: str = "none" if not whens else f"{len(whens)}, at lines {', '.join(str(line_no) for line_no in whens)}"
                self.error(path, current, "Scenario-BR-6", f"a Scenario has exactly one `When`, its other actions `And` under it, and its checks after it; found {found}")

        for index, raw in enumerate(path.read_text(encoding="utf-8").splitlines()):
            line: str = raw.strip()
            if line.startswith("@"):
                tags.extend((tag, index + 1) for tag in line.split())
                continue
            scenario = re.match(r"(?:Scenario|Scenario Outline|Example):\s*(.*)", line)
            if scenario is None:
                if re.match(r"(?:Background|Rule|Feature):", line):
                    one_when()
                    current, whens = None, []
                elif re.match(r"When\b", line):
                    whens.append(index + 1)
                if line and not line.startswith("#"):
                    tags = []
                continue
            one_when()
            current, whens = index + 1, []
            ids: list[str] = [tag[1:] for tag, _ in tags if tag.startswith("@SC-")]
            if len(ids) != 1:
                self.error(path, index + 1, "Scenario-BR-1", "a Scenario carries exactly one `@SC-` tag, its ID")
            else:
                item = Item("Scenario", ids[0], path, index + 1, scenario.group(1) or None)
                statuses: list[tuple[str, int]] = [(tag[1:], line_no) for tag, line_no in tags if tag[1:] in DECIDED]
                if not statuses:
                    self.error(path, index + 1, "SpecificationItem-BR-11", "a Scenario writes its status as a tag, e.g. `@proposed`")
                elif len(statuses) > 1:
                    self.error(path, index + 1, "Scenario-BR-1", "a Scenario carries one status tag")
                if statuses:
                    item.tagged_status, item.tagged_line = statuses[0]
                flags: list[str] = [tag[1:] for tag, _ in tags if tag[1:] in FLAGS]
                if len(flags) > 1:
                    self.error(path, index + 1, "Scenario-BR-7", f"a Scenario has one flag at most, `@verified` in place of `@implemented`; found {', '.join(f'`@{flag}`' for flag in flags)}")
                if flags and item.tagged_status != "approved":
                    self.error(path, index + 1, "Scenario-BR-7", f"only an approved Scenario is flagged; {ids[0]} is {item.tagged_status or 'of no status'}, and `@{flags[0]}`")
                item.flag = flags[-1] if flags else None
                item.upstreams = [Upstream(tag[1:], line_no) for tag, line_no in tags if not tag.startswith("@SC-") and tag != "@nfr" and tag[1:] not in DECIDED and tag[1:] not in FLAGS]
                item.product_level = product_level
                self.items.append(item)
            tags = []
        one_when()

    def qualify(self) -> None:
        # A DesignItem is always qualified by its container, its channel or `ds`, and never makes another item take its qualified ID
        counts: Counter[str] = Counter(item.id for item in self.items if item.kind not in DESIGN and not (self.library_origins is not None and item.file.is_relative_to(self.library_origins)))
        for item in self.items:
            if self.library_origins is not None and item.file.is_relative_to(self.library_origins):
                item.qid = f"{LIBRARY_QUALIFIER}/{item.id}"
            elif item.kind in DESIGN and item.container is not None:
                item.qid = f"{item.container.qid}/{item.id}"
            elif item.kind in LANGUAGE and item.container is not None and counts[item.id] > 1:
                item.qid = f"{item.container.qid}/{item.id}"
            elif item.element is not None and item.element.qid != item.element.id and item.id.startswith(f"{item.element.id}-"):
                # A rule of an element whose ID is qualified is qualified with it, e.g. `ordering/Order-BR-1`
                item.qid = f"{item.element.qid}{item.id[len(item.element.id) :]}"
            else:
                item.qid = item.id
            if (other := self.by_qid.get(item.qid)) is not None:
                self.item_error(item, "SpecificationItem-BR-2", f"qualified ID {item.qid} is not unique; also at {self.rel(other.file)}:{other.line}")
            else:
                self.by_qid[item.qid] = item
        for item in self.items:
            if item.kind in LANGUAGE | DESIGN and item.container is not None:
                self.qualified.setdefault(f"{item.container.qid}/{item.id}", item)

    def of_kind(self, *kinds: str) -> list[Item]:
        return [item for item in self.items if item.kind in kinds]
