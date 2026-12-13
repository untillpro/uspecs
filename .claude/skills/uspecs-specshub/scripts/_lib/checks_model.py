"""The checks of the elements of the model of a specification, and what the other checks ask of them: their attributes, entities, roles,
lifecycles, and conditions."""

from __future__ import annotations

import re
from collections import Counter
from typing import TypeGuard

from .fix import Fixer
from .format import (
    ALL, APPLIES_WHEN, ATTRIBUTE, BUILT_IN, CONDITION, ELEMENT_TYPES, ENTITY_REF, ENTITY_REFS, FIRST_LABEL, LANGUAGE, LEADING_LABELS, SCOPE_VALUE,
    STATE_WORD, TRANSITION, TRANSITIONS_OF, TYPE,
)
from .items import Field, Item, OutcomeRef, field_value, groups_of, variants_of
from .md import LABEL, Bullet, Doc, table_cells


class ModelChecks(Fixer):
    """The checks of the elements of the model, and what the other checks ask of them."""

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

    def field_target(self, item: Item, key: str) -> Item | None:
        value: Field | None = item.fields.get(key)
        labels: list[str] = LABEL.findall(value.value) if value is not None else []
        return self.resolve(labels[0]) if labels else None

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
