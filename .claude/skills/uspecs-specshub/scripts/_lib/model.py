"""The MetaModel of the skill: the Tracing graph, and the enum types and the fields of each kind, read from the files of `metamodel/`."""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path

from .md import Doc, Section, parse_doc, table_cells

SKILL_DIR: Path = Path(__file__).resolve().parent.parent.parent
# The file of the rule whose graph is Tracing
TRACING_RULE: Path = SKILL_DIR / "metamodel" / "TraceableItem.md"
ENUM_TYPES: str = "EnumTypes.md"
# The kind of item that uspecs.py gives an element of the MetaModel, when the two names differ
KIND_OF_ELEMENT: dict[str, str] = {"UseCase": "UC"}
ELEMENT_OF_KIND: dict[str, str] = {kind: element for element, kind in KIND_OF_ELEMENT.items()}
# The words of the description of an element that make it abstract, an element with no instance of its own
ABSTRACT: re.Pattern[str] = re.compile(r"\bIt is abstract\b")
# The structures that a field holds, written as sub-bullets or links, and how uspecs.py checks them
STRUCTURES: dict[str, str] = {
    "Upstream": "upstreams", "Attribute": "attributes", "Value": "names", "Transition": "transitions", "Variant": "variants", "Group": "groups", "Scope": "scope",
    "Condition": "conditions",
    "EntityRef": "entities", "Start": "starts",
}
# The links of Tracing that are not written as upstreams: the use case of a ReferenceStep, and the steps that an InteractionContext supports
NOT_UPSTREAMS: frozenset[str] = frozenset({"references", "supported by"})


@dataclass
class Tracing:
    """The kinds of the Tracing diagram, and its labeled arrows."""

    parents: dict[str, str]
    arrows: list[tuple[str, str, str]]

    def is_a(self, kind: str, cls: str) -> bool:
        current: str | None = kind
        while current is not None:
            if current == cls:
                return True
            current = self.parents.get(current)
        return False

    def link_type(self, up: str, down: str) -> str | None:
        for source, label, target in self.arrows:
            if label not in NOT_UPSTREAMS and self.is_a(up, source) and self.is_a(down, target):
                return label
        return None


def tracing_graph(rule_file: Path) -> str:
    """The Mermaid graph of Tracing, in TraceableItem-BR-2."""
    text: str = rule_file.read_text(encoding="utf-8")
    match = re.search(r"^### TraceableItem-BR-2: .*?```mermaid\n(.*?)```", text, re.S | re.M)
    if match is None:
        raise SystemExit(f"no Tracing graph in TraceableItem-BR-2 of {rule_file}")
    return match.group(1)


def load_tracing(rule_file: Path) -> Tracing:
    """Read the kinds and the arrows of the Tracing graph of the MetaModel."""
    parents: dict[str, str] = {}
    arrows: list[tuple[str, str, str]] = []
    stack: list[str] = []
    for raw in tracing_graph(rule_file).splitlines():
        line: str = raw.strip()
        if not line or line.startswith("graph "):
            continue
        if line.startswith("subgraph "):
            name: str = line.split()[1]
            if stack:
                parents[name] = stack[-1]
            stack.append(name)
        elif line == "end":
            stack.pop()
        elif arrow := re.fullmatch(r"(\w+) -->\|([^|]+)\| (\w+)", line):
            arrows.append((arrow.group(1), arrow.group(2), arrow.group(3)))
        elif re.fullmatch(r"\w+", line) and stack:
            parents[line] = stack[-1]
    return Tracing(parents, arrows)


@dataclass
class FieldRow:
    """A row of the table of fields of an element: the field, its type, where it is written, and its marks."""

    name: str
    type: str | None
    written: str
    optional: bool
    derived: bool


