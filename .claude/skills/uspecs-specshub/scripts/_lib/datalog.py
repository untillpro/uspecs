"""A Datalog engine: it parses rules and facts, orders the rules into strata by their negations, and derives the facts of the rules from the facts
it is given, stratum by stratum, to the fixpoint, by semi-naive evaluation. Pure Python, no dependency.

The language: a fact is `pred("a", "b").`; a rule is `head(X, "a") :- body(X, Y), not other(Y).`; a variable starts with an uppercase letter or
`_`, and `_` alone is a fresh variable at each use; a constant is a string in double quotes, a number, or a word in lowercase; `%` starts a comment."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from typing import Iterator

Row = tuple[str, ...]
Facts = dict[str, set[Row]]

TOKEN: re.Pattern[str] = re.compile(r'\s+|%[^\n]*|"(?:[^"\\\n]|\\.)*"|:-|[A-Za-z_][A-Za-z0-9_]*|-?\d+|[(),.]|\S')


class DatalogError(Exception):
    """A program that the engine refuses: a syntax error, an unsafe rule, a predicate of two arities, or a negation through a cycle."""

    def __init__(self, message: str, source: str = "", line: int = 0) -> None:
        super().__init__(f"{source}:{line}: {message}" if source else message)
        self.message: str = message
        self.source: str = source
        self.line: int = line


@dataclass(frozen=True)
class Var:
    name: str


@dataclass(frozen=True)
class Const:
    value: str


Term = Var | Const


@dataclass(frozen=True)
class Atom:
    pred: str
    args: tuple[Term, ...]
    negated: bool = False

    def variables(self) -> set[str]:
        return {term.name for term in self.args if isinstance(term, Var)}

    def __str__(self) -> str:
        args: str = ", ".join(term.name if isinstance(term, Var) else f'"{term.value}"' for term in self.args)
        return f"{'not ' if self.negated else ''}{self.pred}({args})"


@dataclass(frozen=True)
class Rule:
    """A rule, or a fact when its body is empty, with where it is written."""

    head: Atom
    body: tuple[Atom, ...]
    source: str = ""
    line: int = 0

    def __str__(self) -> str:
        return f"{self.head} :- {', '.join(str(atom) for atom in self.body)}." if self.body else f"{self.head}."


def parse(text: str, source: str = "", first_line: int = 1) -> list[Rule]:
    """The rules and the facts of a text, in their order; the lines are counted from `first_line`."""
    tokens: list[tuple[str, int]] = []
    line: int = first_line
    for match in TOKEN.finditer(text):
        token: str = match.group(0)
        if not token.isspace() and not token.startswith("%"):
            tokens.append((token, line))
        line += token.count("\n")
    position: int = 0
    fresh: list[int] = [0]

    def peek() -> str:
        return tokens[position][0] if position < len(tokens) else ""

    def at() -> int:
        return tokens[min(position, len(tokens) - 1)][1] if tokens else first_line

    def take(expected: str | None = None) -> str:
        nonlocal position
        if position >= len(tokens):
            raise DatalogError(f"the text ends where {expected or 'more'} is expected", source, at())
        token: str = tokens[position][0]
        if expected is not None and token != expected:
            raise DatalogError(f"`{expected}` is expected, not `{token}`", source, at())
        position += 1
        return token

    def term() -> Term:
        token: str = take()
        if token.startswith('"'):
            return Const(re.sub(r"\\(.)", r"\1", token[1:-1]))
        if re.fullmatch(r"-?\d+", token):
            return Const(token)
        if token == "_":
            fresh[0] += 1
            return Var(f"_{fresh[0]}")
        if re.fullmatch(r"[A-Z_][A-Za-z0-9_]*", token):
            return Var(token)
        if re.fullmatch(r"[a-z][A-Za-z0-9_]*", token):
            return Const(token)
        raise DatalogError(f"`{token}` is no term: a variable, a string, a number, or a word in lowercase", source, at())

    def atom(negated: bool = False) -> Atom:
        name: str = take()
        if not re.fullmatch(r"[a-z][A-Za-z0-9_]*", name):
            raise DatalogError(f"`{name}` is no predicate: a word that starts in lowercase", source, at())
        take("(")
        args: list[Term] = [term()]
        while peek() == ",":
            take(",")
            args.append(term())
        take(")")
        return Atom(name, tuple(args), negated)

    rules: list[Rule] = []
    while position < len(tokens):
        start: int = at()
        head: Atom = atom()
        body: list[Atom] = []
        if peek() == ":-":
            take(":-")
            while True:
                negated: bool = peek() == "not"
                if negated:
                    take("not")
                body.append(atom(negated))
                if peek() != ",":
                    break
                take(",")
        take(".")
        rules.append(Rule(head, tuple(body), source, start))
    return rules


class Relation:
    """The rows of a predicate, with an index for each set of positions that a lookup binds, kept up to date as rows are added."""

    def __init__(self) -> None:
        self.rows: set[Row] = set()
        self.indexes: dict[tuple[int, ...], dict[Row, list[Row]]] = {}

    def add(self, row: Row) -> bool:
        if row in self.rows:
            return False
        self.rows.add(row)
        for positions, index in self.indexes.items():
            index.setdefault(tuple(row[at] for at in positions), []).append(row)
        return True

    def lookup(self, positions: tuple[int, ...], key: Row) -> list[Row] | set[Row]:
        if not positions:
            return self.rows
        index: dict[Row, list[Row]] | None = self.indexes.get(positions)
        if index is None:
            index = {}
            for row in self.rows:
                index.setdefault(tuple(row[at] for at in positions), []).append(row)
            self.indexes[positions] = index
        return index.get(key, [])


@dataclass
class Step:
    """An atom of a plan: the positions bound when it is reached, the variable or constant of each, and the variables it binds."""

    atom: Atom
    delta: bool
    bound: tuple[int, ...]
    # For each bound position, whether it is a constant, and the constant or the name of its variable
    keys: tuple[tuple[bool, str], ...]
    binds: tuple[tuple[int, str], ...]
    checks: tuple[tuple[int, int], ...] = field(default=())


def bound_of(atom: Atom, known: set[str], started: bool) -> tuple[bool, int]:
    """How well an atom joins what is bound so far: whether it shares a variable that is bound, once an atom is joined, and how many of its
    positions are bound, by a constant or by such a variable."""
    shared: int = sum(1 for term in atom.args if not isinstance(term, Const) and term.name in known)
    constants: int = sum(1 for term in atom.args if isinstance(term, Const))
    return (shared > 0 or not started, shared + constants)


def plan(rule: Rule, delta_at: int | None) -> list[Step]:
    """The order in which the body of a rule is joined: the atom read from the delta first, then the positive atom with the most positions bound,
    one that shares a variable already bound before one that only constants bind, which would be joined as a product, then the negations, once
    their variables are bound."""
    positives: list[int] = [index for index, atom in enumerate(rule.body) if not atom.negated]
    order: list[int] = [delta_at] if delta_at is not None else []
    known: set[str] = set(rule.body[delta_at].variables()) if delta_at is not None else set()
    left: list[int] = [index for index in positives if index != delta_at]
    while left:
        best: int = max(left, key=lambda index: bound_of(rule.body[index], known, bool(order)))
        order.append(best)
        left.remove(best)
        known |= rule.body[best].variables()
    order += [index for index, atom in enumerate(rule.body) if atom.negated]
    steps: list[Step] = []
    seen: set[str] = set()
    for index in order:
        atom: Atom = rule.body[index]
        bound: list[int] = []
        binds: list[tuple[int, str]] = []
        checks: list[tuple[int, int]] = []
        first: dict[str, int] = {}
        for position, term in enumerate(atom.args):
            if isinstance(term, Const) or term.name in seen:
                bound.append(position)
            elif term.name in first:
                checks.append((first[term.name], position))
            else:
                first[term.name] = position
                binds.append((position, term.name))
        keys: list[tuple[bool, str]] = [(True, term.value) if isinstance(term, Const) else (False, term.name) for term in (atom.args[at] for at in bound)]
        steps.append(Step(atom, index == delta_at, tuple(bound), tuple(keys), tuple(binds), tuple(checks)))
        if not atom.negated:
            seen |= atom.variables()
    return steps


class Program:
    """A program checked and ordered: its rules, safe, each predicate of one arity, and in strata so that a negation reads a complete relation."""

    def __init__(self, rules: list[Rule]) -> None:
        self.facts: list[Rule] = [rule for rule in rules if not rule.body]
        self.rules: list[Rule] = [rule for rule in rules if rule.body]
        self.arity: dict[str, int] = {}
        for rule in rules:
            for atom in (rule.head, *rule.body):
                if self.arity.setdefault(atom.pred, len(atom.args)) != len(atom.args):
                    raise DatalogError(f"{atom.pred} has {self.arity[atom.pred]} arguments elsewhere, and {len(atom.args)} here", rule.source, rule.line)
        for rule in self.facts:
            if rule.head.variables():
                raise DatalogError(f"the fact {rule.head} has a variable", rule.source, rule.line)
        for rule in self.rules:
            positive: set[str] = {name for atom in rule.body if not atom.negated for name in atom.variables()}
            for name in sorted(rule.head.variables() - positive):
                raise DatalogError(f"{name} of the head is in no positive atom of the body", rule.source, rule.line)
            for atom in rule.body:
                for name in sorted(atom.variables() - positive):
                    if not name.startswith("_"):
                        raise DatalogError(f"{name} is only under `not`; it is bound by a positive atom, or written `_`", rule.source, rule.line)
        self.strata: list[list[Rule]] = self.stratify()
        self.plans: dict[tuple[int, int | None], list[Step]] = {}

    def stratify(self) -> list[list[Rule]]:
        """The rules in strata, the strongly connected components of the predicates of their heads in the order of their dependencies; a negation
        inside a component is refused."""
        heads: set[str] = {rule.head.pred for rule in self.rules}
        edges: dict[str, set[str]] = {pred: set() for pred in heads}
        for rule in self.rules:
            for atom in rule.body:
                if atom.pred in heads:
                    edges[atom.pred].add(rule.head.pred)
        index: dict[str, int] = {}
        low: dict[str, int] = {}
        stack: list[str] = []
        on_stack: set[str] = set()
        components: list[list[str]] = []

        def connect(node: str) -> None:
            index[node] = low[node] = len(index)
            stack.append(node)
            on_stack.add(node)
            for other in sorted(edges[node]):
                if other not in index:
                    connect(other)
                    low[node] = min(low[node], low[other])
                elif other in on_stack:
                    low[node] = min(low[node], index[other])
            if low[node] == index[node]:
                component: list[str] = []
                while True:
                    top: str = stack.pop()
                    on_stack.discard(top)
                    component.append(top)
                    if top == node:
                        break
                components.append(component)

        for node in sorted(heads):
            if node not in index:
                connect(node)
        # Tarjan gives the components in reverse topological order
        components.reverse()
        component_of: dict[str, int] = {pred: number for number, component in enumerate(components) for pred in component}
        for rule in self.rules:
            for atom in rule.body:
                if atom.negated and component_of.get(atom.pred) == component_of[rule.head.pred]:
                    raise DatalogError(f"{rule.head.pred} depends on `not {atom.pred}` through a cycle; a negation reads a relation complete before it", rule.source, rule.line)
        strata: list[list[Rule]] = [[] for _ in components]
        for rule in self.rules:
            strata[component_of[rule.head.pred]].append(rule)
        return strata

    def run(self, given: Facts) -> Facts:
        """The facts given, the fixed facts of the program, and every fact that its rules derive from them."""
        relations: dict[str, Relation] = {}

        def relation(pred: str) -> Relation:
            found: Relation | None = relations.get(pred)
            if found is None:
                found = relations[pred] = Relation()
            return found

        for pred, rows in given.items():
            if pred in self.arity and any(len(row) != self.arity[pred] for row in rows):
                raise DatalogError(f"a fact of {pred} given has not {self.arity[pred]} arguments")
            target: Relation = relation(pred)
            for row in rows:
                target.add(row)
        for rule in self.facts:
            relation(rule.head.pred).add(tuple(term.value for term in rule.head.args if isinstance(term, Const)))
        for stratum in self.strata:
            own: set[str] = {rule.head.pred for rule in stratum}
            delta: dict[str, Relation] = {}
            fresh: dict[str, set[Row]] = {}
            for rule in stratum:
                fresh.setdefault(rule.head.pred, set()).update(self.derive(rule, None, relations, delta))
            while True:
                delta = {}
                for pred, rows in fresh.items():
                    added: Relation = Relation()
                    target = relation(pred)
                    for row in rows:
                        if target.add(row):
                            added.add(row)
                    if added.rows:
                        delta[pred] = added
                if not delta:
                    break
                fresh = {}
                for rule in stratum:
                    for at, atom in enumerate(rule.body):
                        if not atom.negated and atom.pred in own and atom.pred in delta:
                            fresh.setdefault(rule.head.pred, set()).update(self.derive(rule, at, relations, delta))
        return {pred: found.rows for pred, found in relations.items()}

    def derive(self, rule: Rule, delta_at: int | None, relations: dict[str, Relation], delta: dict[str, Relation]) -> Iterator[Row]:
        key: tuple[int, int | None] = (id(rule), delta_at)
        steps: list[Step] | None = self.plans.get(key)
        if steps is None:
            steps = self.plans[key] = plan(rule, delta_at)
        empty: Relation = Relation()
        head: tuple[Term, ...] = rule.head.args

        def join(depth: int, env: dict[str, str]) -> Iterator[Row]:
            if depth == len(steps):
                yield tuple(term.value if isinstance(term, Const) else env[term.name] for term in head)
                return
            step: Step = steps[depth]
            source: Relation = delta.get(step.atom.pred, empty) if step.delta else relations.get(step.atom.pred, empty)
            values: Row = tuple(text if constant else env[text] for constant, text in step.keys)
            rows: list[Row] | set[Row] = source.lookup(step.bound, values)
            if step.atom.negated:
                if not any(all(row[a] == row[b] for a, b in step.checks) for row in rows):
                    yield from join(depth + 1, env)
                return
            for row in rows:
                if step.checks and not all(row[a] == row[b] for a, b in step.checks):
                    continue
                inner: dict[str, str] = dict(env)
                for at, name in step.binds:
                    inner[name] = row[at]
                yield from join(depth + 1, inner)

        return join(0, {})
