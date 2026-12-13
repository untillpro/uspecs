"""The checks of a specification, each naming the rule of the skill it checks."""

from __future__ import annotations

import re
from collections import Counter
from pathlib import Path

from .checks_scopes import ScopeChecks
from .format import (
    FIX_COMMAND,
    ACTORS, ATTRIBUTE, CHANNEL_ACTORS, CHANNEL_GRANTS, WHEN, CONTENTS, DECIDED, DESIGN, ELEMENT_TYPES,
    EXPOSES, GENERATED, ITEMS, GLOSSARY, GLOSSARY_PRODUCT, GLOSSARY_TITLE, LANGUAGE, LEGACY, LIFECYCLE, LOWER_KEBAB,
    NAME_REQUIRED, ORIGINS, PASCAL, PLAIN_WORD, PREFIXES, RENAMED_FIELDS, STATED, STATUS,
    TRACEABLE, TRANSITION, TRANSITIONS_OF, TYPE, UC_PARTS, UPPER_KEBAB, UPSTREAMS, VERIFIED, WHO,
)
from .items import Field, Item, field_value
from .md import LABEL, LINK_LIST, Doc, Section, parse_doc
from .model import CHANGELOG, DERIVED, ENUMS, FIELDS, MODEL, REQUIRED, SPECSHUB, changes_since, version_key


# The entry of a term that is a link alone, `[Deliverable](../skill/glossary.md#deliverable)`
EXTERNAL_ENTRY: re.Pattern[str] = re.compile(r"\[[^\]]+\]\(([^)\s]+)\)")


def glossary_key(name: str) -> str:
    """A term or the name of an item as the glossary compares them: lowercase, with no spaces, hyphens, or underscores."""
    return re.sub(r"[\s_-]", "", name).lower()


class Checker(ScopeChecks):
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
            # The starts of a channel design, checked with the rest of the design (ChannelDesign-BR-3)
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
                if target is not None and not any(MODEL.is_a(target.kind, kind) for kind in kinds):
                    self.error(item.file, value.line, "SpecificationItem-BR-9", f"`{key}` names a {target.kind}; it names a {' or '.join(kinds)}")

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
