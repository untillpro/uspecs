"""The rules of the skill written in Datalog: read from every `datalog` block of `metamodel/` and `rules/`, run by the engine of `datalog.py` on
the facts of a specification, which `## Facts` of TraceableItem defines, and their errors reported with why each item fails them."""

from __future__ import annotations

import re
from functools import cache
from pathlib import Path

from .datalog import Const, DatalogError, Facts, Program, Rule, parse
from .design import Designer
from .format import IC_KINDS
from .items import Item, field_value
from .md import LABEL
from .model import ELEMENT_OF_KIND, MODEL, SKILL_DIR

# A block of Datalog in a Markdown file of the skill, and the heading of a rule, its ID and its title
BLOCK: re.Pattern[str] = re.compile(r"^```datalog\n(.*?)^```", re.S | re.M)
RULE_HEADING: re.Pattern[str] = re.compile(r"^#{1,3} ((?:[A-Z][A-Za-z]*-)?BR-\d+): (.+)$", re.M)
# The predicates by which a rule reports: `error(<rule ID>, X)`, `todo(<rule ID>, X)` for what is still to do and no error, and
# `why(<rule ID>, X, <text>, Y)`
ERROR: str = "error"
TODO: str = "todo"
WHY: str = "why"
# The facts that the checker gives, as `## Facts` of TraceableItem defines them
FACTS: tuple[str, ...] = (
    "type", "upstream", "upstream_part", "link", "references", "reference_cites", "tracing", "part_of", "journey", "grant_of", "rule_of", "status",
    "field", "progress", "outside", "product_level",
)


def logic_files(skill: Path) -> list[Path]:
    """The files of the skill whose `datalog` blocks are read: those of the MetaModel, then the rules across elements; not a README.md, whose blocks
    are examples."""
    return [path for folder in ("metamodel", "rules") for path in sorted((skill / folder).glob("*.md")) if path.name != "README.md"]


def read_logic(skill: Path) -> tuple[list[Rule], dict[str, str]]:
    """The rules and the fixed facts of every `datalog` block of the skill, each with its file and its line, and the title of each rule of the skill
    by its ID; a block that does not parse raises a DatalogError."""
    rules: list[Rule] = []
    titles: dict[str, str] = {}
    for path in logic_files(skill):
        text: str = path.read_text(encoding="utf-8")
        source: str = path.relative_to(skill).as_posix()
        for match in BLOCK.finditer(text):
            rules += parse(match.group(1), source, text.count("\n", 0, match.start(1)) + 1)
        titles.update({heading.group(1): heading.group(2).strip() for heading in RULE_HEADING.finditer(text)})
    return rules, titles


def error_rules(rules: list[Rule]) -> set[str]:
    """The IDs of the rules of the skill that the Datalog checks: the first argument of each `error` and `todo` it derives."""
    return {first.value for rule in rules if rule.head.pred in (ERROR, TODO) and rule.body and isinstance(first := rule.head.args[0], Const)}


@cache
def logic(skill: Path = SKILL_DIR) -> tuple[Program, dict[str, str]]:
    """The program of the skill, checked and in strata, and the titles of its rules; read once."""
    try:
        rules, titles = read_logic(skill)
        return Program(rules), titles
    except DatalogError as problem:
        raise SystemExit(f"uspecs-specshub/{problem}") from problem


