"""The items of a specification, and their loading from its folder."""

from __future__ import annotations

import re
from collections import Counter
from collections.abc import Callable
from dataclasses import dataclass, field
from functools import partial
from pathlib import Path

from .format import (
    CHANNEL_DS_FILES, CHANNELS, COMPONENTS, CONTENTS, DECIDED, DESCRIPTIONS, DESIGN, DESIGN_FOLDER, DS, DS_FILES, EXTENSION, GENERATED, GLOSSARY, GROUP, IC, LANGUAGE,
    LEGACY,
    LOWER_KEBAB, NAVIGATION, OUTCOME, OUTCOMES, OUTCOME_LIST, PREFIXED, REFERENCE_STEP, REQUIREMENTS, GRANTS, ROOT_ENTRIES, RULES, SHELL, STEP, SUB_BULLET, TODO, TOPICS,
    TYPE, TYPED, UPSTREAMS, VARIANT,
)
from .md import FIELD_LINE, FIELD_TEXT, LABEL, LINK_LIST, TRAILING_LINKS, Bullet, Doc, Section, first_paragraph, item_head, natural, parse_bullets, parse_doc
from .model import Tracing


@dataclass
class Field:
    value: str
    line: int
    bullet: Bullet


@dataclass
class Upstream:
    id: str
    line: int
    part: str | None = None
    description: str | None = None


@dataclass
class OutcomeRef:
    """An outcome of a step: the label of the Entity it writes, the state it moves into, if any, the fields it writes, if the step names them, and
    `new` or `deleted` when it creates or deletes the Entity."""

    entity: str
    state: str | None
    line: int
    fields: list[str] = field(default_factory=lambda: [])
    change: str | None = None


@dataclass
class Term:
    """A term of the glossary, which is no item: its `###` heading, the `##` section it is under, the line and the anchor of its heading, the lines
    of its entry, and the text after each `// TODO` in them."""

    name: str
    section: str | None
    line: int
    anchor: str
    body: list[str]
    todos: list[str]


@dataclass
class Drawing:
    """A drawing of an InteractionContext: the `html` block of `## Drawing`, with no name, or of a named drawing, a `###` under it, with its name;
    None when the section holds no `html` block; the line of its heading."""

    name: str | None
    html: str | None
    line: int


@dataclass(eq=False)
class Item:
    """An item of the specification, or its Product."""

    kind: str
    id: str
    file: Path
    line: int
    name: str | None = None
    anchor: str | None = None
    container: Item | None = None
    fields: dict[str, Field] = field(default_factory=lambda: {})
    upstreams: list[Upstream] = field(default_factory=lambda: [])
    qid: str = ""
    description: str = ""
    todos: list[str] = field(default_factory=lambda: [])
    home_context: str | None = None
    journey: bool = False
    uc: Item | None = None
    label: str = ""
    path: Item | None = None
    actor: str | None = None
    target: str | None = None
    paths: list[Item] = field(default_factory=lambda: [])
    steps: list[Item] = field(default_factory=lambda: [])
    product_level: bool = False
    outcomes: list[OutcomeRef] = field(default_factory=lambda: [])
    # An ActionStep: outside the product, the Role it serves on our side, from its combination of actors, and the channel through which its ExternalSystem calls the product
    outside: bool = False
    served: Item | None = None
    via: Item | None = None
    # A rule of an element: the ModelElement whose file holds it, and the labels it links, with their lines
    element: Item | None = None
    mentions: list[tuple[str, int]] = field(default_factory=lambda: [])
    # A Scenario: the status it writes as a tag, e.g. `@proposed`
    tagged_status: str | None = None
    # A grant of an AccessRule: the rule whose file holds it
    rule: Item | None = None
    # An InteractionContext: the line of its `## Drawing`, its drawings, the one of `## Drawing` and each named one, a `###` under it, in their order,
    # and the bullets of its `## Parts`
    drawing_line: int = 0
    drawings: list[Drawing] = field(default_factory=lambda: [])
    part_bullets: list[Bullet] = field(default_factory=lambda: [])


def field_value(item: Item, key: str) -> str | None:
    value: Field | None = item.fields.get(key)
    return value.value if value is not None and value.value else None