@dataclass
class Model:
    """What uspecs.py reads from the MetaModel: the enum types, the fields of each kind of item, the element that each element extends, the
    abstract elements, and all the rows of each element, inherited ones included, to read a field written `class`, or narrowed by a type."""

    enums: dict[str, frozenset[str]]
    fields: dict[str, dict[str, str]]
    required: dict[str, frozenset[str]]
    derived: dict[str, frozenset[str]]
    parents: dict[str, str]
    abstract: frozenset[str]
    rows: dict[str, dict[str, FieldRow]]

    def is_a(self, kind: str, element: str) -> bool:
        """Whether a kind of item, or an element, is the element or extends it, e.g. HTMLInteractionContext an InteractionContext."""
        current: str | None = ELEMENT_OF_KIND.get(kind, kind)
        wanted: str = ELEMENT_OF_KIND.get(element, element)
        while current is not None:
            if current == wanted:
                return True
            current = self.parents.get(current)
        return False

    def concrete(self, base: str) -> list[str]:
        """The concrete elements that are the base or extend it, by name, e.g. UIChannelDesign under ChannelDesign."""
        return sorted(element for element in self.rows if element not in self.abstract and self.is_a(element, base))

    def class_of(self, name: str, base: str) -> str | None:
        """Why a name that a file writes in `- type:` is no concrete element that extends a base, or None when it is one (BR-24)."""
        if name not in self.rows:
            return f"`{name}` is no class of the MetaModel; the classes are {', '.join(self.concrete(base)) or 'none'}"
        if not self.is_a(name, base):
            return f"`{name}` does not extend {base}; the classes are {', '.join(self.concrete(base))}"
        if name in self.abstract:
            return f"`{name}` is abstract; the classes under it are {', '.join(self.concrete(name)) or 'none'}"
        return None

    def held(self, element: str, field: str) -> str | None:
        """The element that a field of an element holds, as its table writes its type, inherited or narrowed, e.g. `HTMLComponent` for the
        `components: Grouped<HTMLComponent>` of an HTMLDesignSystem, or `HTMLInteractionContext` for its `supports`, written `class`."""
        row: FieldRow | None = self.rows.get(element, {}).get(field)
        found: re.Match[str] | None = re.search(r"(\w+)[+*]?>?$", (row.type or "").strip()) if row is not None else None
        return found.group(1) if found is not None else None


def field_spec(type_text: str | None, enums: dict[str, frozenset[str]]) -> str:
    """The type of a field as uspecs.py checks it: text, enum:<Enum>, enums:<Enum>, ref:<Kinds>, refs:<Kinds>, or a structure."""
    if not type_text:
        return "text"
    base: str = type_text.strip()
    many: bool = base.endswith(("+", "*"))
    alternatives: list[str] = [part.strip() for part in base.rstrip("+*").strip("()").split("|")]
    if len(alternatives) == 1 and alternatives[0] in enums:
        return ("enums:" if many else "enum:") + alternatives[0]
    if len(alternatives) == 1 and alternatives[0] in STRUCTURES:
        return STRUCTURES[alternatives[0]]
    return ("refs:" if many else "ref:") + "|".join(KIND_OF_ELEMENT.get(name, name) for name in alternatives)