class LogicChecks(Designer):
    """The facts of a specification, and the checks of the rules written in Datalog."""

    # Where an item first references another, by their qualified IDs, from `references`: the line of a `why` that names the item referenced
    referenced_at: dict[tuple[str, str], tuple[Path, int]] = {}

    def types_of(self, item: Item) -> set[str]:
        """The types of an item: its element and those it extends in the MetaModel, and its groups in Tracing, by the names of the elements."""
        element: str = (field_value(item, "type") or item.kind) if item.kind == "ModelElement" else ELEMENT_OF_KIND.get(item.kind, item.kind)
        found: set[str] = set()
        current: str | None = element
        while current is not None and current not in found:
            found.add(current)
            current = MODEL.parents.get(current)
        current = item.kind
        while current is not None:
            found.add(ELEMENT_OF_KIND.get(current, current))
            current = self.tracing.parents.get(current)
        return found

    def logic_facts(self) -> Facts:
        """The facts of the specification, as `## Facts` of TraceableItem defines them."""
        facts: Facts = {name: set() for name in FACTS}
        for source, label, target in self.tracing.arrows:
            facts["tracing"].add((ELEMENT_OF_KIND.get(source, source), ELEMENT_OF_KIND.get(target, target), label))
        for item in self.items:
            facts["type"] |= {(item.qid, name) for name in self.types_of(item)}
            for upstream in item.upstreams:
                named: str = f"`{upstream.id}`" if upstream.quoted else upstream.id
                facts["upstream"].add((item.qid, named))
                if upstream.part is not None:
                    facts["upstream_part"].add((item.qid, named))
            facts["field"] |= {(item.qid, key) for key in item.fields}
            # How far it is, as it is written: the flag of a Scenario, or the field `progress` of an item that no Scenario verifies
            if (progress := item.flag if item.kind == "Scenario" else field_value(item, "progress")) is not None:
                facts["progress"].add((item.qid, progress.strip()))
            if (status := self.status_of(item)) is not None:
                facts["status"].add((item.qid, status))
            if item.uc is not None:
                facts["part_of"].add((item.qid, item.uc.qid))
            if item.kind == "UC" and item.journey:
                facts["journey"].add((item.qid,))
            if item.rule is not None and item.kind == "EntityGrant":
                facts["grant_of"].add((item.qid, item.rule.qid))
            if item.element is not None:
                facts["rule_of"].add((item.qid, item.element.qid))
            if item.kind == "ReferenceStep" and item.target is not None:
                facts["link"].add((item.qid, item.target))
            facts["reference_cites"] |= {(item.qid, label) for label in item.cites}
            if item.kind == "ActionStep" and item.outside:
                facts["outside"].add((item.qid,))
            if item.kind == "Scenario" and item.product_level:
                facts["product_level"].add((item.qid,))
            if item.kind in IC_KINDS:
                facts["link"] |= {(step.qid, item.qid) for step in self.labels_of(item, "supports")}
        self.referenced_at = {}
        for holder, target, path, line in self.references():
            self.referenced_at.setdefault((holder.qid, target.qid), (path, line))
        facts["references"] = set(self.referenced_at)
        # A ChannelGrant is used by the use cases that name its channel in `channels`
        grants: list[Item] = self.of_kind("ChannelGrant")
        for use_case in self.of_kind("UC"):
            channels: list[Item] = [channel for label in LABEL.findall(field_value(use_case, "channels") or "") if (channel := self.resolve(label)) is not None]
            facts["link"] |= {(grant.qid, use_case.qid) for grant in grants if grant.rule is not None and grant.rule in channels}
        # A default entity grant is used by the requests of its actors that it enables
        for step, _, asked, mine in self.requests(self.grant_masks()):
            for mask in mine:
                if mask.broad and any(self.enables(mask, entity, fields, operation) for entity, fields, operation in asked):
                    facts["link"].add((mask.grant.qid, step.qid))
        return facts

    def check_logic(self) -> None:
        """The rules written in Datalog: each `error` and `todo` at its item, with each `why` as its message, at the line of the upstream or the
        reference it names, if any; the rules are those whose `datalog` blocks derive them, see `error_rules`."""
        program, titles = logic()
        derived: Facts = program.run(self.logic_facts())
        reasons: dict[tuple[str, str], list[tuple[str, str]]] = {}
        for rule, subject, text, related in derived.get(WHY, set()):
            reasons.setdefault((rule, subject), []).append((text, related))
        for kind in (ERROR, TODO):
            reports: list[tuple[str, int, str, str]] = self.errors if kind == ERROR else self.pending
            for rule, subject in sorted(derived.get(kind, set())):
                item: Item | None = self.by_qid.get(subject)
                if item is None:
                    continue
                lines: dict[str, int] = {f"`{upstream.id}`" if upstream.quoted else upstream.id: upstream.line for upstream in item.upstreams}
                rest: list[str] = []
                for text, related in sorted(reasons.get((rule, subject), [])):
                    message: str = text.replace("{}", related)
                    if related != subject and related in lines:
                        reports.append((self.rel(item.file), lines[related], rule, message))
                    elif related != subject and (subject, related) in self.referenced_at:
                        path, line = self.referenced_at[(subject, related)]
                        reports.append((self.rel(path), line, rule, message))
                    else:
                        rest.append(message)
                if rest or not reasons.get((rule, subject)):
                    reports.append((self.rel(item.file), item.line, rule, "; ".join(rest) or titles.get(rule, rule)))