def variants_of(variation: Item) -> dict[str, str | None]:
    """The variants of a Variation, in the order its `variants` names them, each with the variant it is a region of, if any."""
    found: dict[str, str | None] = {}

    def walk(bullets: list[Bullet], parent: str | None) -> None:
        for bullet in bullets:
            if (entry := VARIANT.fullmatch(bullet.text)) is not None:
                found.setdefault(entry.group(1), parent)
                walk(bullet.children, entry.group(1))

    value: Field | None = variation.fields.get("variants")
    walk(value.bullet.children if value is not None else [], None)
    return found


def groups_of(variation: Item) -> dict[str, list[str]]:
    """The groups of a Variation, each with the variants it lists."""
    value: Field | None = variation.fields.get("groups")
    found: dict[str, list[str]] = {}
    for bullet in value.bullet.children if value is not None else []:
        if (entry := GROUP.fullmatch(bullet.text)) is not None:
            found.setdefault(entry.group(1), [name.strip() for name in entry.group(2).split(",")])
    return found


def todo_texts(lines: list[str]) -> list[str]:
    """The text after each `// TODO` mark in the lines."""
    texts: list[str] = []
    for line in lines:
        for part in line.split(TODO)[1:]:
            texts.append(part.strip(" :") or "open")
    return texts


