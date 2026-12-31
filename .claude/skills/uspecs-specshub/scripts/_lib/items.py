"""The items of a specification, as loaded from its folder, and what is read of their fields."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path

from .format import GROUP, GROUP_HEADING, KIND, PROPOSED, TODO, VARIANT, WHO
from .questions import Question
from .md import Bullet, Doc
from .model import MODEL


@dataclass
class Field:
    value: str
    line: int
    bullet: Bullet


@dataclass
class Upstream:
    id: str
    line: int
    # Whether its label is in backticks, as a LanguageItem is linked, which names no TraceableItem (TraceableItem-BR-1)
    quoted: bool = False
    part: str | None = None
    description: str | None = None
    # The line of its `contradicts`, 0 when it has none, and what it says, a text per contradiction with the source
    contradicts_line: int = 0
    contradicts: list[str] = field(default_factory=lambda: [])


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
    # Its open questions and decisions
    questions: list[Question] = field(default_factory=lambda: [])


@dataclass
class Drawing:
    """A drawing of an InteractionContext: the `html` block of `## Drawing`, with no name, or of a named drawing, a `###` under it, with its name;
    None when the section holds no `html` block; the line of its heading."""

    name: str | None
    html: str | None
    line: int


@dataclass
class Group:
    """A group of the items of a Grouped folder: a `##` header of its _index.md, `Name: description`, or a `###` within one; the keys of the rows of
    its table, the qualified IDs of its items or the names of its `.feature` files; and the lines of its section that are neither, kept as written."""

    heading: str
    line: int
    level: int
    keys: list[str] = field(default_factory=lambda: [])
    other: list[str] = field(default_factory=lambda: [])
    groups: list[Group] = field(default_factory=lambda: [])
    # The first cell of each row of its table, with its line, as written; read into `keys` once the qualified IDs are known
    rows: list[tuple[str, int]] = field(default_factory=lambda: [])


@dataclass
class Index:
    """The _index.md of a folder of item files, with the items of the folder; `kind` None in a folder of several kinds. A Grouped folder also has
    its `.feature` files, if any, which its index lists as items, and its groups (Grouped, Group)."""

    doc: Doc
    kind: str | None
    items: list[Item]
    grouped: bool = False
    features: list[Path] = field(default_factory=lambda: [])
    groups: list[Group] = field(default_factory=lambda: [])


@dataclass(eq=False)
class Item:
    """An item of the specification, or its ProductSpecification."""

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
    # Its open questions and decisions, in its section; a `// TODO` of before 0.35 is in `todos`
    questions: list[Question] = field(default_factory=lambda: [])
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
    # A ReferenceStep: the labels written after its text, as upstreams, which it does not have (ReferenceStep-BR-3)
    cites: list[str] = field(default_factory=lambda: [])
    outcomes: list[OutcomeRef] = field(default_factory=lambda: [])
    # An ActionStep: the labels of the channels it names, those it happens on, none for all of its use case, and their line (ActionStep-BR-12)
    channels: list[str] = field(default_factory=lambda: [])
    channels_line: int = 0
    # An ActionStep: outside the product, the Role it serves on our side, from its combination of actors, and the channel through which its ExternalSystem calls the product
    outside: bool = False
    served: Item | None = None
    via: Item | None = None
    # A rule of an element: the ModelElement whose file holds it, and the labels it links, with their lines
    element: Item | None = None
    mentions: list[tuple[str, int]] = field(default_factory=lambda: [])
    # A Scenario: the status it writes as a tag, e.g. `@proposed`
    tagged_status: str | None = None
    # The line of that tag
    tagged_line: int = 0
    # Its flag, if any, `implemented` or `verified`
    flag: str | None = None
    # An entity grant of an AccessRule, or a channel grant of a Channel: the rule or the channel whose file holds it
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


def group_path(heading: str) -> str:
    """The path of a group, its name in lowercase kebab-case, e.g. `pos` for `## POS: …`, as uspecsui addresses it (Group-BR-3)."""
    title: str = heading.lstrip("#").strip()
    match: re.Match[str] | None = GROUP_HEADING.fullmatch(title)
    return re.sub(r"[^a-z0-9]+", "-", (match.group(1) if match is not None else title).lower()).strip("-")


@dataclass
class Mark:
    """The parts of the text of a `// TODO` mark: who answers it, the kind of its semantic problem, its question, and its proposed answer."""

    who: str | None
    kind: str | None
    question: str
    proposed: str | None


def mark_of(text: str) -> Mark:
    """The parts of the text after `// TODO`, e.g. `([Maxim]): gap: which order type? Proposed: EatIn`; a word that is no `ProblemKind` stays in the
    question."""
    who: re.Match[str] | None = WHO.match(text)
    rest: str = text[who.end() :] if who is not None else text
    kind: re.Match[str] | None = KIND.match(rest)
    if kind is not None and kind.group(1) not in MODEL.enums["ProblemKind"]:
        kind = None
    question, *proposal = PROPOSED.split(rest[kind.end() :] if kind is not None else rest, maxsplit=1)
    return Mark(who.group(1) if who is not None else None, kind.group(1) if kind is not None else None, question, proposal[0] if proposal else None)


def kind_fault(text: str) -> str | None:
    """What is wrong with the kind of a `// TODO` mark, by the text after `// TODO`, who answers it skipped, as a link or not, or None when it has one,
    and a question after it, before its proposed answer (BR-23)."""
    text = re.sub(r"^\s*(?:\([^)]*\))?:?\s*", "", text)
    kinds: str = ", ".join(f"`{kind}`" for kind in sorted(MODEL.enums["ProblemKind"]))
    found: re.Match[str] | None = KIND.match(text)
    if text.strip() in MODEL.enums["ProblemKind"]:
        return f"no question follows `{text.strip()}`"
    if found is None:
        return f"it has none; the kinds are {kinds}"
    if found.group(1) not in MODEL.enums["ProblemKind"]:
        return f"`{found.group(1)}` is none; the kinds are {kinds}"
    return None if PROPOSED.split(text[found.end() :], maxsplit=1)[0].strip() else f"no question follows `{found.group(1)}`"


def todo_texts(lines: list[str]) -> list[str]:
    """The text after each `// TODO` mark in the lines."""
    texts: list[str] = []
    for line in lines:
        for part in line.split(TODO)[1:]:
            texts.append(part.strip(" :") or "open")
    return texts