def load_model(model: Path) -> Model:
    """Read the enum types and the tables of fields of the elements, and give each kind its fields, inherited ones included."""
    enums: dict[str, frozenset[str]] = {}
    for line in (model / ENUM_TYPES).read_text(encoding="utf-8").splitlines():
        if match := re.fullmatch(r"- `(\w+)`: (.+)", line):
            enums[match.group(1)] = frozenset(re.findall(r"`([a-z_]+)`", match.group(2)))
    parents: dict[str, str] = {}
    rows: dict[str, list[FieldRow]] = {}
    abstract: set[str] = set()
    for path in sorted(model.glob("*.md")):
        if path.name in ("README.md", ENUM_TYPES):
            continue
        doc: Doc = parse_doc(path)
        element: str = path.stem
        rows[element] = []
        # The description, before the first `##`, says whether the element is abstract
        head: list[str] = doc.lines[: doc.sections[1].line - 1] if len(doc.sections) > 1 else doc.lines
        if ABSTRACT.search(" ".join(head)):
            abstract.add(element)
        for line in doc.lines:
            if extends := re.fullmatch(r"- extends: \[(\w+)\]\(\w+\.md\)", line):
                parents[element] = extends.group(1)
        fields: Section | None = next((section for section in doc.sections if section.level == 2 and section.title == "Fields"), None)
        if fields is None:
            continue
        table_rows: list[str] = [line for line in doc.lines[fields.start : fields.end] if line.startswith("|")]
        for line in table_rows[2:]:
            cells: list[str] = table_cells(line)
            # A field, or the lifecycle of an Entity, `transitions of <field>`, whose name has the field it moves
            cell = re.fullmatch(r"`(transitions of <[a-z_]+>|[a-z_]+)(?:: ([^`]+))?`\s*(?:\((optional|derived)\))?", cells[0])
            if cell is None:
                raise SystemExit(f"{path}: a field is `name` or `name: Type`, then (optional) or (derived): {cells[0]}")
            rows[element].append(FieldRow(cell.group(1), cell.group(2), cells[1], cell.group(3) == "optional", cell.group(3) == "derived"))

    def effective(element: str) -> dict[str, FieldRow]:
        inherited: dict[str, FieldRow] = effective(parents[element]) if element in parents else {}
        return {**inherited, **{row.name: row for row in rows.get(element, [])}}

    fields_of: dict[str, dict[str, str]] = {}
    required: dict[str, frozenset[str]] = {}
    derived: dict[str, frozenset[str]] = {}
    all_rows: dict[str, dict[str, FieldRow]] = {}
    for element in rows:
        kind: str = KIND_OF_ELEMENT.get(element, element)
        own: dict[str, FieldRow] = effective(element)
        all_rows[element] = own
        bullets: list[FieldRow] = [row for row in own.values() if row.written == "bullet" and not row.derived]
        fields_of[kind] = {row.name: field_spec(row.type, enums) for row in bullets}
        required[kind] = frozenset(row.name for row in bullets if not row.optional and not (row.type or "").endswith("*"))
        derived[kind] = frozenset(row.name for row in own.values() if row.derived)
    return Model(enums, fields_of, required, derived, parents, frozenset(abstract), all_rows)

def version_key(version: str) -> tuple[int, ...]:
    """A version of the specification format, `major.minor`, as numbers to compare."""
    return tuple(int(part) for part in version.split("."))


def changes_since(version: str, changelog: Path) -> list[str]:
    """The changes of the format after a version, from the changelog of the skill: the bullets of each `## major.minor` newer than it, the newest first."""
    changes: list[str] = []
    newer: bool = False
    for line in changelog.read_text(encoding="utf-8").splitlines() if changelog.is_file() else []:
        if heading := re.fullmatch(r"## (\d+\.\d+)\s*", line):
            newer = version_key(heading.group(1)) > version_key(version)
        elif newer and line.startswith("- "):
            changes.append(line[2:])
    return changes


# The fields of each kind and their types: text, enum:<Enum>, ref:<Kind|Kind>, refs:<Kind|Kind>, owner, or a structure
MODEL: Model = load_model(SKILL_DIR / "metamodel")
# The version of the specification format that the skill writes, `specshub` in the frontmatter of SKILL.md, and its changelog
SPECSHUB: str = parse_doc(SKILL_DIR / "SKILL.md").frontmatter.get("specshub", "")
CHANGELOG: Path = SKILL_DIR / "CHANGELOG.md"
ENUMS: dict[str, frozenset[str]] = MODEL.enums
FIELDS: dict[str, dict[str, str]] = MODEL.fields
REQUIRED: dict[str, frozenset[str]] = MODEL.required
DERIVED: dict[str, frozenset[str]] = MODEL.derived