class Loader:
    """A specshub specification loaded from its folder."""

    def __init__(self, root: Path, tracing: Tracing) -> None:
        self.root: Path = root
        self.tracing: Tracing = tracing
        self.errors: list[tuple[str, int, str, str]] = []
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
        self.indexes: list[tuple[Doc, str | None, list[Item]]] = []
        # Every README.md, with the sentence of the skill that --fix writes after its title when it says nothing of what it holds (BR-28)
        self.readmes: list[tuple[Doc, str | None]] = []
        # The design: the folder of each channel in `design/channels/`, and the shared design system, `design/ds/`, as the containers of their
        # items, which are no items themselves
        self.ui_designs: list[Item] = []
        self.design_system: Item | None = None
        # The design systems of the channels, `<Channel>/ds/`, each contained by the design of its channel
        self.channel_systems: list[Item] = []
        # The glossary, `glossary.md`, if any, and its terms, which are no items
        self.glossary: Doc | None = None
        self.terms: list[Term] = []

    # --- reporting

    def rel(self, path: Path) -> str:
        try:
            return path.relative_to(self.root).as_posix()
        except ValueError:
            return path.as_posix()

    def error(self, path: Path, line: int, rule: str, message: str) -> None:
        """Report a violation of a rule of the skill, named by its ID, e.g. `ActionStep-BR-2`."""
        self.errors.append((self.rel(path), line, rule, message))

    def item_error(self, item: Item, rule: str, message: str) -> None:
        self.error(item.file, item.line, rule, message)

    def report_todos(self) -> list[str]:
        return [
            f"todo: {self.rel(item.file)}:{item.line}: {item.qid}: {len(item.todos)} // TODO"
            for item in self.items
            if item.todos
        ] + [f"todo: {GLOSSARY}:{term.line}: the term {term.name}: {len(term.todos)} // TODO" for term in self.terms if term.todos]

    # --- loading

    def entries(self, folder: Path) -> list[Path]:
        """The files and folders in a folder, in the natural order of their names, so that BR-2 comes before BR-10."""
        return sorted((entry for entry in folder.iterdir() if not entry.name.startswith(".")), key=lambda entry: natural(entry.name))

    def doc(self, path: Path) -> Doc:
        doc: Doc = parse_doc(path)
        self.docs.append(doc)
        return doc

    def load(self) -> None:
        readme: Path = self.root / "README.md"
        if not readme.is_file():
            self.error(self.root, 0, "BR-19", "a specification has a README.md that holds its Product")
            return
        self.load_product(root_doc := self.doc(readme))
        self.listing.append((root_doc, self.root))
        self.readmes.append((root_doc, None))
        for entry in self.entries(self.root):
            if entry.name not in ROOT_ENTRIES:
                self.error(entry, 0, "BR-12", "not part of the format of a specshub specification")
        for name in [*PREFIXED, *TYPED]:
            if (self.root / name).is_dir():
                self.load_topics(self.root / name, name in TOPICS, partial(self.load_kinds_folder, name=name, topics=name in TOPICS))
        if (self.root / "channels").is_dir():
            self.load_item_folder(self.root / "channels", "Channel")
        if (self.root / "variations").is_dir():
            self.load_item_folder(self.root / "variations", "Variation")
        if (self.root / "model").is_dir():
            self.model = Item("Model", "model", self.root / "model" / "README.md", 1, qid="model")
            self.load_topics(self.root / "model", True, partial(self.load_item_folder, kind="ModelElement", topics=True, container=self.model))
        if (self.root / "journeys").is_dir():
            self.load_use_cases(self.root / "journeys", None)
        if (self.root / "contexts").is_dir():
            self.load_contexts(self.root / "contexts")
        if (self.root / DESIGN_FOLDER).is_dir():
            self.load_design(self.root / DESIGN_FOLDER)
        if (self.root / GLOSSARY).is_file():
            self.load_glossary(self.root / GLOSSARY)
        self.qualify()

    def load_glossary(self, path: Path) -> None:
        """`glossary.md`: a `###` per term, each under the `##` section it belongs to; its terms are no items (Glossary-BR-1)."""
        self.glossary = self.doc(path)
        section: str | None = None
        for heading in self.glossary.sections[1:]:
            if heading.level == 2:
                section = heading.title
            elif heading.level == 3:
                body: list[str] = self.glossary.lines[heading.start : heading.end]
                self.terms.append(Term(heading.title, section, heading.line, heading.anchor, body, todo_texts(body)))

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
                self.error(doc.path, child.line, "Upstream-BR-2", "an upstream with a part or a description is a link, with its fields below it")
                continue
            upstream: Upstream = self.upstream(doc, match.group(1), child.line)
            for detail in child.children:
                detail_match = re.fullmatch(r"(part|description): (.+)", detail.text)
                if detail_match is None:
                    self.error(doc.path, detail.line, "Upstream-BR-2", "an upstream has only a `part` and a `description`")
                elif detail_match.group(1) == "part":
                    upstream.part = detail_match.group(2)
                else:
                    upstream.description = detail_match.group(2)
            result.append(upstream)
        if not value and not bullet.children:
            self.error(doc.path, bullet.line, "SpecificationItem-BR-7", "`upstreams` has no value")
        return result

    def upstream(self, doc: Doc, label: str, line: int) -> Upstream:
        if label.startswith("`"):
            self.error(doc.path, line, "TraceableItem-BR-1", f"[{label}] is a LanguageItem; an upstream is a TraceableItem, linked by its ID")
        return Upstream(label.strip("`"), line)

    def load_product(self, doc: Doc) -> None:
        title: Section | None = self.check_title(doc)
        if title is None:
            return
        product = Item("Product", "", doc.path, title.line, title.title)
        self.read_fields(doc, title, product)
        self.product = product
        for section in doc.sections[1:]:
            if not (section.level == 2 and section.title in (CONTENTS, CONTENTS.lower())):
                self.error(doc.path, section.line, "BR-19", f"the root README.md holds the Product and its `## {CONTENTS}`")


    def load_topics(self, folder: Path, topics: bool, load: Callable[[Path], None]) -> None:
        """A folder of the root, read by `load`; with topics, each subfolder too, named in lowercase kebab-case (BR-25)."""
        if folder.parent != self.root and not LOWER_KEBAB.fullmatch(folder.name):
            self.error(folder, 0, "BR-25", "a topic is named in lowercase kebab-case")
        load(folder)
        for entry in self.entries(folder) if topics else []:
            if entry.is_dir():
                self.load_topics(entry, topics, load)

    def load_item_folder(self, folder: Path, kind: str, topics: bool = False, container: Item | None = None) -> None:
        """A collection of one kind: a file per item, named by its ID, and a README.md that indexes them."""
        items: list[Item] = []
        for entry in self.entries(folder):
            if entry.name == "README.md" or (topics and entry.is_dir()):
                continue
            if entry.is_file() and entry.suffix == ".md":
                if (item := self.load_item_file(self.doc(entry), kind, container)) is not None:
                    items.append(item)
            else:
                self.error(entry, 0, "BR-12", f"`{folder.name}/` holds its README.md and a file per item" + (", and the folders of its topics" if topics else ""))
        self.register_index(folder, kind, items)

    def load_kinds_folder(self, folder: Path, name: str, topics: bool) -> None:
        """A folder of several kinds, `name` at the root, or one of its topics: a file per item, whose kind the prefix of its ID tells, or
        its `type` (BR-24), and in `verification/`, the `.feature` files of Scenarios; and a README.md that indexes them, by kind."""
        items: list[Item] = []
        prefixes: dict[str, str] = PREFIXED.get(name, {})
        for entry in self.entries(folder):
            if entry.name == "README.md" or (topics and entry.is_dir()):
                continue
            if name == "verification" and entry.is_file() and entry.suffix == ".feature":
                self.load_feature(entry, True)
            elif entry.is_file() and entry.suffix == ".md" and (name in TYPED or entry.stem.split("-")[0] in prefixes):
                kind: str = TYPED[name][0] if name in TYPED else prefixes[entry.stem.split("-")[0]]
                if (item := self.load_item_file(self.doc(entry), kind)) is not None:
                    if name in TYPED:
                        item.kind = self.typed(item, TYPED[name][1]) or kind
                    items.append(item)
            else:
                kinds: str = ", ".join(f"`{prefix}-`" for prefix in prefixes)
                self.error(entry, 0, "BR-12", f"`{folder.name}/` holds its README.md, a file per item" + (f" whose ID starts with {kinds}" if prefixes else "") + (", the `.feature` files of Scenarios" if name == "verification" else "") + (", and the folders of its topics" if topics else ""))
        self.register_index(folder, None, items)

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
        for section in doc.sections[1:]:
            if section.level == 2:
                in_drawing = kind == "InteractionContext" and section.title == "Drawing"
            if kind == "InteractionContext" and section.level == 2 and section.title in ("Drawing", "Parts"):
                self.read_design_section(doc, section, item)
            elif in_drawing and section.level == 3:
                self.read_design_section(doc, section, item)
            elif kind == "ModelElement" and not in_rules and section.level == 2 and section.title == RULES:
                in_rules = True
            elif in_rules and section.level == 3:
                rule: Item = self.make_item(doc, section, "BusinessRule")
                rule.element = item
                rule.mentions = [(label, line) for label, line in doc.labels if section.line <= line <= section.end]
            elif kind == "AccessRule" and not in_grants and section.level == 2 and section.title == GRANTS:
                in_grants = True
            elif in_grants and section.level == 3:
                grant: Item = self.make_item(doc, section, "Grant")
                grant.rule = item
            else:
                self.error(doc.path, section.line, "BR-16", f"the file of an item holds its title, its description, its fields, and its body; a ModelElement adds `## {RULES}`, a `###` rule each, an AccessRule `## {GRANTS}`, a `###` grant each, and an InteractionContext `## Drawing`, with a `###` per named drawing when it has them, and `## Parts`")
        if kind == "AccessRule" and not in_grants:
            self.error(doc.path, title.line, "AccessRule-BR-1", f"an AccessRule holds `## {GRANTS}`, with a `###` grant each")
        return item

    def default_description(self, folder: Path) -> str | None:
        """The sentence of the skill for the README.md of a folder of a fixed kind, of the root, of a context, or of the design; none for a topic (BR-28)."""
        parts: tuple[str, ...] = folder.relative_to(self.root).parts
        if len(parts) == 1:
            return DESCRIPTIONS.get(parts[0])
        if len(parts) == 3 and parts[0] == "contexts":
            return DESCRIPTIONS.get(f"context {parts[2]}")
        if parts[:2] == (DESIGN_FOLDER, DS):
            return DESCRIPTIONS["design ds"] if len(parts) == 2 else DESCRIPTIONS["design components"] if parts[2:] == (COMPONENTS,) else None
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

    # --- the design

    def content_readme(self, folder: Path) -> None:
        """The README.md of a folder of the design that lists what it holds: its title, the sentence of what it holds, a body, and `## Contents`."""
        readme: Path = folder / "README.md"
        if not readme.is_file():
            self.error(folder, 0, "BR-11", "every folder has a README.md")
            return
        doc: Doc = self.doc(readme)
        self.check_title(doc)
        self.listing.append((doc, folder))
        self.readmes.append((doc, self.default_description(folder)))
        for section in doc.sections[1:]:
            if not (section.level == 2 and section.title in (CONTENTS, CONTENTS.lower())):
                self.error(doc.path, section.line, "BR-15", f"this README.md holds its title, the sentence of what its folder holds, a body, and `## {CONTENTS}`")

    def load_design(self, folder: Path) -> None:
        """`design/`: its README.md, the design system that the channels share, `ds/`, and `channels/`."""
        self.content_readme(folder)
        for entry in self.entries(folder):
            if entry.name == DS and entry.is_dir():
                self.load_design_system(entry)
            elif entry.name == CHANNELS and entry.is_dir():
                self.load_channel_designs(entry)
            elif entry.name != "README.md":
                self.error(entry, 0, "BR-12", f"`{DESIGN_FOLDER}/` holds its README.md, `{DS}/`, and `{CHANNELS}/`")

    def load_channel_designs(self, folder: Path) -> None:
        """`design/channels/`: its README.md, and a folder per channel."""
        self.content_readme(folder)
        for entry in self.entries(folder):
            if entry.is_dir():
                self.load_ui_design(entry)
            elif entry.name != "README.md":
                self.error(entry, 0, "BR-12", f"`{CHANNELS}/` of the design holds its README.md and a folder per channel")

    def load_design_system(self, folder: Path, channel: Item | None = None) -> None:
        """A design system: its README.md, its files, and `components/`, a file per Component; the shared one, `design/ds/`, with the foundations
        and the tokens, its components qualified by `ds`, or the one of a channel, `<Channel>/ds/`, its components qualified by the channel."""
        system = Item("DesignSystem", DS, folder / "README.md", 1, container=channel, qid=channel.id if channel is not None else DS)
        if channel is None:
            self.design_system = system
        else:
            self.channel_systems.append(system)
        files: dict[str, str] = DS_FILES if channel is None else CHANNEL_DS_FILES
        self.content_readme(folder)
        for entry in self.entries(folder):
            if entry.name == COMPONENTS and entry.is_dir():
                self.load_item_folder(entry, "Component", container=system)
            elif entry.name not in ("README.md", *files) or not entry.is_file():
                where: str = f"`{DS}/`" if channel is None else f"`{channel.id}/{DS}/`"
                self.error(entry, 0, "BR-12", f"{where} holds its README.md, {', '.join(f'`{name}`' for name in files)}, and `{COMPONENTS}/`")

    def load_ui_design(self, folder: Path) -> None:
        """The folder of a channel in `design/channels/`: its Shell, its navigation map, which --fix writes, its design system, `ds/`, its
        interaction contexts, `ic/`, a file each with the page that --fix writes, and a README.md that indexes its Shell."""
        design = Item("UIDesign", folder.name, folder / "README.md", 1, qid=folder.name)
        self.ui_designs.append(design)
        items: list[Item] = []
        for entry in self.entries(folder):
            # A page here other than the navigation map is stale, which the check of the pages reports, and --fix removes
            if entry.name == "README.md" or (entry.is_file() and entry.suffix == ".html"):
                continue
            if entry.name == f"{SHELL}.md" and entry.is_file():
                if (item := self.load_item_file(self.doc(entry), SHELL, design)) is not None:
                    items.append(item)
            elif entry.name == DS and entry.is_dir():
                self.load_design_system(entry, design)
            elif entry.name == IC and entry.is_dir():
                self.load_interaction_contexts(entry, design)
            else:
                self.error(entry, 0, "BR-12", f"the folder of a channel holds its README.md, its {SHELL}.md, its navigation map, `{NAVIGATION}`, its design system, `{DS}/`, and its interaction contexts, `{IC}/`")
        self.register_index(folder, None, items)

    def load_interaction_contexts(self, folder: Path, design: Item) -> None:
        """`ic/` of a channel: a file per InteractionContext, qualified by the channel, the page of each that --fix writes, and a README.md that
        indexes them."""
        items: list[Item] = []
        for entry in self.entries(folder):
            if entry.name == "README.md" or (entry.is_file() and entry.suffix == ".html"):
                continue
            if entry.is_file() and entry.suffix == ".md":
                if (item := self.load_item_file(self.doc(entry), "InteractionContext", design)) is not None:
                    items.append(item)
            else:
                self.error(entry, 0, "BR-12", f"`{IC}/` of a channel holds its README.md, a file per interaction context, and the pages that check.py --fix writes")
        self.register_index(folder, "InteractionContext", items)

    def register_index(self, folder: Path, kind: str | None, items: list[Item]) -> None:
        """The README.md of a folder of item files: its title, a body, `## contents`, and the `## items` the checker writes, or, in a folder
        of several kinds, `kind` None, a section per kind."""
        readme: Path = folder / "README.md"
        if not readme.is_file():
            self.error(folder, 0, "BR-11", "every folder has a README.md")
            return
        doc: Doc = self.doc(readme)
        self.check_title(doc)
        self.readmes.append((doc, self.default_description(folder)))
        for section in doc.sections[1:]:
            if not (section.level == 2 and section.title in GENERATED | LEGACY):
                self.error(doc.path, section.line, "BR-15", f"this README.md holds its title, a body, `## {CONTENTS}`, and the sections of its items that the checker writes; each item has a file of its own")
        self.indexes.append((doc, kind, items))
        self.listing.append((doc, folder))

    def load_features(self, folder: Path) -> None:
        """The `verification/` of a context: the `.feature` files of its Scenarios, which its `## contents` lists."""
        for entry in self.entries(folder):
            if entry.is_file() and entry.suffix == ".feature":
                self.load_feature(entry, False)
            elif entry.name != "README.md":
                self.error(entry, 0, "BR-12", "the `verification/` of a context holds its README.md and the `.feature` files of Scenarios")
        self.register_index(folder, "Scenario", [])

    def load_feature(self, path: Path, product_level: bool) -> None:
        tags: list[tuple[str, int]] = []
        for index, raw in enumerate(path.read_text(encoding="utf-8").splitlines()):
            line: str = raw.strip()
            if line.startswith("@"):
                tags.extend((tag, index + 1) for tag in line.split())
                continue
            scenario = re.match(r"(?:Scenario|Scenario Outline|Example):\s*(.*)", line)
            if scenario is None:
                if line and not line.startswith("#"):
                    tags = []
                continue
            ids: list[str] = [tag[1:] for tag, _ in tags if tag.startswith("@SC-")]
            if len(ids) != 1:
                self.error(path, index + 1, "Scenario-BR-1", "a Scenario carries exactly one `@SC-` tag, its ID")
            else:
                item = Item("Scenario", ids[0], path, index + 1, scenario.group(1) or None)
                statuses: list[str] = [tag[1:] for tag, _ in tags if tag[1:] in DECIDED]
                if not statuses:
                    self.error(path, index + 1, "SpecificationItem-BR-11", "a Scenario writes its status as a tag, e.g. `@proposed`")
                elif len(statuses) > 1:
                    self.error(path, index + 1, "Scenario-BR-1", "a Scenario carries one status tag")
                item.tagged_status = statuses[0] if statuses else None
                item.upstreams = [Upstream(tag[1:], line_no) for tag, line_no in tags if not tag.startswith("@SC-") and tag != "@nfr" and tag[1:] not in DECIDED]
                item.product_level = product_level
                self.items.append(item)
            tags = []

    def load_use_cases(self, folder: Path, context: str | None) -> None:
        ids: set[str] = set()
        for entry in self.entries(folder):
            if entry.name == "README.md":
                continue
            if entry.is_file() and entry.suffix == ".md":
                if (use_case := self.load_use_case(self.doc(entry), context)) is not None:
                    ids.add(use_case.id)
            else:
                self.error(entry, 0, "BR-12", "a folder of use cases holds its README.md and a file per use case")
        self.register_index(folder, "UC", [item for item in self.items if item.kind == "UC" and item.id in ids and item.file.parent == folder])

    def load_contexts(self, folder: Path) -> None:
        """`contexts/`: a folder per Context, and a README.md that indexes them."""
        names: set[str] = set()
        for entry in self.entries(folder):
            if entry.name == "README.md":
                continue
            if entry.is_dir():
                names.add(entry.name)
                self.load_context(entry)
            else:
                self.error(entry, 0, "BR-12", f"`{folder.name}/` holds its README.md and a folder per Context")
        self.check_index(folder, names)

    def load_context(self, folder: Path) -> None:
        """The folder of a Context."""
        if not (folder / "README.md").is_file():
            self.error(folder, 0, "BR-11", "every folder has a README.md")
            return
        doc: Doc = self.doc(folder / "README.md")
        self.listing.append((doc, folder))
        self.readmes.append((doc, None))
        title: Section | None = self.check_title(doc)
        if title is None:
            return
        if title.title != folder.name:
            self.error(doc.path, title.line, "Context-BR-1", "the title of a context is its ID, the name of its folder")
        context = Item("Context", folder.name, doc.path, title.line)
        self.read_fields(doc, title, context)
        context.todos = todo_texts(doc.lines[: title.end])
        self.items.append(context)
        for section in doc.sections[1:]:
            if not (section.level == 2 and section.title in (CONTENTS, CONTENTS.lower())):
                self.error(doc.path, section.line, "BR-15", f"the README.md of a Context holds it and its `## {CONTENTS}`; its ModelElements are files in `model/`")
        for entry in self.entries(folder):
            if entry.name == "README.md":
                continue
            if entry.name == "model" and entry.is_dir():
                self.load_item_folder(entry, "ModelElement", container=context)
            elif entry.name == "uc" and entry.is_dir():
                self.load_use_cases(entry, folder.name)
            elif entry.name == "verification" and entry.is_dir():
                self.load_features(entry)
            else:
                self.error(entry, 0, "BR-12", "a context folder holds its README.md, `model/`, `uc/`, and `verification/`")

    def load_use_case(self, doc: Doc, context: str | None) -> Item | None:
        title: Section | None = self.check_title(doc)
        if title is None:
            return None
        uc_id, name = self.split_title(doc, title)
        use_case = Item("UC", uc_id, doc.path, title.line, name)
        use_case.home_context = context
        use_case.journey = context is None
        self.read_fields(doc, title, use_case)
        use_case.todos = todo_texts(doc.lines[: title.end])
        self.items.append(use_case)
        if doc.path.stem != uc_id:
            self.error(doc.path, title.line, "BR-13", "a use case file is named by the ID of its use case")
        in_requirements: bool = False
        for section in doc.sections[1:]:
            if section.level == 2 and section.title == REQUIREMENTS:
                in_requirements = True
            elif section.level == 2:
                in_requirements = False
                self.load_path(doc, section, use_case)
            elif section.level == 3 and in_requirements:
                requirement: Item = self.make_item(doc, section, "UCRequirement")
                requirement.uc = use_case
            else:
                self.error(doc.path, section.line, "UseCase-BR-8", f"a use case has `##` paths and `## {REQUIREMENTS}` with `###` UCRequirements")
        return use_case

    def load_path(self, doc: Doc, section: Section, use_case: Item) -> None:
        core: str = section.title
        labels: list[str] = []
        if trailing := TRAILING_LINKS.fullmatch(section.title):
            core = trailing.group(1)
            labels = LABEL.findall(trailing.group(2))
        if core == "main":
            label, condition = "main", None
        elif extension := EXTENSION.fullmatch(core):
            label, condition = extension.group(1), extension.group(2)
        else:
            self.error(doc.path, section.line, "Path-BR-1", "a path heading is `main`, or `<label>. <condition>`")
            return
        path = Item("Path", f"{use_case.id}-{label}", doc.path, section.line, condition, section.anchor)
        path.uc = use_case
        path.label = label
        path.upstreams = [self.upstream(doc, item_label, section.line) for item_label in labels]
        path.todos = todo_texts(doc.lines[section.start - 1 : section.end])
        use_case.paths.append(path)
        self.items.append(path)
        expected: int = 1
        current: Item | None = None
        for index in range(section.start, section.end):
            line: str = doc.lines[index]
            if step := STEP.fullmatch(line):
                number: int = int(step.group(1))
                if number != expected:
                    self.error(doc.path, index + 1, "Path-BR-3", f"the steps of a path are numbered from 1; expected {expected}")
                expected = number + 1
                current = self.load_step(doc, index + 1, step.group(2), path, str(number) if label == "main" else f"{label}{number}")
            elif current is not None and (sub := SUB_BULLET.fullmatch(line)):
                self.read_outcomes(doc, index + 1, sub.group(1), current)
            elif field_match := FIELD_LINE.fullmatch(line):
                text_match = FIELD_TEXT.fullmatch(field_match.group(0)[2:])
                if text_match is not None:
                    path.fields[text_match.group(1)] = Field((text_match.group(2) or "").strip(), index + 1, Bullet(line[2:], index + 1))

    def read_outcomes(self, doc: Doc, line: int, text: str, step: Item) -> None:
        """The `- outcomes:` sub-bullet of an ActionStep: links to Entities, each with `new` or `deleted`, its fields, and its state in backticks, if any."""
        match = OUTCOMES.fullmatch(text)
        if match is None or step.kind != "ActionStep":
            self.error(doc.path, line, "Outcome-BR-1", "the only sub-bullet of a step is `- outcomes:`, under an ActionStep")
            return
        if step.outcomes:
            self.error(doc.path, line, "Outcome-BR-1", "a step has one `- outcomes:`")
            return
        value: str = (match.group(1) or "").strip()
        if not OUTCOME_LIST.fullmatch(value):
            self.error(doc.path, line, "Outcome-BR-1", "`- outcomes:` is links to Entities separated by commas, each with `new` or `deleted` before it when it creates or deletes, its field after a dot, or two or more in parentheses after a dot, and its state in backticks, if any")
            return
        step.outcomes = [
            OutcomeRef(
                f"`{outcome.group(2)}`", outcome.group(5), line, [outcome.group(3)] if outcome.group(3) else (outcome.group(4) or "").split(", ") if outcome.group(4) else [],
                outcome.group(1),
            )
            for outcome in OUTCOME.finditer(value)
        ]

    def load_step(self, doc: Doc, line: int, text: str, path: Item, label: str) -> Item:
        use_case: Item | None = path.uc
        assert use_case is not None
        step_id: str = f"{use_case.id}-{label}"
        if reference := REFERENCE_STEP.fullmatch(text):
            step = Item("ReferenceStep", step_id, doc.path, line, reference.group(2))
            step.target = reference.group(1)
            if TRAILING_LINKS.fullmatch(text):
                self.error(doc.path, line, "ReferenceStep-BR-3", "a ReferenceStep has no upstreams")
        else:
            body: str = text
            if trailing := TRAILING_LINKS.fullmatch(text):
                body = trailing.group(1)
            step = Item("ActionStep", step_id, doc.path, line, body)
            if trailing is not None:
                step.upstreams = [self.upstream(doc, item_label, line) for item_label in LABEL.findall(trailing.group(2))]
            if actor := re.match(r"\[`([^`]+)`\] ", body):
                step.actor = actor.group(1)
            elif body.startswith("System "):
                step.actor = "System"
            else:
                self.error(doc.path, line, "ActionStep-BR-2", "an ActionStep starts with its actor: a linked Actor, or `System`")
        step.uc = use_case
        step.path = path
        step.label = label
        path.steps.append(step)
        self.items.append(step)
        return step

    def check_index(self, folder: Path, expected: set[str]) -> None:
        """The README.md of `contexts/`: a bullet per context, which links it."""
        readme: Path = folder / "README.md"
        if not readme.is_file():
            self.error(folder, 0, "BR-11", "every folder has a README.md")
            return
        doc: Doc = self.doc(readme)
        self.check_title(doc)
        self.readmes.append((doc, DESCRIPTIONS["contexts"]))
        listed: list[str] = [label.strip("`") for label, _ in doc.labels if label.startswith("`")]
        for name in sorted(expected - set(listed)):
            self.error(readme, 1, "BR-17", f"the index does not list {name}")
        for name in sorted(set(listed) - expected):
            self.error(readme, 1, "BR-17", f"the index lists {name}, which is not in its folder")
        for name, count in Counter(listed).items():
            if count > 1:
                self.error(readme, 1, "BR-17", f"the index lists {name} more than once")

    def qualify(self) -> None:
        # A DesignItem is always qualified by its container, its channel or `ds`, and never makes another item take its qualified ID
        counts: Counter[str] = Counter(item.id for item in self.items if item.kind not in DESIGN)
        for item in self.items:
            if item.kind in DESIGN and item.container is not None:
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
