"""The checks of a specification, each naming the rule of the skill it checks."""

from __future__ import annotations

import re
from collections import Counter
from dataclasses import dataclass, field
from itertools import combinations, product
from pathlib import Path
from typing import TypeGuard

from .fix import Fixer
from .format import (
    FIX_COMMAND,
    ACTORS, ALL, APPLIES_IN, APPLIES_WHEN, ATTRIBUTE, CHANNEL_ACTORS, CHANNEL_GRANTS, WHEN, BUILT_IN, CELL_ANY, CELL_QUANTIFIED, CELL_VALUES, COMPUTED_BY, CONDITION, CONTENTS, DECIDED, DESIGN, ELEMENT_TYPES,
    ENTITY_REF, ENTITY_REFS, EXPOSES, FIRST_LABEL, FIRST_ROW, GENERATED, GROUP, ITEMS, GLOSSARY, GLOSSARY_PRODUCT, GLOSSARY_TITLE, LANGUAGE, LEADING_LABELS, LEGACY, LIFECYCLE, LOWER_KEBAB, MAX_CASES,
    NAME_REQUIRED, OPERATIONS, ORIGINS, PASCAL, PLAIN_WORD, PREFIXES, RENAMED_FIELDS, ROLES, SCOPE, SCOPE_VALUE, STATED, STATE_FIELDS, STATE_WORD, STATUS, SYSTEM, TABLE_HEAD,
    TRACEABLE, TRANSITION, TRANSITIONS_OF, TYPE, UC_PARTS, UPPER_KEBAB, UPSTREAMS, VARIANT, VERIFIED, WHO,
)
from .load import Field, Item, OutcomeRef, field_value, groups_of, variants_of
from .md import LABEL, LINK_LIST, Bullet, Doc, Section, parse_doc, table_cells
from .model import CHANGELOG, DERIVED, ENUMS, FIELDS, REQUIRED, SPECSHUB, changes_since, version_key


# The entry of a term that is a link alone, `[Deliverable](../skill/glossary.md#deliverable)`
EXTERNAL_ENTRY: re.Pattern[str] = re.compile(r"\[[^\]]+\]\(([^)\s]+)\)")


def glossary_key(name: str) -> str:
    """A term or the name of an item as the glossary compares them: lowercase, with no spaces, hyphens, or underscores."""
    return re.sub(r"[\s_-]", "", name).lower()


@dataclass
class Mask:
    """A grant as a mask: who it is for, whether it is a default, what it covers and leaves out, each Entity with its fields or none for all, and its
    operations."""

    grant: Item
    actors: list[Item]
    broad: bool
    covered: list[tuple[Item, list[str] | None]]
    excluded: list[tuple[Item, list[str] | None]]
    operations: set[str]


@dataclass
class Column:
    """A condition of a decision table: the path of the field it tests, the values that field holds, none when they cannot be listed, whether it
    is a collection, whose cells start with `all`, `any`, or `none`, of one or more items, and whether a field of one value may have none."""

    path: str
    values: list[str] | None
    many: bool = False
    at_least_one: bool = True
    optional: bool = False


@dataclass
class DecisionTable:
    """The decision table of a rule that computes a field: its conditions, each None when it is no field of an element, its rows, each its line,
    its cells of the conditions, and its outcome, whether its first row that matches gives the outcome, and what is wrong with it."""

    line: int
    columns: list[Column | None]
    rows: list[tuple[int, list[str], str]]
    first_row: bool
    problems: list[tuple[int, str]] = field(default_factory=lambda: [])


