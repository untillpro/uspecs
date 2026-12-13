"""The checks of the lifecycles of the entities of a specification, and of the decision tables of the rules that compute their fields."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from itertools import combinations, product

from .checks_model import ModelChecks
from .format import (
    ATTRIBUTE, CELL_ANY, CELL_QUANTIFIED, CELL_VALUES, COMPUTED_BY, FIRST_ROW, LEADING_LABELS, MAX_CASES, STATE_WORD, TABLE_HEAD, TRANSITION, TYPE,
)
from .items import Field, Item, OutcomeRef, field_value
from .md import LABEL, Doc, table_cells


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


class TableChecks(ModelChecks):
    """The checks of the lifecycles, and of the decision tables of the rules that compute fields."""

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