class Checker(Fixer):
    """The checks of a specification."""

    def check_version(self) -> bool:
        """The version of the format that the root index names in its frontmatter, `specshub`, against the one the skill writes (BR-29); False
        when the specification is newer than the skill, which then checks nothing more."""
        for doc in self.docs:
            if doc.frontmatter and (self.product is None or doc.path != self.product.file):
                self.error(doc.path, 1, "BR-29", "only the root index has frontmatter")
        if self.product is None:
            return True
        root: Doc | None = next((doc for doc in self.docs if doc.path == self.product.file), None)
        version: str | None = root.frontmatter.get("specshub") if root is not None else None
        if version is None or not re.fullmatch(r"\d+\.\d+", version):
            self.error(self.product.file, 1, "BR-29", f"the root index starts with frontmatter that names the version of the format it is written in, `specshub: {SPECSHUB}`, between two `---` lines")
            return True
        if version_key(version) > version_key(SPECSHUB):
            self.error(self.product.file, 2, "BR-29", f"SpecsHub {version}, and the skill writes {SPECSHUB}; update the skill to check it")
            return False
        if version_key(version) < version_key(SPECSHUB):
            changes: list[str] = changes_since(version, CHANGELOG)
            self.notes.append(
                f"{self.rel(self.product.file)}:2: SpecsHub {version}, and the skill writes {SPECSHUB}; migrate it, and raise its version; the changes since {version}, from CHANGELOG.md:"
                + "".join(f"\n  - {change}" for change in changes)
            )
        return True

    def check_links(self, doc: Doc) -> None:
        for label, line in doc.labels:
            if self.resolve(label) is None:
                self.error(doc.path, line, "BR-9", f"[{label}] names no item")
        for target, line in doc.links:
            if not re.match(r"[a-z]+:|#", target) and not (doc.path.parent / target.split("#")[0]).exists():
                self.error(doc.path, line, "BR-9", f"the link to {target} names no file")
            elif self.glossary is not None and "#" in target and not re.match(r"[a-z]+:", target):
                file, _, anchor = target.partition("#")
                into: Path = (doc.path.parent / file).resolve() if file else doc.path.resolve()
                if into == self.glossary.path.resolve() and anchor not in {section.anchor for section in self.glossary.sections}:
                    self.error(doc.path, line, "Glossary-BR-2", f"the link to {target} names no heading of the glossary")
        if self.targets(doc) != doc.defs:
            self.error(doc.path, len(doc.lines), "BR-10", f"the link definitions at the end are not up to date; run `{FIX_COMMAND}`")
        first: dict[str, str] = {}
        reported: set[str] = set()
        for label, line in doc.labels:
            other: str = first.setdefault(label.casefold(), label)
            if other == label or label in reported:
                continue
            reported.add(label)
            element: Item | None = next((item for item in (self.resolve(label), self.resolve(other)) if item is not None and item.container is not None), None)
            fix: str = f"; link [`{element.id}`] as [`{element.container.qid}/{element.id}`]" if element is not None and element.container is not None else ""
            self.error(doc.path, line, "BR-22", f"[{label}] and [{other}] differ only in case, and Markdown takes them as one label{fix}")

    def check_id(self, item: Item) -> None:
        kind: str = item.kind
        valid: bool = True
        if "/" in item.id:
            valid = False
        elif item.element is not None:
            valid = re.fullmatch(rf"{re.escape(item.element.id)}-BR-\d+", item.id) is not None
        elif item.rule is not None and item.kind == "ChannelGrant":
            if re.fullmatch(rf"{re.escape(item.rule.id)}-CG-\d+", item.id) is None:
                self.item_error(item, "ChannelGrant-BR-1", f"a channel grant of {item.rule.id} has its ID, `-CG-`, and a number, e.g. `{item.rule.id}-CG-1`")
            return
        elif item.rule is not None:
            if re.fullmatch(rf"{re.escape(item.rule.id)}-\d+", item.id) is None:
                self.item_error(item, "AccessRule-BR-1", f"an entity grant of {item.rule.id} has its ID, `-`, and a number, e.g. `{item.rule.id}-1`")
            return
        elif kind in PREFIXES:
            valid = re.fullmatch(rf"{PREFIXES[kind]}(?:-[A-Z0-9]+)+", item.id) is not None
        elif kind == "Stakeholder":
            valid = PASCAL.fullmatch(item.id) is not None
        elif kind == "ExternalSpec":
            valid = UPPER_KEBAB.fullmatch(item.id) is not None
        elif kind == "Context":
            valid = LOWER_KEBAB.fullmatch(item.id) is not None
        elif kind in LANGUAGE or kind in DESIGN:
            valid = PASCAL.fullmatch(item.id) is not None
        elif kind == "UCRequirement" and item.uc is not None:
            valid = re.fullmatch(rf"{re.escape(item.uc.id)}-R\d+", item.id) is not None
        if not valid:
            self.item_error(item, "SpecificationItem-BR-1", f"{item.id} is not a valid ID of a {kind}")

    def check_fields(self, item: Item) -> None:
        # A ModelElement has the fields of the element of its type, e.g. an Entity those of Entity; an actor, an origin, or a ModelElement
        # with no type has no fields to check against, and BR-24 is reported on its own
        element_type: str | None = field_value(item, TYPE) if item.kind == "ModelElement" else None
        if item.kind in ("Actor", "Origin") or (item.kind == "ModelElement" and element_type not in ELEMENT_TYPES):
            return
        table: str = element_type or item.kind
        spec: dict[str, str] = FIELDS.get(table, {})
        required: frozenset[str] = REQUIRED.get(table, frozenset())
        derived: frozenset[str] = DERIVED.get(table, frozenset()) | {"qualified_id"}
        for key, value in item.fields.items():
            # The lifecycle of an Entity names the field it moves, `transitions of status`, one field of the model, `transitions of <field>`
            name: str = LIFECYCLE if TRANSITIONS_OF.fullmatch(key) else key
            if key in derived:
                self.error(item.file, value.line, "SpecificationItem-BR-8", f"`{key}` is derived and never written")
            elif key == UPSTREAMS and item.kind in ORIGINS:
                self.error(item.file, value.line, "Origin-BR-1", "an Origin has no upstreams")
            elif key == "states" and table == "Entity":
                self.error(item.file, value.line, "Entity-BR-3", "the lifecycle of an Entity is a field: its states the values of an Enum, the type of the field, e.g. `status: [`OrderStatus`]`, and `- transitions of status:` in place of `- states:`")
            elif table == "Channel" and key in CHANNEL_ACTORS:
                self.error(item.file, value.line, "ChannelGrant-BR-1", f"who uses a channel are the actors of its channel grants, since 0.19: `## {CHANNEL_GRANTS}` with `### {item.id}-CG-1` and its `- actors:`, in place of `{key}`")
            elif name not in spec and (new_name := RENAMED_FIELDS.get(table, {}).get(key)) is not None:
                self.error(item.file, value.line, "SpecificationItem-BR-8", f"a {table} has `{new_name}` in place of `{key}`; run `{FIX_COMMAND}`")
            elif name not in spec:
                self.error(item.file, value.line, "SpecificationItem-BR-8", f"a {table} has no field `{key}`")
            elif key != TYPE:
                self.check_value(item, key, value, spec[name])
        # The type is checked by BR-24
        renamed: dict[str, str] = RENAMED_FIELDS.get(table, {})
        for key in sorted(required - {TYPE}):
            if key not in item.fields and not any(renamed.get(written) == key for written in item.fields):
                self.item_error(item, "SpecificationItem-BR-11" if key == STATUS else "SpecificationItem-BR-8", f"a {table} needs `{key}`")
        if item.kind in NAME_REQUIRED and not item.name and not (item.kind in ACTORS and PLAIN_WORD.fullmatch(item.id)):
            self.item_error(item, "SpecificationItem-BR-6" if item.kind in STATED else "UseCase-BR-1" if item.kind == "UC" else "Actor-BR-1", f"the name of a {item.kind} is required")
        if item.kind in STATED and not item.description:
            self.item_error(item, "SpecificationItem-BR-6", f"a {item.kind} is stated in its description, the paragraph right after its title")
        for problem in self.condition_errors(item.description):
            self.item_error(item, "SpecificationItem-BR-15", f"in the description, {problem}")

    def check_value(self, item: Item, key: str, value: Field, field_type: str) -> None:
        if field_type == UPSTREAMS:
            return
        if field_type in ("variants", "groups"):
            if value.value or not value.bullet.children:
                self.error(item.file, value.line, "Variation-BR-7", f"`{key}` has its entries as sub-bullets, each a PascalCase name")
            return
        if field_type == "scope":
            self.check_scope(item, value)
            return
        if field_type == "conditions":
            self.check_applies_when(item, value)
            return
        if field_type == "starts":
            # The starts of a Shell, checked with the rest of the design (Shell-BR-1)
            return
        if field_type in ("attributes", "transitions"):
            pattern: re.Pattern[str] = ATTRIBUTE if field_type == "attributes" else TRANSITION
            form: str = "`name: type`, with a mark `?`, `+`, or `*` after the name" if field_type == "attributes" else "`From -> To: when`"
            if value.value or not value.bullet.children:
                self.error(item.file, value.line, "Attribute-BR-1" if field_type == "attributes" else "Transition-BR-1", f"`{key}` has its entries as sub-bullets, each {form}")
            names: list[str] = []
            for child in value.bullet.children:
                if (entry := pattern.fullmatch(child.text)) is None:
                    self.error(item.file, child.line, "Attribute-BR-1" if field_type == "attributes" else "Transition-BR-1", f"an entry of `{key}` is {form}")
                elif field_type == "attributes":
                    names.append(entry.group(1))
                    self.check_attribute(item, entry, child)
            for name, count in Counter(names).items():
                if count > 1:
                    self.error(item.file, value.line, "Attribute-BR-1", f"field `{name}` is listed {count} times")
            return
        if field_type == "names":
            values: list[str] = [name.strip() for name in value.value.split(",")]
            if not value.value or not all(PASCAL.fullmatch(name) for name in values):
                self.error(item.file, value.line, "Enum-BR-1", f"`{key}` is PascalCase names separated by commas, e.g. `EatIn, TakeAway`")
            elif len(set(values)) != len(values):
                self.error(item.file, value.line, "Enum-BR-1", f"`{key}` lists a value twice")
            return
        if not value.value:
            self.error(item.file, value.line, "SpecificationItem-BR-7", f"`{key}` has no value")
        elif field_type == "entities":
            self.check_entities(item, value)
        elif field_type.startswith("enums:"):
            allowed_values: frozenset[str] = ENUMS[field_type[6:]]
            names_given: list[str] = [name.strip() for name in value.value.split(",")]
            if any(name not in allowed_values for name in names_given) or len(set(names_given)) != len(names_given):
                self.error(item.file, value.line, "SpecificationItem-BR-9", f"`{key}` is one or more of: {', '.join(sorted(allowed_values))}, separated by commas, each once")
        elif field_type.startswith("enum:"):
            allowed: frozenset[str] = ENUMS[field_type[5:]]
            if value.value not in allowed:
                self.error(item.file, value.line, "SpecificationItem-BR-9", f"`{key}` is one of: {', '.join(sorted(allowed))}")
        elif field_type.startswith(("ref:", "refs:")):
            kinds: list[str] = field_type.split(":", 1)[1].split("|")
            labels: list[str] = LABEL.findall(value.value)
            if not LINK_LIST.fullmatch(value.value) or (field_type.startswith("ref:") and len(labels) != 1):
                self.error(item.file, value.line, "SpecificationItem-BR-9", f"`{key}` is {'a link' if field_type.startswith('ref:') else 'links separated by commas'}")
            for label in labels:
                target: Item | None = self.resolve(label)
                if target is not None and target.kind not in kinds:
                    self.error(item.file, value.line, "SpecificationItem-BR-9", f"`{key}` names a {target.kind}; it names a {' or '.join(kinds)}")

    def owner(self, item: Item) -> Item | None:
        """The use case that an item belongs to, if any."""
        return item if item.kind == "UC" else item.uc

    def check_type(self, item: Item, name: str, text: str, line: int) -> None:
        """The type of a field starts with a link to a ModelElement or a Variation, or with a built-in type (Attribute-BR-2)."""
        if BUILT_IN.match(text):
            return
        first: re.Match[str] | None = FIRST_LABEL.match(text)
        target: Item | None = self.resolve(first.group(1)) if first is not None else None
        if target is not None and target.kind in ("ModelElement", "Variation"):
            return
        found: str = f"[{first.group(1)}], a {target.kind}" if first is not None and target is not None else f'"{text[:40]}"'
        self.error(item.file, line, "Attribute-BR-2", f"the type of `{name}` starts with a link to a ModelElement or a Variation, or a built-in type, such as `string(40)` or `integer`; it starts with {found}")

    def check_attribute(self, item: Item, entry: re.Match[str], bullet: Bullet, inner: bool = False) -> None:
        """A field: its type first, or the inner fields of an inline ValueObject under it, two or more, with none of their own (Attribute-BR-1, Attribute-BR-2)."""
        name: str = entry.group(1) + entry.group(2)
        text: str = entry.group(3) or ""
        if not bullet.children:
            if text:
                self.check_type(item, name, text, bullet.line)
            else:
                self.error(item.file, bullet.line, "Attribute-BR-2", f"`{name}` has no type, and no inner fields under it")
            return
        if inner:
            self.error(item.file, bullet.line, "Attribute-BR-1", f"the inner field `{name}` has inner fields of its own; the deeper part is a ValueObject of its own")
            return
        if BUILT_IN.match(text) or FIRST_LABEL.match(text):
            self.error(item.file, bullet.line, "Attribute-BR-2", f"`{name}` has a type and inner fields under it; an inline ValueObject has only words after `: `")
        names: list[str] = []
        for child in bullet.children:
            if (inner_entry := ATTRIBUTE.fullmatch(child.text)) is None:
                self.error(item.file, child.line, "Attribute-BR-1", f"an inner field of `{name}` is `name: type`, with a mark `?`, `+`, or `*` after the name")
                continue
            names.append(inner_entry.group(1))
            self.check_attribute(item, inner_entry, child, inner=True)
        if len(bullet.children) < 2:
            self.error(item.file, bullet.line, "Attribute-BR-1", f"the inline ValueObject of `{name}` has two or more inner fields")
        for inner_name, count in Counter(names).items():
            if count > 1:
                self.error(item.file, bullet.line, "Attribute-BR-1", f"inner field `{inner_name}` of `{name}` is listed {count} times")

    def field_names(self, element: Item) -> list[str]:
        """The names of the fields of an element, but the inner fields of its inline ValueObjects."""
        fields: Field | None = element.fields.get("fields")
        return [entry.group(1) for child in (fields.bullet.children if fields is not None else []) if (entry := ATTRIBUTE.fullmatch(child.text)) is not None]

    def attribute_bullets(self, element: Item) -> list[Bullet]:
        """The fields of an element, and the inner fields of its inline ValueObjects."""
        fields: Field | None = element.fields.get("fields")
        return [bullet for child in (fields.bullet.children if fields is not None else []) for bullet in (child, *child.children)]

    def held_by(self, holder: Item) -> list[Item]:
        """The ModelElements that the fields of an element hold, its inner fields too: the links that their types start with, e.g. both of `[`Cart`] | [`Bill`]`."""
        held: list[Item] = []
        for bullet in self.attribute_bullets(holder):
            if (entry := ATTRIBUTE.fullmatch(bullet.text)) is not None and (leading := LEADING_LABELS.match(entry.group(3) or "")) is not None:
                held += [target for label in LABEL.findall(leading.group(0)) if (target := self.resolve(label)) is not None]
        return held

    def check_model_element(self, item: Item) -> None:
        element_type: str | None = field_value(item, TYPE)
        if element_type not in ELEMENT_TYPES:
            value: Field | None = item.fields.get(TYPE)
            self.error(item.file, value.line if value is not None else item.line, "BR-24", f"the file of {item.id} says its type in `- {TYPE}:`, one of: {', '.join(ELEMENT_TYPES)}")
            return
        if element_type == "SimpleType" and (form := item.fields.get("format")) is not None and not BUILT_IN.match(form.value):
            self.error(item.file, form.line, "SimpleType-BR-1", "the format of a simple type starts with a built-in type, such as `integer` or `string(40)`; a value with parts is a value object")
        if element_type == "ValueObject" and (fields := item.fields.get("fields")) is not None and len(fields.bullet.children) < 2:
            self.error(item.file, fields.line, "ValueObject-BR-1", "a value object has two or more fields")
        if (owner := self.field_target(item, "owner")) is not None and (not self.is_entity(owner) or owner.container is not item.container):
            self.error(item.file, item.fields["owner"].line, "Entity-BR-1", "the owner is an entity of the same context")
        elif owner is not None and item not in self.held_by(owner):
            self.error(item.file, item.fields["owner"].line, "Entity-BR-2", f"an owned entity is held by a field of its owner; no field of {owner.qid} holds {item.qid}")
        if element_type == "Entity" and item.container is not None and item.container is self.model:
            self.item_error(item, "Model-BR-1", f"the model of the product holds no Entity; {item.qid} belongs in the context whose use cases change it")
        if element_type == "Lookup":
            self.check_lookup(item)
        if element_type == "EntityGroup":
            self.check_entity_group(item)

    def check_entity_group(self, group: Item) -> None:
        value: Field | None = group.fields.get("members")
        if value is None:
            return
        labels: list[str] = LABEL.findall(value.value)
        if len(labels) < 2 or len(set(labels)) != len(labels):
            self.error(group.file, value.line, "EntityGroup-BR-1", "an EntityGroup has two or more Entities, each named once")
        for label in labels:
            member: Item | None = self.resolve(label)
            if member is not None and (not self.is_entity(member) or member.container is not group.container):
                self.error(group.file, value.line, "EntityGroup-BR-1", f"the members of an EntityGroup are Entities of its own context; {member.qid} is not one")

    def check_role_group(self, group: Item) -> None:
        value: Field | None = group.fields.get("members")
        labels: list[str] = LABEL.findall(value.value) if value is not None else []
        if value is not None and (len(labels) < 2 or len(set(labels)) != len(labels)):
            self.error(group.file, value.line, "RoleGroup-BR-1", "a RoleGroup has two or more Roles, each named once")

    def check_entities(self, item: Item, value: Field) -> None:
        """The scope of a grant, or what it leaves out: `all`, contexts, EntityGroups, Entities, and fields of an Entity (EntityGrant-BR-1)."""
        if not ENTITY_REFS.fullmatch(value.value):
            self.error(item.file, value.line, "EntityGrant-BR-1", "a scope is `all`, or links to contexts, EntityGroups, or Entities, separated by commas, each Entity with a field after a dot, or two or more in parentheses after a dot, if any")
            return
        for match in ENTITY_REF.finditer(value.value):
            target: Item | None = self.resolve(f"`{match.group(1)}`")
            fields: list[str] = [match.group(2)] if match.group(2) else (match.group(3) or "").split(", ") if match.group(3) else []
            if target is None:
                continue
            if target.kind != "Context" and not self.is_entity(target) and not self.is_group(target):
                self.error(item.file, value.line, "EntityGrant-BR-1", f"a scope names contexts, EntityGroups, Entities, or fields of an Entity; {target.qid} is a {field_value(target, TYPE) or target.kind}")
            elif fields and not self.is_entity(target):
                self.error(item.file, value.line, "EntityGrant-BR-1", f"only an Entity has fields; {target.qid} names some")
            for name in fields if self.is_entity(target) else []:
                if name not in self.field_names(target):
                    self.error(item.file, value.line, "EntityGrant-BR-1", f"`{name}` is not a field of {target.qid}")

    def scope_of(self, text: str) -> tuple[bool, list[tuple[Item, list[str] | None]]]:
        """A scope, `all` or links: whether it is broad, `all` or contexts only, and the Entities it covers, each with its fields, or none for all of
        them; a context and an EntityGroup count as each of their Entities."""
        if text.strip() == ALL:
            return True, [(entity, None) for entity in self.of_kind("ModelElement") if self.is_entity(entity)]
        covered: list[tuple[Item, list[str] | None]] = []
        broad: bool = bool(text.strip())
        for match in ENTITY_REF.finditer(text):
            target: Item | None = self.resolve(f"`{match.group(1)}`")
            if target is None:
                continue
            if target.kind == "Context":
                covered += [(entity, None) for entity in self.of_kind("ModelElement") if self.is_entity(entity) and entity.container is target]
                continue
            broad = False
            fields: list[str] | None = [match.group(2)] if match.group(2) else (match.group(3) or "").split(", ") if match.group(3) else None
            covered += [(entity, fields if self.is_entity(target) else None) for entity in self.entities_of(target)]
        return broad, covered

    def lookup_rows(self, item: Item) -> list[tuple[int, list[str]]]:
        """The rows of the table of a lookup, outside code fences, each with its line, the header first and without the separator."""
        doc: Doc | None = next((doc for doc in self.docs if doc.path == item.file), None)
        rows: list[tuple[int, list[str]]] = []
        fenced: bool = False
        for number, line in enumerate(doc.lines if doc is not None else [], start=1):
            if line.lstrip().startswith("```"):
                fenced = not fenced
            elif not fenced and line.startswith("|") and not re.fullmatch(r"\|[\s:|-]+\|?", line.strip()):
                rows.append((number, table_cells(line)))
        return rows

    def lookup_value(self, mark: str, type_text: str, cell: str) -> bool:
        """Whether a cell of a lookup is a value of its field: one of its values in backticks, or of its built-in type; `-` only in an optional field."""
        if cell == "-":
            return mark in ("?", "*")
        if type_text.startswith("one of "):
            return cell.startswith("`") and cell.strip("`") in STATE_WORD.findall(type_text)
        if (first := FIRST_LABEL.match(type_text)) is not None and (target := self.resolve(first.group(1))) is not None:
            if target.kind == "Variation":
                return cell.startswith("`") and cell.strip("`") in [*variants_of(target), *groups_of(target)]
            if field_value(target, TYPE) == "Enum":
                return cell.startswith("`") and cell.strip("`") in [name.strip() for name in (field_value(target, "values") or "").split(",")]
            return True
        if type_text.startswith("integer"):
            return re.fullmatch(r"-?\d+", cell) is not None
        if type_text.startswith("decimal"):
            places: re.Match[str] | None = re.search(r"(\d+) decimal places?", type_text)
            return re.fullmatch(rf"-?\d+\.\d{{{places.group(1)}}}" if places is not None else r"-?\d+(?:\.\d+)?", cell) is not None
        if type_text.startswith("bool"):
            return cell in ("yes", "no")
        if (limit := re.match(r"(?:string|text)\((\d+)\)", type_text)) is not None:
            return len(cell.strip("`")) <= int(limit.group(1))
        return True

    def check_lookup(self, item: Item) -> None:
        """A lookup: its key fields among its fields, the columns of its table its fields, one row per key, and each cell a value of its field (Lookup-BR-1 to Lookup-BR-3)."""
        types: dict[str, tuple[str, str]] = {}
        fields: Field | None = item.fields.get("fields")
        for child in fields.bullet.children if fields is not None else []:
            if (entry := ATTRIBUTE.fullmatch(child.text)) is not None:
                types[entry.group(1)] = (entry.group(2), entry.group(3) or "")
        key: Field | None = item.fields.get("key")
        keys: list[str] = [name.strip() for name in (key.value if key is not None else "").split(",") if name.strip()]
        if not keys:
            self.error(item.file, key.line if key is not None else item.line, "Lookup-BR-1", "a lookup names its key fields in `- key:`, separated by commas")
        for name in keys:
            if name not in types and key is not None:
                self.error(item.file, key.line, "Lookup-BR-1", f"the key field `{name}` is not one of its fields")
        rows: list[tuple[int, list[str]]] = self.lookup_rows(item)
        if not rows:
            self.item_error(item, "Lookup-BR-1", "a lookup has its rows in a table after its fields")
            return
        header_line, header = rows[0]
        columns: list[str] = [cell.strip("`") for cell in header]
        if columns != list(types):
            self.error(item.file, header_line, "Lookup-BR-1", f"the columns of its table are its fields, in their order: {', '.join(types)}")
            return
        seen: dict[tuple[str, ...], int] = {}
        for line, cells in rows[1:]:
            row: dict[str, str] = dict(zip(columns, cells))
            for name, cell in row.items():
                mark, type_text = types[name]
                if not self.lookup_value(mark, type_text, cell):
                    shown: str = cell if cell.startswith("`") else f"`{cell}`"
                    self.error(item.file, line, "Lookup-BR-3", f"{shown} is not a value of `{name}`: {type_text or 'no type'}")
            if any(name not in types for name in keys):
                continue
            values: tuple[str, ...] = tuple(row.get(name, "") for name in keys)
            if values in seen:
                self.error(item.file, line, "Lookup-BR-2", f"a lookup has one row per key; {', '.join(values)} is also the key of line {seen[values]}")
            else:
                seen[values] = line

    def check_element_rule(self, rule: Item) -> None:
        """A rule of an element links no LanguageItem but its element and the elements its fields hold."""
        element: Item | None = rule.element
        if element is None:
            return
        allowed: set[str] = {element.qid}
        for bullet in self.attribute_bullets(element):
            allowed.update(held.qid for label in LABEL.findall(bullet.text) if (held := self.resolve(label)) is not None)
        for label, line in rule.mentions:
            target: Item | None = self.resolve(label)
            if target is not None and target.kind in LANGUAGE and target.qid not in allowed:
                self.error(rule.file, line, "BusinessRule-BR-3", f"a rule of {element.qid} is about it alone, and links {target.qid}; a rule that names another element is a BusinessRule in `normative/`")

    def status_of(self, item: Item) -> str | None:
        """The status of an item: its own, that of its use case for a path or a step, or its tag for a Scenario."""
        if item.kind in UC_PARTS and item.uc is not None:
            return field_value(item.uc, STATUS)
        return item.tagged_status or field_value(item, STATUS)

    def check_approved_todos(self, item: Item) -> None:
        if item.kind in UC_PARTS or self.status_of(item) != "approved":
            return
        todos: int = len(item.todos) + sum(len(path.todos) for path in item.paths)
        if todos:
            self.item_error(item, "SpecificationItem-BR-12", f"an approved item has no `// TODO`; {item.qid} has {todos}")

    def check_glossary(self) -> None:
        """The glossary: its title, `# Glossary`; a `##` per section, `Product` first, then contexts by their IDs, each once; a `###` per term within
        a section (Glossary-BR-1); each term once in its section, with an entry (Term-BR-1), and none the name of a LanguageItem, which the model
        defines (Term-BR-2); and who answers each of its `// TODO` marks (BR-23)."""
        doc = self.glossary
        if doc is None:
            return
        if not doc.sections or doc.sections[0].level != 1 or doc.sections[0].title != GLOSSARY_TITLE:
            self.error(doc.path, 1, "Glossary-BR-1", f"the glossary starts with its title, `# {GLOSSARY_TITLE}`")
        contexts: set[str] = {item.id for item in self.of_kind("Context")}
        sections: list[str] = []
        for heading in doc.sections[1:]:
            if heading.level == 2:
                if heading.title != GLOSSARY_PRODUCT and heading.title not in contexts:
                    self.error(doc.path, heading.line, "Glossary-BR-1", f"a section of the glossary is `## {GLOSSARY_PRODUCT}`, or the ID of a context; `{heading.title}` is neither")
                elif heading.title in sections:
                    self.error(doc.path, heading.line, "Glossary-BR-1", f"the section `{heading.title}` is in the glossary twice")
                elif heading.title == GLOSSARY_PRODUCT and sections:
                    self.error(doc.path, heading.line, "Glossary-BR-1", f"`## {GLOSSARY_PRODUCT}` is the first section of the glossary")
                sections.append(heading.title)
            elif heading.level > 3 or (heading.level == 3 and not sections):
                self.error(doc.path, heading.line, "Glossary-BR-1", "a term of the glossary is a `###` under the `##` of its section, and its entry has no heading of its own")
        defined: dict[str, Item] = {}
        for item in self.items:
            if item.kind in LANGUAGE:
                for name in (item.id, item.name or ""):
                    if name:
                        defined.setdefault(glossary_key(name), item)
        seen: set[tuple[str | None, str]] = set()
        for term in self.terms:
            key: str = glossary_key(term.name)
            if (term.section, key) in seen:
                self.error(doc.path, term.line, "Term-BR-1", f"the term {term.name} is in the section `{term.section}` twice")
            seen.add((term.section, key))
            if not any(line.strip() for line in term.body):
                self.error(doc.path, term.line, "Term-BR-1", f"the term {term.name} has an entry: its definition, the link of the item it names otherwise, the link of its heading in an external glossary, or a `// TODO`")
            self.check_external_term(doc, term.name, term.line, term.body)
            item: Item | None = defined.get(key) or defined.get(key.removesuffix("s"))
            if item is not None:
                self.error(doc.path, term.line, "Term-BR-2", f"the term {term.name} names [`{item.qid}`], which the model defines; the glossary holds the terms that the model does not define")
            for text in term.todos:
                who: re.Match[str] | None = WHO.match(text)
                answers: Item | None = self.resolve(who.group(1)) if who is not None else None
                if answers is None or answers.kind != "Stakeholder":
                    self.error(doc.path, term.line, "BR-23", f"a `// TODO` names the Stakeholder who answers it, as `// TODO([Stakeholder]): question?`; the term {term.name} has `// TODO: {text[:50]}`")

    def check_external_term(self, doc: Doc, name: str, line: int, body: list[str]) -> None:
        """A term whose entry is a link alone to a file outside the specification, or a URL, links the heading of the term in a glossary of an
        ExternalSpec of the specification: under its `url`, a folder of the same repository, the file `glossary.md` there and its heading, or
        a URL at its commit (Term-BR-4)."""
        entry: list[str] = [text.strip() for text in body if text.strip()]
        found: re.Match[str] | None = EXTERNAL_ENTRY.fullmatch(entry[0]) if len(entry) == 1 else None
        if found is None:
            return
        target: str = found.group(1)
        url: bool = re.match(r"[a-z]+:", target) is not None
        file, _, anchor = target.partition("#")
        resolved: Path | None = None if url else (doc.path.parent / file).resolve()
        if resolved is not None and resolved.is_relative_to(self.root.resolve()):
            return
        specs: list[str] = [value for spec in self.of_kind("ExternalSpec") if (value := field_value(spec, "url")) is not None]
        if url:
            owner: str | None = next((value for value in specs if target.startswith(value.rstrip("/") + "/")), None)
        else:
            owner = next((value for value in specs if not re.match(r"[a-z]+:", value) and resolved is not None
                          and resolved.is_relative_to((self.root / value).resolve())), None)
        if owner is None:
            self.error(doc.path, line, "Term-BR-4", f"the term {name} links {target}, which is in no ExternalSpec of the specification; its `url` is the folder or the URL at a commit that holds the glossary")
            return
        if Path(file).name != GLOSSARY or not anchor:
            self.error(doc.path, line, "Term-BR-4", f"the term {name} links a heading of a glossary, `{GLOSSARY}#<term>`; {target} is not one")
        elif resolved is not None and (not resolved.is_file() or anchor not in {section.anchor for section in parse_doc(resolved).sections}):
            self.error(doc.path, line, "Term-BR-4", f"the term {name} links {target}, which names no heading of that glossary")

    def check_todo_who(self, item: Item) -> None:
        for text in item.todos:
            who: re.Match[str] | None = WHO.match(text)
            answers: Item | None = self.resolve(who.group(1)) if who is not None else None
            if answers is None or answers.kind != "Stakeholder":
                self.item_error(item, "BR-23", f"a `// TODO` names the Stakeholder who answers it, as `// TODO([Stakeholder]): question?`; {item.qid} has `// TODO: {text[:50]}`")

    def check_deferred(self, item: Item) -> None:
        """Knowledge is never deferred; a UCRequirement of a deferred use case is deferred too."""
        status: str | None = self.status_of(item)
        if status == "deferred" and item.kind == "Knowledge":
            self.item_error(item, "Knowledge-BR-3", "Knowledge is never deferred: a fact is assumed, confirmed, or refuted")
        if status not in ("deferred", "rejected") and item.kind == "UCRequirement" and item.uc is not None and self.status_of(item.uc) == "deferred":
            self.item_error(item, "UCRequirement-BR-3", f"a UCRequirement of a deferred use case is deferred; {item.uc.qid} is deferred")

    def holder_of(self, item: Item) -> Item:
        """The item that holds a status for another: its use case for a path or a step, the item itself otherwise."""
        return item.uc if item.kind in UC_PARTS and item.uc is not None else item

    def references(self) -> list[tuple[Item, Item, Path, int]]:
        """What each item references, with the file and the line: its upstreams, the use case of a ReferenceStep, and the LanguageItems it links; a
        path or a step references for its use case."""
        found: list[tuple[Item, Item, Path, int]] = []
        for item in self.items:
            for upstream in item.upstreams:
                if (source := self.by_qid.get(upstream.id)) is not None:
                    found.append((self.holder_of(item), source, item.file, upstream.line))
            if item.kind == "ReferenceStep" and (named := self.by_qid.get(item.target or "")) is not None:
                found.append((self.holder_of(item), named, item.file, item.line))
        holders: dict[Path, list[Item]] = {}
        for item in self.items:
            holders.setdefault(item.file, []).append(item)
        for doc in self.docs:
            held: list[Item] = sorted(holders.get(doc.path, []), key=lambda item: item.line)
            generated: list[Section] = [section for section in doc.sections if section.level == 2 and section.title in (CONTENTS, ITEMS)]
            for label, line in doc.labels:
                target: Item | None = self.resolve(label) if label.startswith("`") else None
                holder: Item | None = next((item for item in reversed(held) if item.line <= line), None)
                if target is None or holder is None or any(section.start <= line <= section.end for section in generated):
                    continue
                found.append((self.holder_of(holder), target, doc.path, line))
        return found

    def check_references(self) -> None:
        """An item references items of its own status or of a more decided one: its upstreams, the use case of a ReferenceStep, and the LanguageItems it links (SpecificationItem-BR-13)."""
        reported: set[tuple[str, str]] = set()
        for holder, target, path, line in self.references():
            mine: str | None = self.status_of(holder)
            theirs: str | None = self.status_of(target)
            if mine not in DECIDED or theirs not in DECIDED or DECIDED[theirs] <= DECIDED[mine]:
                continue
            if mine == "approved" and theirs == "proposed" and target.kind == "Knowledge":
                continue
            if (holder.qid, target.qid) not in reported:
                reported.add((holder.qid, target.qid))
                article: str = "an" if mine == "approved" else "a"
                self.error(path, line, "SpecificationItem-BR-13", f"{article} {mine} item references items of its status or a more decided one; {holder.qid} references {target.qid}, which is {theirs}")

    def approvable(self) -> tuple[list[Item], dict[str, str]]:
        """The proposed items that can be approved, and each proposed item kept, by its ID, with why: a `// TODO` of its own or of its paths, a status
        that is the tag of a Scenario, no VerificationCase downstream of it or of a path of its use case, or a reference to an item that stays less
        decided, until SpecificationItem-BR-12, BR-5, and SpecificationItem-BR-13 hold."""
        kept: dict[str, str] = {}
        chosen: set[Item] = set()
        covered: set[str] = self.covered()
        for item in self.items:
            if item.kind in UC_PARTS or self.status_of(item) != "proposed":
                continue
            if field_value(item, STATUS) is None:
                kept[item.qid] = "its status is a tag, which uspecs.py approve leaves as it is"
            elif item.todos or any(path.todos for path in item.paths):
                kept[item.qid] = "it has a `// TODO`"
            elif self.verified(item) and item.qid not in covered:
                kept[item.qid] = "it has no VerificationCase downstream, BR-5"
            elif item.kind == "UC" and not item.journey and (bare := [path.qid for path in item.paths if path.qid not in covered]):
                kept[item.qid] = f"{len(bare)} of its paths {'has' if len(bare) == 1 else 'have'} no VerificationCase downstream, BR-5"
            else:
                chosen.add(item)
        references: list[tuple[Item, Item, Path, int]] = self.references()
        changed: bool = True
        while changed:
            changed = False
            for holder, target, _, _ in references:
                goal: Item = self.holder_of(target)
                if holder not in chosen or goal is holder or goal in chosen:
                    continue
                status: str | None = self.status_of(goal)
                if status not in DECIDED or status == "approved" or (status == "proposed" and goal.kind == "Knowledge"):
                    continue
                chosen.discard(holder)
                kept[holder.qid] = f"it references {goal.qid}, which stays {status}"
                changed = True
        return sorted(chosen, key=lambda item: (str(item.file), item.line)), kept

    def approve(self) -> tuple[int, dict[str, str]]:
        """Set `proposed` to `approved` in the status of every item that can be approved; return how many, and the items kept with why."""
        chosen, kept = self.approvable()
        lines_of: dict[Path, list[int]] = {}
        for item in chosen:
            lines_of.setdefault(item.file, []).append(item.fields[STATUS].line)
        approved: int = 0
        for path, numbers in lines_of.items():
            lines: list[str] = path.read_text(encoding="utf-8").split("\n")
            for number in numbers:
                if lines[number - 1].strip() == f"- {STATUS}: proposed":
                    lines[number - 1] = lines[number - 1].replace("proposed", "approved")
                    approved += 1
            path.write_text("\n".join(lines), encoding="utf-8", newline="\n")
        return approved, kept

    def check_upstreams(self, item: Item) -> None:
        for upstream in item.upstreams:
            source: Item | None = self.by_qid.get(upstream.id)
            if source is None:
                self.error(item.file, upstream.line, "TraceableItem-BR-1", f"upstream {upstream.id} names no item")
                continue
            if source.kind not in TRACEABLE:
                continue
            if self.tracing.link_type(source.kind, item.kind) is None:
                self.error(item.file, upstream.line, "TraceableItem-BR-2", f"no arrow in Tracing joins a {source.kind} upstream to a {item.kind}")
            if upstream.part is not None and source.kind != "ExternalSpec":
                self.error(item.file, upstream.line, "Upstream-BR-1", "an upstream has a `part` only when it names an ExternalSpec")
            if source.kind == "ProductNonGoal":
                self.error(item.file, upstream.line, "ProductNonGoal-BR-1", "nothing is downstream of a ProductNonGoal")
            if source.kind == "UCRequirement" and item.kind in ("UC", "Path", "ActionStep") and self.owner(item) is not source.uc:
                self.error(item.file, upstream.line, "UCRequirement-BR-1", f"{source.id} applies only within its own use case")
            if item.kind == "Scenario" and item.product_level and source.kind != "ProductRequirement":
                self.error(item.file, upstream.line, "Scenario-BR-4", "a Scenario of a product-level Feature is downstream of ProductRequirements only")
            if item.kind in ("Scenario", "Review") and source.kind == "ActionStep" and source.outside:
                self.error(item.file, upstream.line, "ActionStep-BR-5", f"{source.qid} happens outside the product, and has no VerificationCase downstream")

    def field_target(self, item: Item, key: str) -> Item | None:
        value: Field | None = item.fields.get(key)
        labels: list[str] = LABEL.findall(value.value) if value is not None else []
        return self.resolve(labels[0]) if labels else None

    def check_use_case(self, use_case: Item) -> None:
        mains: list[Item] = [path for path in use_case.paths if path.label == "main"]
        if len(mains) != 1:
            self.item_error(use_case, "UseCase-BR-8", "a use case has one `## main` path")
        main_labels: set[str] = {step.label for step in mains[0].steps} if mains else set()
        step_labels: set[str] = {step.label for path in use_case.paths for step in path.steps}
        primary: Item | None = self.field_target(use_case, "primary_actor")
        acted: bool = False
        reached: set[str | None] = set()
        for path in use_case.paths:
            if not path.steps:
                self.item_error(path, "Path-BR-3", "a path has at least one step")
            if path.label != "main" and path.label[:-1] != "*" and path.label[:-1] not in step_labels:
                self.item_error(path, "Path-BR-2", f"extension {path.label} is anchored at step {path.label[:-1]}, which does not exist")
            ending: Field | None = path.fields.get("ending")
            back_to: Field | None = path.fields.get("back_to")
            if ending is not None and ending.value == "back":
                if back_to is None:
                    self.error(path.file, ending.line, "Path-BR-4", "the ending `back` needs `back_to`")
                elif back_to.value not in main_labels:
                    self.error(path.file, back_to.line, "Path-BR-4", "`back_to` is the label of a step of the main success scenario")
            elif back_to is not None:
                self.error(path.file, back_to.line, "Path-BR-4", "`back_to` is written only with the ending `back`")
            for step in path.steps:
                if step.kind == "ReferenceStep":
                    named: Item | None = self.by_qid.get(step.target or "")
                    if named is None or named.kind != "UC":
                        self.item_error(step, "ReferenceStep-BR-1", f"{step.target} names no use case")
                        continue
                    if named.journey:
                        self.item_error(step, "ReferenceStep-BR-1", "a ReferenceStep never names a Journey")
                    if step.name != named.name:
                        self.item_error(step, "ReferenceStep-BR-1", f"the text after the link is the name of {named.id}: {named.name}")
                    if not use_case.journey and named.home_context != use_case.home_context:
                        self.item_error(step, "ReferenceStep-BR-2", "in a use case with a home context, a ReferenceStep names only use cases of that same context")
                    reached.add(named.home_context)
                    if primary is not None and self.related(self.field_target(named, "primary_actor"), primary):
                        acted = True
                else:
                    if use_case.journey:
                        self.item_error(step, "UseCase-BR-5", "every step of a Journey is a ReferenceStep")
                    reached.add(use_case.home_context)
                    self.check_outcomes(step)
                    for problem in self.condition_errors(step.name or ""):
                        self.item_error(step, "UseCase-BR-15", problem)
                    if step.actor is None or step.actor == "System":
                        continue
                    actor: Item | None = self.resolve(f"`{step.actor}`")
                    if actor is None:
                        continue
                    if actor.kind not in ACTORS:
                        self.item_error(step, "ActionStep-BR-2", f"the actor of a step is an Actor or `System`, not a {actor.kind}")
                    if primary is not None and self.related(actor, primary):
                        acted = True
        if primary is not None and not acted:
            self.item_error(use_case, "UseCase-BR-6", "the primary actor is the actor of at least one step")
        if use_case.journey and len(reached - {None}) < 2:
            self.item_error(use_case, "UseCase-BR-4", "a Journey's steps reach more than one context; this use case belongs under the context it reaches")
        self.check_states(use_case)
        self.check_channels(use_case)

    # --- the actors and the outcomes of a step, and the states and channels of a use case

    def is_entity(self, item: Item | None) -> TypeGuard[Item]:
        return item is not None and item.kind == "ModelElement" and field_value(item, TYPE) == "Entity"

    def is_valued(self, item: Item | None) -> TypeGuard[Item]:
        """An Entity or a ValueObject, whose fields hold the values that a use case names."""
        return item is not None and item.kind == "ModelElement" and field_value(item, TYPE) in ("Entity", "ValueObject")

    def is_group(self, item: Item | None) -> TypeGuard[Item]:
        return item is not None and item.kind == "ModelElement" and field_value(item, TYPE) == "EntityGroup"

    def members_of(self, group: Item) -> list[Item]:
        """The items that a RoleGroup or an EntityGroup names in `members`."""
        return [member for label in LABEL.findall(field_value(group, "members") or "") if (member := self.resolve(label)) is not None]

    def entities_of(self, item: Item) -> list[Item]:
        """The Entities that an Entity or an EntityGroup stands for."""
        if self.is_group(item):
            return [member for member in self.members_of(item) if self.is_entity(member)]
        return [item] if self.is_entity(item) else []

    def roles_of(self, actor: Item) -> list[Item]:
        """The Roles that a Role or a RoleGroup stands for."""
        return [member for member in self.members_of(actor) if member.kind == "Role"] if actor.kind == "RoleGroup" else [actor]

    def lifecycles(self, entity: Item) -> dict[str, Field]:
        """The lifecycles of an Entity: each field that `transitions of` moves, with its transitions."""
        return {match.group(1): value for key, value in entity.fields.items() if (match := TRANSITIONS_OF.fullmatch(key)) is not None}

    def transitions(self, value: Field) -> list[re.Match[str]]:
        """The transitions of a lifecycle, `From -> To: when`."""
        return [transition for child in value.bullet.children if (transition := TRANSITION.fullmatch(child.text)) is not None]

    def attribute(self, element: Item, name: str) -> re.Match[str] | None:
        """A field of an element, but the inner fields of its inline ValueObjects, as `ATTRIBUTE` reads it."""
        fields: Field | None = element.fields.get("fields")
        return next((entry for child in (fields.bullet.children if fields is not None else []) if (entry := ATTRIBUTE.fullmatch(child.text)) is not None and entry.group(1) == name), None)

    def lifecycle_of(self, entity: Item, outcome: OutcomeRef) -> str | None:
        """The lifecycle whose state an outcome names: the field of a lifecycle that it names, or the one lifecycle of its Entity."""
        lifecycles: dict[str, Field] = self.lifecycles(entity)
        named: list[str] = [name for name in outcome.fields if name in lifecycles]
        if len(named) == 1:
            return named[0]
        return next(iter(lifecycles)) if len(lifecycles) == 1 else None

    def entered(self, entity: Item, lifecycle: str | None = None) -> set[str]:
        """The states of an Entity that a transition enters, of one lifecycle or of all; the others are where it is created, or what a rule gives."""
        return {transition.group(2) for name, value in self.lifecycles(entity).items() if lifecycle in (None, name) for transition in self.transitions(value)}

    def states_of(self, entity: Item, lifecycle: str | None = None) -> list[str]:
        """The states of an Entity, of one lifecycle or of all: the values of the Enum of each field that `transitions of` moves, in its order."""
        names: list[str] = []
        for name in self.lifecycles(entity):
            if lifecycle in (None, name) and (entry := self.attribute(entity, name)) is not None:
                names += [value for value in self.type_values(entry.group(3) or "") if value not in names]
        return names

    def computed_rule(self, element: Item, name: str) -> Item | None:
        """The rule that computes a field of an element, `computed by [Rule]` after its type; None for a field that no rule computes."""
        entry: re.Match[str] | None = self.attribute(element, name)
        found: re.Match[str] | None = COMPUTED_BY.search(entry.group(3) or "") if entry is not None else None
        return self.resolve(found.group(1)) if found is not None else None

    def given_by_rule(self, entity: Item, lifecycle: str) -> set[str]:
        """The states of a lifecycle that the rows of the decision table of its rule give, if a rule computes it."""
        rule: Item | None = self.computed_rule(entity, lifecycle)
        table: DecisionTable | None = self.decision_table(entity, lifecycle, rule) if rule is not None and rule.kind == "BusinessRule" else None
        return {word for _, _, outcome in (table.rows if table is not None else []) for word in STATE_WORD.findall(outcome)}

    def kinds_of(self, role: Item) -> list[Item]:
        """The Roles that a Role specializes, the nearest first, up to a loop."""
        chain: list[Item] = []
        current: Item | None = self.field_target(role, "specializes")
        while current is not None and current.kind == "Role" and current is not role and current not in chain:
            chain.append(current)
            current = self.field_target(current, "specializes")
        return chain

    def related(self, role: Item | None, other: Item) -> bool:
        """Whether a Role is the other Role, one that specializes it, or the Role that the other specializes; a RoleGroup counts as each of its members."""
        if role is None:
            return False
        if role is other:
            return True
        return any(mine is theirs or theirs in self.kinds_of(mine) or mine in self.kinds_of(theirs) for mine in self.roles_of(role) for theirs in self.roles_of(other))

    def check_role(self, role: Item) -> None:
        if (kept := role.fields.get("kept_as")) is not None:
            contexts: set[str] = set()
            for label in LABEL.findall(kept.value) or [""]:
                target: Item | None = self.resolve(label) if label else None
                if not self.is_entity(target):
                    self.error(role.file, kept.line, "Role-BR-3", "`kept_as` names the Entities of the contexts that keep the people of the Role, as links")
                elif target.container is not None and target.container.qid in contexts:
                    self.error(role.file, kept.line, "Role-BR-3", f"`kept_as` names at most one Entity per context; it names two of `{target.container.qid}`")
                elif target.container is not None:
                    contexts.add(target.container.qid)
        seen: list[Item] = [role]
        current: Item | None = self.field_target(role, "specializes")
        while current is not None and current.kind == "Role":
            if current is role:
                self.error(role.file, role.fields["specializes"].line, "Role-BR-1", "following `specializes` from " + " -> ".join(item.qid for item in [*seen, role]) + " comes back to it")
                return
            if current in seen:
                return
            seen.append(current)
            current = self.field_target(current, "specializes")

    def check_reached(self) -> None:
        """Every state of a lifecycle of an Entity is reached: its initial state, which no transition enters, by any outcome of the Entity, every
        other state by an outcome with that state, or by a row of the decision table of the rule that computes it."""
        written: dict[str, list[OutcomeRef]] = {}
        for step in self.of_kind("ActionStep"):
            for outcome in step.outcomes:
                if (target := self.resolve(outcome.entity)) is not None and outcome.change != "deleted":
                    for entity in self.entities_of(target) or [target]:
                        written.setdefault(entity.qid, []).append(outcome)
        for entity in self.of_kind("ModelElement"):
            if not self.is_entity(entity):
                continue
            outcomes: list[OutcomeRef] = written.get(entity.qid, [])
            for lifecycle, value in self.lifecycles(entity).items():
                entered: set[str] = self.entered(entity, lifecycle)
                given: set[str] = self.given_by_rule(entity, lifecycle)
                reached: set[str | None] = {outcome.state for outcome in outcomes if self.lifecycle_of(entity, outcome) == lifecycle}
                for state in self.states_of(entity, lifecycle):
                    if state in reached or state in given or (state not in entered and outcomes):
                        continue
                    how: str = f"no step writes {entity.qid}, which is created in it" if state not in entered else f"no step has the outcome {entity.qid} `{state}`"
                    self.error(entity.file, value.line, "Entity-BR-4", f"no step reaches the state `{state}` of `{lifecycle}`: {how}")

    def check_lifecycles(self) -> None:
        """A lifecycle is a field of an Enum: `transitions of` names a field of its Entity, of one value, whose type is an Enum, and each state of
        its transitions is a value of that Enum (Entity-BR-3)."""
        for entity in self.of_kind("ModelElement"):
            if not self.is_entity(entity):
                continue
            for name, value in self.lifecycles(entity).items():
                entry: re.Match[str] | None = self.attribute(entity, name)
                if entry is None:
                    self.error(entity.file, value.line, "Entity-BR-3", f"`transitions of {name}` moves a field of {entity.qid}, and it has no field `{name}`")
                    continue
                leading: re.Match[str] | None = LEADING_LABELS.match(entry.group(3) or "")
                target: Item | None = self.resolve(LABEL.findall(leading.group(0))[0]) if leading is not None else None
                if target is None or target.kind != "ModelElement" or field_value(target, TYPE) != "Enum" or entry.group(2):
                    self.error(entity.file, value.line, "Entity-BR-3", f"`{name}` of {entity.qid} is a lifecycle: one value, of an Enum of its states, e.g. `{name}: [`{entity.id}Status`]`")
                    continue
                states: list[str] = self.type_values(entry.group(3) or "")
                for child in value.bullet.children:
                    if (transition := TRANSITION.fullmatch(child.text)) is not None:
                        for state in dict.fromkeys((transition.group(1), transition.group(2))):
                            if state not in states:
                                self.error(entity.file, child.line, "Entity-BR-3", f"`{state}` is no value of {target.qid}, the type of `{name}`")

    def check_computed(self) -> None:
        """A field computed by a rule links a BusinessRule (Attribute-BR-3); the decision table of that rule, if it has one, gives the field, each
        cell a value of its column, and every case of its conditions a row, or, for a field that steps also move, the cases where it stays as it
        is, listed for the author to confirm (BusinessRule-BR-4)."""
        for element in self.of_kind("ModelElement"):
            fields: Field | None = element.fields.get("fields") if self.is_valued(element) else None
            for child in fields.bullet.children if fields is not None else []:
                entry: re.Match[str] | None = ATTRIBUTE.fullmatch(child.text)
                found: re.Match[str] | None = COMPUTED_BY.search(entry.group(3) or "") if entry is not None else None
                rule: Item | None = self.resolve(found.group(1)) if found is not None else None
                if entry is None or rule is None:
                    continue
                if rule.kind != "BusinessRule":
                    self.error(element.file, child.line, "Attribute-BR-3", f"`computed by` links the BusinessRule that computes `{entry.group(1)}`; {rule.qid} is a {rule.kind}")
                    continue
                table: DecisionTable | None = self.decision_table(element, entry.group(1), rule)
                if table is None:
                    continue
                for line, problem in table.problems:
                    self.error(rule.file, line, "BusinessRule-BR-4", problem)
                self.check_cases(element, entry.group(1), rule, table)

    # The decision tables of the rules that compute fields, by the element and the field
    _tables: dict[tuple[str, str], DecisionTable | None] | None = None

    def decision_table(self, element: Item, name: str, rule: Item) -> DecisionTable | None:
        """The decision table of a rule that computes a field of an element, read once; None for a rule in words or a formula, with no table."""
        if self._tables is None:
            self._tables = {}
        key: tuple[str, str] = (element.qid, name)
        if key not in self._tables:
            self._tables[key] = self.read_table(element, name, rule)
        return self._tables[key]

    def rule_lines(self, rule: Item) -> list[tuple[int, str]]:
        """The lines of a rule after its title, each with its number, up to the next title of its level or above, the lines of code fences left out."""
        doc: Doc | None = next((doc for doc in self.docs if doc.path == rule.file), None)
        if doc is None or not 0 < rule.line <= len(doc.lines):
            return []
        level: int = len(doc.lines[rule.line - 1]) - len(doc.lines[rule.line - 1].lstrip("#"))
        lines: list[tuple[int, str]] = []
        fenced: bool = False
        for number in range(rule.line + 1, len(doc.lines) + 1):
            text: str = doc.lines[number - 1]
            heading: re.Match[str] | None = re.match(r"(#{1,6}) ", text)
            if not fenced and heading is not None and len(heading.group(1)) <= level:
                break
            if text.lstrip().startswith("```"):
                fenced = not fenced
            elif not fenced:
                lines.append((number, text))
        return lines

    def read_table(self, element: Item, name: str, rule: Item) -> DecisionTable | None:
        """The decision table of a rule that computes a field: its header, a condition per column, the field in its column `→`, and its rows."""
        lines: list[tuple[int, str]] = self.rule_lines(rule)
        start: int | None = next((index for index, (_, text) in enumerate(lines) if text.startswith("|")), None)
        if start is None:
            return None
        end: int = next((index for index in range(start, len(lines)) if not lines[index][1].startswith("|")), len(lines))
        block: list[tuple[int, str]] = lines[start:end]
        first_row: bool = any(text.strip() == f"- {FIRST_ROW}" for _, text in lines[end:])
        if len(block) < 3:
            return DecisionTable(block[0][0], [], [], first_row, [(block[0][0], f"the decision table of {rule.qid} has a header, its row of dashes, and a row per case")])
        header: list[str] = table_cells(block[0][1])
        problems: list[tuple[int, str]] = []
        outcome: int | None = None
        for index, head in enumerate(header):
            if (found := TABLE_HEAD.fullmatch(head)) is not None and found.group(1) and found.group(2) == name and self.resolve(found.group(3)) is element:
                outcome = index
        if outcome is None:
            problems.append((block[0][0], f"the decision table of {rule.qid} gives the field it computes, in a column `→ `{name}` of the [`{element.id}`]`"))
            return DecisionTable(block[0][0], [], [], first_row, problems)
        conditions: list[int] = [index for index, head in enumerate(header) if not head.startswith("→")]
        columns: list[Column | None] = [self.column(header[index], block[0][0], problems) for index in conditions]
        entry: re.Match[str] | None = self.attribute(element, name)
        values: list[str] = self.type_values(entry.group(3) or "") if entry is not None else []
        rows: list[tuple[int, list[str], str]] = []
        for number, text in block[2:]:
            cells: list[str] = table_cells(text)
            if len(cells) != len(header):
                problems.append((number, f"a row of the decision table has a cell per column, {len(header)}"))
                continue
            for column, cell in zip(columns, [cells[index] for index in conditions]):
                if column is not None and (problem := self.cell_problem(column, cell)) is not None:
                    problems.append((number, problem))
            given: re.Match[str] | None = STATE_WORD.fullmatch(cells[outcome])
            if values and (given is None or given.group(1) not in values):
                problems.append((number, f"`{cells[outcome]}` gives no value of `{name}` of {element.qid}: a value in backticks, one of {', '.join(f'`{value}`' for value in values)}"))
            rows.append((number, [cells[index] for index in conditions], cells[outcome]))
        return DecisionTable(block[0][0], columns, rows, first_row, problems)

    def column(self, head: str, line: int, problems: list[tuple[int, str]]) -> Column | None:
        """A condition of a decision table, a field of an element, after the fields of its path; None for a column headed otherwise, e.g. by a
        variation, which the tool does not read."""
        found: re.Match[str] | None = TABLE_HEAD.fullmatch(head)
        if found is None:
            return None
        path: str = found.group(2)
        current: Item | None = self.resolve(found.group(3))
        many: bool = False
        at_least_one: bool = True
        optional: bool = False
        names: list[str] = path.split(".")
        for index, name in enumerate(names):
            if not self.is_valued(current):
                problems.append((line, f"the column `{path}` names a field of an Entity or a ValueObject, after the fields of its path"))
                return None
            entry: re.Match[str] | None = self.attribute(current, name)
            if entry is None:
                problems.append((line, f"{current.qid} has no field `{name}`, which the column `{path}` names"))
                return None
            mark: str = entry.group(2) or ""
            many = many or mark in ("+", "*")
            at_least_one = at_least_one and mark != "*"
            optional = optional or mark == "?"
            if index < len(names) - 1:
                leading: re.Match[str] | None = LEADING_LABELS.match(entry.group(3) or "")
                current = self.resolve(LABEL.findall(leading.group(0))[0]) if leading is not None else None
            else:
                return Column(path, self.type_values(entry.group(3) or "") or None, many, at_least_one, optional and not many)
        return None

    def cell_problem(self, column: Column, cell: str) -> str | None:
        """What is wrong with a cell of a condition: its form, or a value that its field does not hold."""
        if cell == CELL_ANY:
            return None
        found: re.Match[str] | None = (CELL_QUANTIFIED if column.many else CELL_VALUES).fullmatch(cell)
        if found is None:
            if column.many:
                return f"a cell of `{column.path}`, a collection, is `-`, or `all`, `any`, or `none`, then values in backticks joined by `or`, e.g. `all `Finished` or `Cancelled``"
            return f"a cell of `{column.path}` is `-`, or values in backticks joined by `or`, with `not` before them for any other value, e.g. `not `City``"
        unknown: list[str] = [word for word in STATE_WORD.findall(found.group(2)) if column.values is not None and word not in column.values]
        return f"`{unknown[0]}` is no value of `{column.path}`" if unknown else None

    def cell_matches(self, column: Column, cell: str, case: frozenset[str] | str | None) -> bool:
        """Whether a cell of a condition matches a case: the values that a collection holds, or the value of a field of one value, None for none."""
        if cell == CELL_ANY:
            return True
        if isinstance(case, frozenset):
            quantified: re.Match[str] | None = CELL_QUANTIFIED.fullmatch(cell)
            if quantified is None:
                return False
            words: set[str] = set(STATE_WORD.findall(quantified.group(2)))
            return {"all": case <= words, "any": bool(case & words), "none": not case & words}[quantified.group(1)]
        listed: re.Match[str] | None = CELL_VALUES.fullmatch(cell)
        if listed is None:
            return False
        hit: bool = case in STATE_WORD.findall(listed.group(2))
        return not hit if listed.group(1) else hit

    def cases(self, column: Column) -> list[frozenset[str] | str | None]:
        """The cases of a condition: each set of the values that a collection holds, of one or more when it is never empty, or each value of a field
        of one value, and none when it is optional."""
        values: list[str] = column.values or []
        if column.many:
            return [frozenset(chosen) for size in range(1 if column.at_least_one else 0, len(values) + 1) for chosen in combinations(values, size)]
        return [*values, *([None] if column.optional else [])]

    def describe_case(self, columns: list[Column], case: tuple[frozenset[str] | str | None, ...]) -> str:
        parts: list[str] = []
        for column, value in zip(columns, case):
            if isinstance(value, frozenset):
                parts.append(f"`{column.path}` {{{', '.join(f'`{name}`' for name in column.values or [] if name in value)}}}")
            else:
                parts.append(f"`{column.path}` {'none' if value is None else f'`{value}`'}")
        return ", ".join(parts)

    def check_cases(self, element: Item, name: str, rule: Item, table: DecisionTable) -> None:
        """Every case of the conditions of a decision table, when each is a field whose values can be listed: rows that overlap give the same
        outcome, unless its first row that matches gives it; and a case that no row matches is an error for a field that only its rule gives, and
        a note for a field that steps also move, which stays as it is."""
        columns: list[Column] = [column for column in table.columns if column is not None and column.values is not None]
        if not table.rows or not columns or len(columns) != len(table.columns):
            return
        domains: list[list[frozenset[str] | str | None]] = [self.cases(column) for column in columns]
        total: int = 1
        for domain in domains:
            total *= len(domain)
        if total > MAX_CASES:
            return
        unmatched: list[tuple[frozenset[str] | str | None, ...]] = []
        overlaps: dict[tuple[int, int], str] = {}
        for case in product(*domains):
            hits: list[tuple[int, list[str], str]] = [row for row in table.rows if all(self.cell_matches(column, cell, value) for column, cell, value in zip(columns, row[1], case))]
            if not hits:
                unmatched.append(case)
            elif not table.first_row and (other := next((row for row in hits if row[2] != hits[0][2]), None)) is not None:
                overlaps.setdefault((hits[0][0], other[0]), self.describe_case(columns, case))
        for (first, second), case_text in overlaps.items():
            self.error(rule.file, second, "BusinessRule-BR-4", f"the rows of lines {first} and {second} both match {case_text}, and give different outcomes; rows that overlap give the same outcome, unless the bullet `- {FIRST_ROW}` under the table reads it by its first row")
        if not unmatched:
            return
        listed: str = "; ".join(self.describe_case(columns, case) for case in unmatched[:6]) + ("; …" if len(unmatched) > 6 else "")
        if name in self.lifecycles(element):
            self.notes.append(f"{self.rel(rule.file)}:{table.line}: no row of {rule.qid} matches {len(unmatched)} case(s), in which `{name}` of {element.qid} stays as it is; confirm them: {listed}")
        else:
            self.error(rule.file, table.line, "BusinessRule-BR-4", f"no row of {rule.qid} matches {len(unmatched)} case(s), and only this rule gives `{name}` of {element.qid}: {listed}")

    def type_values(self, type_text: str) -> list[str]:
        """The values of a field, from its type: `true` and `false` of a `bool`, those it lists after `one of`, and those of the Enum or the
        Variation that it links, the variants and the groups of a Variation."""
        if type_text.startswith("bool"):
            return ["true", "false"]
        if type_text.startswith("one of "):
            return STATE_WORD.findall(type_text)
        names: list[str] = []
        if (leading := LEADING_LABELS.match(type_text)) is not None:
            for label in LABEL.findall(leading.group(0)):
                target: Item | None = self.resolve(label)
                if target is not None and target.kind == "Variation":
                    names += [*variants_of(target), *groups_of(target)]
                elif target is not None and target.kind == "ModelElement" and field_value(target, TYPE) == "Enum":
                    names += [name.strip() for name in (field_value(target, "values") or "").split(",")]
        return names

    def values_of(self, element: Item) -> list[str]:
        """The values that the fields of an Entity or a ValueObject hold, its inner fields too, see `type_values`."""
        return [name for bullet in self.attribute_bullets(element) if (entry := ATTRIBUTE.fullmatch(bullet.text)) is not None for name in self.type_values(entry.group(3) or "")]

    def field_values(self, element: Item, name: str) -> list[str] | None:
        """The values of one field of an element, see `type_values`; None when the element has no such field."""
        for bullet in self.attribute_bullets(element):
            if (entry := ATTRIBUTE.fullmatch(bullet.text)) is not None and entry.group(1) == name:
                return self.type_values(entry.group(3) or "")
        return None

    def field_states(self, text: str) -> tuple[list[tuple[Item, str]], list[str]]:
        """The states that a text names in backticks, each with the linked Entity that has it, and the words in backticks that are neither a
        state nor a value of a field of a linked Entity or ValueObject; the value of a condition on one field is checked by `condition_errors`."""
        elements: list[Item] = [item for label in LABEL.findall(text) if self.is_valued(item := self.resolve(label))]
        found: list[tuple[Item, str]] = []
        unknown: list[str] = []
        for word in STATE_WORD.findall(CONDITION.sub("", text)):
            owners: list[Item] = [element for element in elements if self.is_entity(element) and word in self.states_of(element)]
            found += [(owner, word) for owner in owners]
            if not owners and not any(word in self.values_of(element) for element in elements):
                unknown.append(word)
        return found, unknown

    def condition_errors(self, text: str) -> list[str]:
        """What is wrong with each condition on one field that a text writes, e.g. `[`Element`].field is `value`` (UseCase-BR-15)."""
        return [problem for condition in CONDITION.finditer(text) if (problem := self.condition_problem(condition)) is not None]

    def condition_problem(self, condition: re.Match[str]) -> str | None:
        """What is wrong with one condition: an element that is no Entity or ValueObject, a field of its path that it does not have, a value that
        the field does not hold, `has` or `has no` on a field of one value, or a path through a collection without `all of`, `any of`, or `none of`
        before it, or with one before a path through none (UseCase-BR-15)."""
        quantifier, label, path, operator, written = condition.groups()
        current: Item | None = self.resolve(label)
        if current is None:
            # BR-9 reports a link that names no item
            return None
        names: list[str] = path.split(".")
        through: bool = False
        for index, name in enumerate(names):
            if current is None:
                return f"the path `{path}` goes through a field that links no Entity or ValueObject, before `{name}`"
            if not self.is_valued(current):
                return f"a condition names a field of an Entity or a ValueObject, after the fields of its path, and {current.qid} is of type {field_value(current, TYPE) or current.kind}"
            entry: re.Match[str] | None = self.attribute(current, name)
            if entry is None:
                return f"{current.qid} has no field `{name}`, which the condition on `{path}` names"
            many: bool = (entry.group(2) or "") in ("+", "*")
            if index < len(names) - 1:
                through = through or many
                leading: re.Match[str] | None = LEADING_LABELS.match(entry.group(3) or "")
                current = self.resolve(LABEL.findall(leading.group(0))[0]) if leading is not None else None
                continue
            if operator.startswith("has") and (not many or through or quantifier):
                return f"`{operator}` is for a field of several values, `{path}` itself, with no `all of`, `any of`, or `none of`; for a field of one value, `is` or `is not`"
            if not operator.startswith("has") and many and not through and not quantifier:
                return f"`{operator}` is for a field of one value, and `{path}` holds several; `has` or `has no`"
            if not operator.startswith("has") and (through or many) != bool(quantifier):
                return f"a condition on `{path}`, through a collection, starts with `all of`, `any of`, or `none of`" if not quantifier else f"`{quantifier} of` is for a path through a collection, and `{path}` holds one value"
            values: list[str] = self.type_values(entry.group(3) or "")
            unknown: list[str] = [word for word in SCOPE_VALUE.findall(written) if values and word not in values]
            return f"`{unknown[0]}` is no value of {current.qid}.{name}" if unknown else None
        return None

    def conditions_of(self, item: Item) -> list[str]:
        """The conditions of the `applies_when` of an item, as written: its value, or a sub-bullet each."""
        value: Field | None = item.fields.get(APPLIES_WHEN)
        if value is None:
            return []
        return [value.value] if value.value else [child.text for child in value.bullet.children]

    def channel_actors(self, channel: Item) -> list[Item]:
        """Who uses a channel: the actors of its channel grants, a RoleGroup as each of its members (ChannelGrant)."""
        found: list[Item] = []
        for grant in self.of_kind("ChannelGrant"):
            if grant.rule is not channel:
                continue
            for label in LABEL.findall(field_value(grant, "actors") or ""):
                if (actor := self.resolve(label)) is not None:
                    found += [member for member in (self.roles_of(actor) if actor.kind in ROLES else [actor]) if member not in found]
        return found

    def check_channel_grants(self) -> None:
        """Every channel has a channel grant at least, under `## Channel grants`, as a channel is used only by the actors of its channel grants
        (ChannelGrant-BR-1)."""
        held: set[str] = {grant.rule.qid for grant in self.of_kind("ChannelGrant") if grant.rule is not None}
        for channel in self.of_kind("Channel"):
            if channel.qid not in held:
                self.item_error(channel, "ChannelGrant-BR-1", f"a channel is used only by the actors of its channel grants: `## {CHANNEL_GRANTS}` with `### {channel.id}-CG-1` and its `- actors:`")

    def check_applies_when(self, item: Item, value: Field) -> None:
        """An `applies_when` of an item, or the `when` of a grant: one condition, or a sub-bullet each for several, each a condition on a field in
        the form of UseCase-BR-15, with a field and values that its element has (SpecificationItem-BR-14, EntityGrant-BR-7, ChannelGrant-BR-2)."""
        key: str = WHEN if item.kind in ("EntityGrant", "ChannelGrant") else APPLIES_WHEN
        rule: str = "EntityGrant-BR-7" if item.kind == "EntityGrant" else "ChannelGrant-BR-2" if item.kind == "ChannelGrant" else "SpecificationItem-BR-14"
        if value.value and value.bullet.children:
            # The rule written out, so that the rules that uspecs.py checks are read from its calls
            self.error(item.file, value.line, "EntityGrant-BR-7" if rule == "EntityGrant-BR-7" else "ChannelGrant-BR-2" if rule == "ChannelGrant-BR-2" else "SpecificationItem-BR-14",
                       f"`{key}` has one condition after it, or a sub-bullet each, not both")
            return
        entries: list[tuple[str, int]] = [(value.value, value.line)] if value.value else [(child.text, child.line) for child in value.bullet.children]
        if not entries:
            self.error(item.file, value.line, "SpecificationItem-BR-7", f"`{key}` has no value")
        for text, line in entries:
            condition: re.Match[str] | None = CONDITION.fullmatch(text)
            if condition is None:
                self.error(item.file, line, rule, f"a condition of `{key}` is a field of a linked element and its values, e.g. [`QRCode`].tips is `true`, with `is not`, `has`, `has no`, or `all of`, `any of`, or `none of` before a path through a collection")
            elif (problem := self.condition_problem(condition)) is not None:
                self.error(item.file, line, rule, problem)

    def check_actors(self, step: Item) -> None:
        """The combination of the Actors and Contexts that an ActionStep links, which gives who provides its service and who consumes it."""
        use_case: Item | None = step.uc
        if use_case is None or use_case.journey:
            return
        linked: list[Item] = []
        channels: list[Item] = []
        for label in LABEL.findall(step.name or ""):
            if (item := self.resolve(label)) is not None and item.kind in ("Role", "RoleGroup", "ExternalSystem", "Context") and item not in linked:
                linked.append(item)
            elif item is not None and item.kind == "Channel" and item not in channels:
                channels.append(item)
        roles: list[Item] = [item for item in linked if item.kind in ROLES]
        systems: int = sum(1 for item in linked if item.kind == "ExternalSystem")
        contexts: int = sum(1 for item in linked if item.kind == "Context")
        actor: Item | None = self.resolve(f"`{step.actor}`") if step.actor not in (None, "System") else None
        if actor is not None and actor.kind == "ExternalSystem" and linked == [actor]:
            # An ExternalSystem that calls the product: through the channel the step names, which stands for our side
            if SYSTEM.search(step.name or ""):
                self.item_error(step, "ActionStep-BR-7", "a step of an ExternalSystem names the channel of the product that it calls, never the System; what it returns to the System is part of the step of the System, e.g. \"System reads the catalog from the [`POS`]\"")
            elif len(channels) != 1:
                self.item_error(step, "ActionStep-BR-7", "a step of an ExternalSystem names the one channel of the product that it calls, e.g. \"[`PaymentProvider`] confirms the [`Payment`] through the [`PaymentWebhook`]\"")
            else:
                step.via = channels[0]
            return
        if step.actor == "System" or SYSTEM.search(step.name or ""):
            if len(linked) > 1:
                self.item_error(step, "ActionStep-BR-8", "a step of the System serves one consumer; one that serves " + ", ".join(item.qid for item in linked) + " is several steps")
            elif contexts:
                self.item_error(step, "ActionStep-BR-7", "the System and a Context are not a combination of actors; a Context serves a Role that the step names")
            elif roles:
                step.served = roles[0]
            elif not systems:
                step.served = self.field_target(use_case, "primary_actor")
        elif not linked:
            return
        elif len(roles) == 1 and len(linked) == 1:
            step.served = roles[0]
        elif len(roles) == 1 and contexts == 1 and len(linked) == 2:
            step.served = roles[0]
        elif (len(roles) == 1 and systems == 1 and len(linked) == 2) or (len(roles) == 2 and len(linked) == 2):
            step.outside = True
        elif not (systems == 1 and len(linked) == 1):
            self.item_error(step, "ActionStep-BR-7", "the Actors and Contexts a step links are one of the combinations of the rule; it links " + ", ".join(item.qid for item in linked))

    def check_outcomes(self, step: Item) -> None:
        use_case: Item | None = step.uc
        sentence: list[Item | None] = [self.resolve(label) for label in LABEL.findall(step.name or "")]
        for outcome in step.outcomes:
            entity: Item | None = self.resolve(outcome.entity)
            if entity is None:
                continue
            group: bool = self.is_group(entity)
            if not self.is_entity(entity) and not group:
                self.error(step.file, outcome.line, "Outcome-BR-2", f"an outcome names an Entity or an EntityGroup; {entity.qid} is a {field_value(entity, TYPE) or entity.kind}")
                continue
            members: list[Item] = self.entities_of(entity)
            if outcome.state is not None and any(len(self.lifecycles(member)) > 1 and self.lifecycle_of(member, outcome) is None for member in members):
                self.error(step.file, outcome.line, "Outcome-BR-3", f"{entity.qid} has lifecycles of {', '.join(f'`{name}`' for name in self.lifecycles(entity))}; an outcome names the field whose state it gives, e.g. `[`{entity.qid}`].{next(iter(self.lifecycles(entity)), 'status')} `{outcome.state}``")
            elif outcome.state is not None and any(outcome.state not in self.states_of(member, self.lifecycle_of(member, outcome)) for member in members):
                self.error(step.file, outcome.line, "Outcome-BR-3", f"`{outcome.state}` is not a state of {'each Entity of ' if group else ''}{entity.qid}")
            for member in [] if group else members:
                self.check_computed_outcome(step, outcome, member)
            if group and outcome.fields:
                self.error(step.file, outcome.line, "Outcome-BR-4", f"an outcome of an EntityGroup names no fields, as its Entities have fields of their own; a step that writes one field names the Entity")
            elif not group:
                names: list[str] = self.field_names(entity)
                for name, count in Counter(outcome.fields).items():
                    if name not in names:
                        self.error(step.file, outcome.line, "Outcome-BR-4", f"`{name}` is not a field of {entity.qid}; its fields are {', '.join(f'`{known}`' for known in names) or 'none'}")
                    elif count > 1:
                        self.error(step.file, outcome.line, "Outcome-BR-4", f"field `{name}` of {entity.qid} is named {count} times")
            if outcome.change == "deleted" and (outcome.fields or outcome.state is not None):
                self.error(step.file, outcome.line, "Outcome-BR-5", "an outcome `deleted` names no fields and no state: the record is gone; a record that stays with a status moves into a state")
            elif outcome.change is None and outcome.state is not None and any(
                (lifecycle := self.lifecycle_of(member, outcome)) is not None
                and outcome.state in self.states_of(member, lifecycle)
                and outcome.state not in self.entered(member, lifecycle)
                and outcome.state not in self.given_by_rule(member, lifecycle)
                for member in members
            ):
                self.error(step.file, outcome.line, "Outcome-BR-5", f"no transition of {entity.qid} enters `{outcome.state}`, so this step creates it: `new [`{entity.qid}`] `{outcome.state}``")
            if use_case is not None and not use_case.journey and entity.container is not None and entity.container.id != use_case.home_context:
                self.error(step.file, outcome.line, "ActionStep-BR-4", f"a step changes only its home context, `{use_case.home_context}`; {entity.qid} is of `{entity.container.id}`, which a use case of its own changes, joined by a Journey")
            if entity not in sentence:
                self.error(step.file, outcome.line, "ActionStep-BR-11", f"the outcome {entity.qid} is also linked in the sentence of the step")

    def check_computed_outcome(self, step: Item, outcome: OutcomeRef, entity: Item) -> None:
        """No step writes a field that a rule computes: it names no such field, and moves a lifecycle that a rule computes only by one of its
        transitions, or creates its Entity in a state that neither a transition enters nor its rule gives (Attribute-BR-3)."""
        lifecycle: str | None = self.lifecycle_of(entity, outcome) if outcome.state is not None else None
        for name in outcome.fields:
            if name != lifecycle and (rule := self.computed_rule(entity, name)) is not None:
                self.error(step.file, outcome.line, "Attribute-BR-3", f"`{name}` of {entity.qid} is computed by [{rule.qid}], and no step writes it")
        if lifecycle is None or outcome.state is None or (rule := self.computed_rule(entity, lifecycle)) is None:
            return
        if outcome.state in self.given_by_rule(entity, lifecycle) and outcome.state not in self.entered(entity, lifecycle):
            self.error(step.file, outcome.line, "Attribute-BR-3", f"`{outcome.state}` of `{lifecycle}` of {entity.qid} is given by its rule [{rule.qid}]; a step moves it only by a transition of `transitions of {lifecycle}`")

    def requested(self, step: Item, answer: Item | None) -> list[tuple[Item, list[str] | None, str]]:
        """What a request asks for, each an Entity, its fields or none for all, and an operation: the Entities that the step links, with `see` when its
        answer writes nothing, and the Entities that it and its answer write, with the operation of each outcome; a change into a state that names no
        fields changes no field."""
        found: list[tuple[Item, list[str] | None, str]] = []
        outcomes: list[OutcomeRef] = [*step.outcomes, *(answer.outcomes if answer is not None else [])]
        if not outcomes:
            for label in LABEL.findall(step.name or ""):
                if (target := self.resolve(label)) is not None:
                    found += [(entity, None, "see") for entity in self.entities_of(target)]
        for outcome in outcomes:
            if (target := self.resolve(outcome.entity)) is not None:
                fields: list[str] | None = outcome.fields or ([] if outcome.change is None and outcome.state is not None else None)
                found += [(entity, fields, OPERATIONS[outcome.change]) for entity in self.entities_of(target)]
        return found

    def grant_masks(self) -> list[Mask]:
        """Each grant as a mask: who it is for, a RoleGroup counted as each of its members, whether it is a default, the Entities it covers and those
        it leaves out, each with its fields or none for all, and its operations."""
        masks: list[Mask] = []
        for grant in self.of_kind("EntityGrant"):
            actors: list[Item] = []
            for label in LABEL.findall(field_value(grant, "actors") or ""):
                if (actor := self.resolve(label)) is not None:
                    actors += [member for member in (self.roles_of(actor) if actor.kind in ROLES else [actor]) if member not in actors]
            broad, covered = self.scope_of(field_value(grant, "entities") or "")
            excluded: list[tuple[Item, list[str] | None]] = self.scope_of(field_value(grant, "except") or "")[1] if field_value(grant, "except") else []
            operations: set[str] = {name.strip() for name in (field_value(grant, "operations") or "").split(",") if name.strip()}
            masks.append(Mask(grant, actors, broad, covered, excluded, operations))
        return masks

    def enables(self, mask: Mask, entity: Item, fields: list[str] | None, operation: str) -> bool:
        """Whether a grant enables a request on an Entity, at least in part: its operation, an Entity of its scope with a field that it does not leave
        out; fields none is all of them, and an empty list none of them, a change of state only."""
        if operation not in mask.operations:
            return False
        scopes: list[list[str] | None] = [scope for scoped, scope in mask.covered if scoped is entity]
        if not any(scope is None or fields is None or bool(set(fields) & set(scope)) for scope in scopes):
            return False
        return not any(left is entity and (scope is None or (fields is not None and len(fields) > 0 and set(fields) <= set(scope))) for left, scope in mask.excluded)

    def granted(self, masks: list[Mask], entity: Item, fields: list[str] | None, operation: str) -> bool:
        """Whether the grants of an actor cover a request on an Entity: `see`, or a change of state only, when one of them enables it at least in part;
        a write of fields when they enable every field that it writes, each by one of them; a write that names no fields, every field, when one of
        them has the whole Entity in its scope."""
        if operation == "see" or fields == []:
            return any(self.enables(mask, entity, fields, operation) for mask in masks)
        if fields is None:
            return any(
                operation in mask.operations
                and any(scoped is entity and scope is None for scoped, scope in mask.covered)
                and not any(left is entity and scope is None for left, scope in mask.excluded)
                for mask in masks
            )
        return all(any(self.enables(mask, entity, [name], operation) for mask in masks) for name in fields)

    def covers_all(self, mask: Mask, entity: Item, fields: list[str] | None, operation: str) -> bool:
        """Whether a grant enables all of an Entity, or all of its fields that `fields` names, in an operation, leaving nothing of them out."""
        if operation not in mask.operations:
            return False
        if not any(scoped is entity and (scope is None or (fields is not None and set(fields) <= set(scope))) for scoped, scope in mask.covered):
            return False
        return not any(left is entity and (scope is None or fields is None or bool(set(fields) & set(scope))) for left, scope in mask.excluded)

    def grants_of(self, masks: list[Mask], actor: Item) -> list[Mask]:
        """The grants of a Role, directly, through its RoleGroup, or of a Role that it specializes, or of an ExternalSystem."""
        kinds: list[Item] = self.kinds_of(actor) if actor.kind == "Role" else []
        return [mask for mask in masks if actor in mask.actors or any(kind in mask.actors for kind in kinds)]

    def check_grants(self) -> None:
        """The scope of each grant, a narrow grant that another covers, the words in backticks of its description, and every request of a restricted
        actor: covered by a grant, citing the narrow grants that enable it and no default grant (EntityGrant-BR-1 to EntityGrant-BR-4)."""
        masks: list[Mask] = self.grant_masks()
        for mask in masks:
            grant: Item = mask.grant
            scope: str = field_value(grant, "entities") or ""
            kinds: set[bool] = {target.kind == "Context" for match in ENTITY_REF.finditer(scope) if (target := self.resolve(f"`{match.group(1)}`")) is not None}
            if scope.strip() != ALL and len(kinds) > 1:
                self.item_error(grant, "EntityGrant-BR-1", "a scope is broad, `all` or contexts, or narrow, entity groups, Entities, or fields, never both; write two grants")
            left_out: str = field_value(grant, "except") or ""
            if left_out and not mask.broad:
                self.item_error(grant, "EntityGrant-BR-1", "`except` goes with a scope of `all` or contexts only")
            if left_out.strip() == ALL or any((target := self.resolve(f"`{match.group(1)}`")) is not None and target.kind == "Context" for match in ENTITY_REF.finditer(left_out)):
                self.item_error(grant, "EntityGrant-BR-1", "`except` leaves out entity groups, Entities, or fields of an Entity, never `all` or a context")
            for word in self.field_states(grant.description)[1]:
                self.item_error(grant, "EntityGrant-BR-4", f"`{word}` in the description is neither a state nor a value of a field of an Entity that it links")
            if mask.broad:
                continue
            for other in masks:
                if other is not mask and set(other.actors) & set(mask.actors) and mask.covered and all(
                    self.covers_all(other, entity, fields, operation) for entity, fields in mask.covered for operation in mask.operations
                ):
                    self.item_error(grant, "EntityGrant-BR-3", f"{other.grant.qid} covers {grant.qid} already; leave its scope out of {other.grant.qid}, by `except`")
                    break
        if not masks:
            return
        for use_case in self.of_kind("UC"):
            for path in use_case.paths:
                for index, step in enumerate(path.steps):
                    if step.kind != "ActionStep" or step.actor in (None, "System"):
                        continue
                    actor: Item | None = self.resolve(f"`{step.actor}`")
                    if actor is None or actor.kind not in ACTORS:
                        continue
                    members: list[Item] = self.roles_of(actor) if actor.kind in ROLES else [actor]
                    following: Item | None = path.steps[index + 1] if index + 1 < len(path.steps) else None
                    answer: Item | None = following if following is not None and following.kind == "ActionStep" and following.actor == "System" else None
                    asked: list[tuple[Item, list[str] | None, str]] = self.requested(step, answer)
                    cited: set[str] = {upstream.id for upstream in step.upstreams}
                    mine: list[Mask] = [mask for mask in masks if any(mask in self.grants_of(masks, member) for member in members)]
                    for mask in mine:
                        if mask.broad and mask.grant.qid in cited:
                            self.item_error(step, "EntityGrant-BR-2", f"{mask.grant.qid} is a default grant, over `all` or contexts, and is cited nowhere")
                        elif not mask.broad and mask.grant.qid not in cited and any(self.enables(mask, entity, fields, operation) for entity, fields, operation in asked):
                            self.item_error(step, "EntityGrant-BR-2", f"this request is enabled by {mask.grant.qid}, a narrow grant; it cites it, `([{mask.grant.qid}])`")
                    reported: set[tuple[str, str]] = set()
                    for entity, fields, operation in asked:
                        if (entity.qid, operation) in reported:
                            continue
                        if all(self.grants_of(masks, member) and not self.granted(self.grants_of(masks, member), entity, fields, operation) for member in members):
                            reported.add((entity.qid, operation))
                            what: str = f"{entity.qid}.({', '.join(fields)})" if fields else entity.qid
                            self.item_error(step, "EntityGrant-BR-2", f"no grant of {', '.join(member.qid for member in members)} covers {operation} on {what}; grant it, or the use case refuses it")

    def check_states(self, use_case: Item) -> None:
        for key in STATE_FIELDS:
            value: Field | None = use_case.fields.get(key)
            if value is None:
                continue
            for word in self.field_states(value.value)[1]:
                self.error(use_case.file, value.line, "UseCase-BR-15", f"`{word}` in `{key}` is neither a state nor a value of a field of an Entity or a ValueObject linked in it")
            for problem in self.condition_errors(value.value):
                self.error(use_case.file, value.line, "UseCase-BR-15", f"in `{key}`, {problem}")

    def check_channels(self, use_case: Item) -> None:
        listed: list[Item] = [item for label in LABEL.findall(field_value(use_case, "channels") or "") if (item := self.resolve(label)) is not None and item.kind == "Channel"]
        guarantee: Field | None = use_case.fields.get("success_guarantee")
        for label in LABEL.findall(guarantee.value if guarantee is not None else ""):
            if (channel := self.resolve(label)) is not None and channel.kind == "Channel" and channel not in listed and guarantee is not None:
                self.error(use_case.file, guarantee.line, "UseCase-BR-17", f"the success guarantee links {channel.qid}, which is not one of the channels of the use case")
        for path in use_case.paths:
            for step in path.steps:
                if step.via is None:
                    continue
                if step.via not in listed:
                    self.item_error(step, "UseCase-BR-11", f"the step names {step.via.qid}, which is not one of the channels of the use case")
                caller: Item | None = self.resolve(f"`{step.actor}`")
                if caller is not None and (granted := self.channel_actors(step.via)) and caller not in granted:
                    self.item_error(step, "UseCase-BR-16", f"the step of {caller.qid} names {step.via.qid}, whose channel grants do not name it")
        if not listed or any(not self.channel_actors(channel) for channel in listed):
            return
        actors: list[Item] = [actor for channel in listed for actor in self.channel_actors(channel)]
        for path in use_case.paths:
            for step in path.steps:
                if step.served is not None and not any(self.related(step.served, actor) for actor in actors):
                    self.item_error(step, "UseCase-BR-16", f"the step serves {step.served.qid}, who uses none of the channels of the use case: " + ", ".join(channel.qid for channel in listed))

    # --- variations

    def scopes(self, item: Item) -> dict[str, tuple[Item, list[str]]]:
        """The variations that the `applies_in` of an item names, by their qualified IDs, each with the values it names of it."""
        found: dict[str, tuple[Item, list[str]]] = {}
        for part in (field_value(item, APPLIES_IN) or "").split("; "):
            scope: re.Match[str] | None = SCOPE.fullmatch(part)
            variation: Item | None = self.resolve(f"`{scope.group(1)}`") if scope is not None else None
            if scope is not None and variation is not None and variation.kind == "Variation":
                found.setdefault(variation.qid, (variation, SCOPE_VALUE.findall(scope.group(2))))
        return found

    def holds_in(self, variation: Item, values: list[str]) -> set[str]:
        """The variants where values of a variation hold: the variants named, those of the groups named, and the regions within them."""
        variants: dict[str, str | None] = variants_of(variation)
        groups: dict[str, list[str]] = groups_of(variation)
        named: set[str] = {member for value in values for member in groups.get(value, [value])}
        result: set[str] = set()
        for name in variants:
            current: str | None = name
            seen: set[str] = set()
            while current is not None and current not in seen:
                if current in named:
                    result.add(name)
                    break
                seen.add(current)
                current = variants.get(current)
        return result

    def context_of(self, use_case: Item | None) -> Item | None:
        """The home context of a use case, if any."""
        if use_case is None or use_case.home_context is None:
            return None
        return next((context for context in self.of_kind("Context") if context.id == use_case.home_context), None)

    def runs_in(self, item: Item) -> dict[str, tuple[Item, list[str]]]:
        """Where a use case, a path, or a step runs: the `applies_in` of the context of its use case, that of its use case, and that of its path,
        each winning for a variation it names."""
        use_case: Item | None = self.owner(item)
        found: dict[str, tuple[Item, list[str]]] = {}
        if (context := self.context_of(use_case)) is not None:
            found.update(self.scopes(context))
        if use_case is not None:
            found.update(self.scopes(use_case))
        path: Item | None = item if item.kind == "Path" else item.path
        if path is not None:
            found.update(self.scopes(path))
        return found

    def runs_outside(self, runs: dict[str, tuple[Item, list[str]]], variation: Item, values: list[str]) -> str | None:
        """Where a site runs outside the variants where values of a variation hold: everywhere, or also in some variants; None when it runs within them."""
        holds: set[str] = self.holds_in(variation, values)
        if not holds:
            # Values that name no variant are reported by Variation-BR-2
            return None
        where: tuple[Item, list[str]] | None = runs.get(variation.qid)
        if where is None:
            return "everywhere"
        outside: set[str] = self.holds_in(variation, where[1]) - holds
        return "also in " + ", ".join(f"`{name}`" for name in sorted(outside)) if outside else None

    def check_scope(self, item: Item, value: Field) -> None:
        """An `applies_in`: a linked Variation, then its variants or groups in backticks, with `; ` before another variation."""
        if not value.value:
            self.error(item.file, value.line, "SpecificationItem-BR-7", f"`{APPLIES_IN}` has no value")
            return
        seen: set[str] = set()
        for part in value.value.split("; "):
            scope: re.Match[str] | None = SCOPE.fullmatch(part)
            if scope is None:
                self.error(item.file, value.line, "Variation-BR-7", f"`{APPLIES_IN}` is a linked Variation, then its values in backticks, separated by commas, with `; ` before another variation, e.g. [`Market`] `Austria`")
                continue
            variation: Item | None = self.resolve(f"`{scope.group(1)}`")
            if variation is None:
                # BR-9 reports a link that names no item
                continue
            if variation.kind != "Variation":
                self.error(item.file, value.line, "Variation-BR-7", f"`{APPLIES_IN}` names a Variation first; [`{scope.group(1)}`] is a {variation.kind}")
                continue
            if variation.qid in seen:
                self.error(item.file, value.line, "Variation-BR-7", f"`{APPLIES_IN}` names {variation.qid} more than once")
            seen.add(variation.qid)
            known: set[str] = set(variants_of(variation)) | set(groups_of(variation))
            for name in SCOPE_VALUE.findall(scope.group(2)):
                if name not in known:
                    self.error(item.file, value.line, "Variation-BR-2", f"`{name}` is no variant or group of {variation.qid}")

    def check_variation(self, variation: Item) -> None:
        """The form of the variants and the groups of a Variation, each name once in it, and each group of two or more of its variants."""
        lines: dict[str, list[int]] = {}

        def walk(bullets: list[Bullet]) -> None:
            for bullet in bullets:
                if (entry := VARIANT.fullmatch(bullet.text)) is None:
                    self.error(variation.file, bullet.line, "Variation-BR-7", "a variant is a PascalCase name, then `: ` and words if any; a region is nested under its variant")
                    continue
                lines.setdefault(entry.group(1), []).append(bullet.line)
                walk(bullet.children)

        variants: Field | None = variation.fields.get("variants")
        walk(variants.bullet.children if variants is not None else [])
        known: set[str] = set(lines)
        groups: Field | None = variation.fields.get("groups")
        listed: list[tuple[list[str], int]] = []
        for bullet in groups.bullet.children if groups is not None else []:
            if (entry := GROUP.fullmatch(bullet.text)) is None or bullet.children:
                self.error(variation.file, bullet.line, "Variation-BR-7", "a group is a PascalCase name, `: `, then the variants it lists, separated by commas")
                continue
            lines.setdefault(entry.group(1), []).append(bullet.line)
            listed.append(([name.strip() for name in entry.group(2).split(",")], bullet.line))
        for name, found in lines.items():
            if len(found) > 1:
                self.error(variation.file, found[1], "Variation-BR-7", f"`{name}` is named {len(found)} times in {variation.qid}")
        group_names: set[str] = set(lines) - known
        for members, line in listed:
            if len(set(members)) < 2:
                self.error(variation.file, line, "Variation-BR-6", "a group lists two or more variants")
            for member in members:
                if member in group_names:
                    self.error(variation.file, line, "Variation-BR-6", f"a group lists variants, not the group `{member}`")
                elif member not in known:
                    self.error(variation.file, line, "Variation-BR-6", f"`{member}` is no variant of {variation.qid}")

    def check_variations(self) -> None:
        """Every variant and every group is named in an `applies_in`, and an item scoped to variants is cited only where its path runs in them."""
        named: dict[str, set[str]] = {}
        for item in self.items:
            for qid, (variation, values) in self.scopes(item).items():
                groups: dict[str, list[str]] = groups_of(variation)
                named.setdefault(qid, set()).update(values, *(groups.get(value, []) for value in values))
        for variation in self.of_kind("Variation"):
            used: set[str] = named.get(variation.qid, set())
            for name in [*variants_of(variation), *groups_of(variation)]:
                if name not in used:
                    self.item_error(variation, "Variation-BR-4", f"no item names `{name}` of {variation.qid} in its `{APPLIES_IN}`, directly or through a group")
        for site in self.of_kind("UC", "Path", "ActionStep"):
            runs: dict[str, tuple[Item, list[str]]] = self.runs_in(site)
            for upstream in site.upstreams:
                source: Item | None = self.by_qid.get(upstream.id)
                if source is None:
                    continue
                for qid, (variation, values) in self.scopes(source).items():
                    if (runs_where := self.runs_outside(runs, variation, values)) is not None:
                        scope: str = ", ".join(f"`{value}`" for value in values)
                        self.error(site.file, upstream.line, "BR-27", f"{site.qid} cites {upstream.id}, which holds only in {scope} of {qid}, and runs {runs_where}; cite it where the path runs in them")

    def check_settings(self) -> None:
        """A use case, an extension, or a step that cites an item scoped to a setting, with no `applies_when` of its own or of its use case: a
        note for the author to confirm, not an error, as the tool checks the form of a condition only (SpecificationItem-BR-14)."""
        for site in self.of_kind("UC", "Path", "ActionStep"):
            use_case: Item | None = self.owner(site)
            path: Item | None = site if site.kind == "Path" else site.path
            if any(self.conditions_of(part) for part in (use_case, path) if part is not None):
                continue
            for upstream in site.upstreams:
                source: Item | None = self.by_qid.get(upstream.id)
                if source is not None and (conditions := self.conditions_of(source)):
                    self.notes.append(f"{self.rel(site.file)}:{upstream.line}: {site.qid} cites {upstream.id}, which holds only when {'; '.join(conditions)}, and has no `{APPLIES_WHEN}`; confirm that it runs only then")

    def check_context_scopes(self) -> None:
        """A use case of a scoped context, its extensions, and its requirements name only variants within the scope of the context."""
        for site in self.of_kind("UC", "Path", "UCRequirement"):
            context: Item | None = self.context_of(self.owner(site))
            bounds: dict[str, tuple[Item, list[str]]] = self.scopes(context) if context is not None else {}
            for qid, (variation, values) in self.scopes(site).items():
                if context is None or qid not in bounds:
                    continue
                beyond: set[str] = self.holds_in(variation, values) - self.holds_in(variation, bounds[qid][1])
                if beyond:
                    within: str = ", ".join(f"`{value}`" for value in bounds[qid][1])
                    names: str = ", ".join(f"`{name}`" for name in sorted(beyond))
                    self.error(site.file, site.fields[APPLIES_IN].line, "Context-BR-11", f"{site.qid} holds in {names} of {qid}, outside {within}, where its context {context.qid} holds")

    def check_actor_scopes(self) -> None:
        """A scoped actor is the primary actor of a use case, the actor of a step, or named in a step, only where its path runs in its variants."""
        for site in self.of_kind("UC", "ActionStep"):
            if site.kind == "UC":
                primary: Field | None = site.fields.get("primary_actor")
                labels: list[str] = LABEL.findall(primary.value) if primary is not None else []
                line: int = primary.line if primary is not None else site.line
                how: str = "has the primary actor"
            else:
                labels = LABEL.findall(site.name or "")
                line = site.line
                how = "names"
            runs: dict[str, tuple[Item, list[str]]] = self.runs_in(site)
            actors: list[Item] = [actor for label in dict.fromkeys(labels) if (actor := self.resolve(label)) is not None and actor.kind in ("Role", "ExternalSystem")]
            for actor in actors:
                for qid, (variation, values) in self.scopes(actor).items():
                    if (runs_where := self.runs_outside(runs, variation, values)) is not None:
                        scope: str = ", ".join(f"`{value}`" for value in values)
                        self.error(site.file, line, "Actor-BR-3", f"{site.qid} {how} {actor.qid}, which the product deals with only in {scope} of {qid}, and runs {runs_where}; name it where the path runs in them")

    # --- the model of the product

    def container_of(self, path: Path) -> Item | None:
        """The context whose folder holds a file, or the model of the product, if any."""
        for container in self.of_kind("Context"):
            if path.is_relative_to(container.file.parent):
                return container
        if self.model is not None and path.is_relative_to(self.model.file.parent):
            return self.model
        return None

    def authored_labels(self, doc: Doc) -> list[tuple[str, int]]:
        """The labels of a file outside the sections that the checker writes, which repeat what other files say."""
        generated: list[Section] = [section for section in doc.sections if section.level == 2 and section.title in GENERATED | LEGACY]
        return [(label, line) for label, line in doc.labels if not any(section.start <= line < section.end for section in generated)]

    def uses(self) -> dict[tuple[str, str], dict[str, set[Path]]]:
        """The ModelElements that a context, or the model of the product, links of another one: for the provider and the user,
        each element by its qualified ID, with the files of the user that link it."""
        result: dict[tuple[str, str], dict[str, set[Path]]] = {}
        for doc in self.docs:
            if (user := self.container_of(doc.path)) is None:
                continue
            for label, _ in self.authored_labels(doc):
                target: Item | None = self.resolve(label)
                if target is not None and target.kind == "ModelElement" and target.container is not None and target.container is not user:
                    result.setdefault((target.container.qid, user.qid), {}).setdefault(target.qid, set()).add(doc.path)
        return result

    # --- the relations between contexts

    def exposed(self, context: Item) -> list[Item]:
        """The items that a context names in its `exposes`."""
        return [item for label in LABEL.findall(field_value(context, EXPOSES) or "") if (item := self.resolve(label)) is not None]

    def check_exposes(self) -> None:
        """Context-BR-8 and BR-9: a context links only what another context exposes, and exposes only its own elements, which others link."""
        contexts: list[Item] = self.of_kind("Context")
        exposed: dict[str, set[str]] = {context.qid: {item.qid for item in self.exposed(context)} for context in contexts}
        for doc in self.docs:
            user: Item | None = self.container_of(doc.path)
            if user is None or user.kind != "Context":
                continue
            reported: set[str] = set()
            for label, line in self.authored_labels(doc):
                target: Item | None = self.resolve(label)
                provider: Item | None = target.container if target is not None and target.kind == "ModelElement" else None
                if target is None or provider is None or provider.kind != "Context" or provider is user or target.qid in reported:
                    continue
                if target.qid not in exposed.get(provider.qid, set()):
                    reported.add(target.qid)
                    self.error(doc.path, line, "Context-BR-8", f"a context links only what another context exposes; it links {target.qid}, which `{provider.qid}` does not expose")
        used: set[tuple[str, str]] = {(provider, qid) for (provider, _), elements in self.uses().items() for qid in elements}
        for context in contexts:
            line: int = context.fields[EXPOSES].line if EXPOSES in context.fields else context.line
            for item in self.exposed(context):
                if item.kind != "ModelElement" or item.container is not context:
                    self.error(context.file, line, "Context-BR-9", f"a context exposes only its own elements; {item.qid} is not an element of `{context.qid}`")
                elif (context.qid, item.qid) not in used:
                    self.error(context.file, line, "Context-BR-9", f"`{context.qid}` exposes {item.qid}, which no other context links")

    def check_product_model(self) -> None:
        """Model-BR-2, BR-3, and BR-4; Model-BR-1 is checked with the elements, and BR-25, of its subfolders, when they are loaded."""
        if self.model is None:
            return
        elements: list[Item] = [item for item in self.of_kind("ModelElement") if item.container is self.model]
        by_file: dict[Path, Item] = {element.file: element for element in elements}
        direct: dict[str, set[str]] = {element.qid: set() for element in elements}
        linked_by: dict[str, set[str]] = {element.qid: set() for element in elements}
        for doc in self.docs:
            container: Item | None = self.container_of(doc.path)
            if container is None:
                continue
            source: Item | None = by_file.get(doc.path)
            for label, line in doc.labels:
                target: Item | None = self.resolve(label)
                if target is None:
                    continue
                if container is self.model:
                    holder: Item | None = self.container_of(target.file)
                    if holder is not None and holder.kind == "Context":
                        self.error(doc.path, line, "Model-BR-2", f"the model of the product depends on no context; it links {target.qid} of `{holder.qid}`")
                    elif source is not None and target.qid in linked_by and target is not source:
                        linked_by[target.qid].add(source.qid)
                elif target.qid in direct:
                    direct[target.qid].add(container.qid)

        def reached(qid: str, seen: set[str]) -> set[str]:
            """The contexts that link an element of the product, directly or through the elements of the product that link it."""
            result: set[str] = set(direct.get(qid, set()))
            for other in linked_by.get(qid, set()) - seen:
                result |= reached(other, seen | {other})
            return result

        in_contexts: set[str] = {item.id for item in self.of_kind("ModelElement") if item.container is not None and item.container.kind == "Context"}
        for element in elements:
            contexts: set[str] = reached(element.qid, {element.qid})
            if len(contexts) < 2:
                used: str = "no context" if not contexts else "only `" + next(iter(contexts)) + "`"
                self.item_error(element, "Model-BR-3", f"an element of the product is linked by two or more contexts; {element.qid} is linked by {used}, so it belongs in a context")
            if element.id in in_contexts:
                self.item_error(element, "Model-BR-4", f"no context has an element with the ID of an element of the product; a context has its own {element.id}")

    def covered(self) -> set[str]:
        """The qualified IDs of the items that have a VerificationCase directly downstream."""
        return {upstream.id for item in self.items if item.kind in ("Scenario", "Review") for upstream in item.upstreams}

    def check_cited(self) -> None:
        """An ExternalSpec is an Origin once an item names it as an upstream; a source that no item cites is listed in `.coverage.md`."""
        cited: set[str] = {upstream.id for item in self.items for upstream in item.upstreams}
        for spec in self.of_kind("ExternalSpec"):
            if spec.qid not in cited:
                self.item_error(spec, "ExternalSpec-BR-2", f"no item names {spec.qid} as an upstream; list it under Sources of .coverage.md until an item rests on it")

    def check_coverage(self) -> None:
        covered: set[str] = self.covered()
        for item in self.items:
            use_case: Item | None = self.owner(item)
            in_journey: bool = use_case is not None and use_case.journey and item.kind in ("UC", "Path", "ActionStep", "ReferenceStep")
            if in_journey and item.qid in covered:
                self.item_error(item, "BR-6", "a Journey has no VerificationCase downstream")
            elif (self.verified(item) or (item.kind == "Path" and not in_journey)) and self.status_of(item) == "approved" and item.qid not in covered:
                self.item_error(item, "BR-5", f"{item.qid} is approved and has no VerificationCase downstream")

    def verified(self, item: Item) -> bool:
        """Whether an approved item of its kind needs a VerificationCase: a requirement, an entity grant, and a channel grant with a `when` (BR-5)."""
        return item.kind in VERIFIED or (item.kind == "ChannelGrant" and WHEN in item.fields)

    def check_cycles(self) -> None:
        downstream: dict[str, list[str]] = {}
        for item in self.items:
            for upstream in item.upstreams:
                downstream.setdefault(upstream.id, []).append(item.qid)
            if item.kind == "ReferenceStep" and item.target is not None:
                downstream.setdefault(item.qid, []).append(item.target)
        state: dict[str, int] = {}

        def visit(node: str, trail: list[str]) -> None:
            state[node] = 1
            for nxt in downstream.get(node, []):
                if state.get(nxt) == 1:
                    item: Item | None = self.by_qid.get(nxt)
                    cycle: str = " -> ".join(trail[trail.index(nxt) :] + [node, nxt]) if nxt in trail else f"{node} -> {nxt}"
                    if item is not None:
                        self.item_error(item, "TraceableItem-BR-3", f"links form a cycle: {cycle}")
                elif state.get(nxt) is None:
                    visit(nxt, trail + [node])
            state[node] = 2

        for node in list(downstream):
            if node not in state:
                visit(node, [])
