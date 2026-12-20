# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
# pyright: strict
"""Tests of the Datalog engine of the checker of the skill uspecs-specshub, `scripts/_lib/datalog.py`, and of the `datalog` blocks of the skill:
recursion to a fixpoint, a cycle that ends, stratified negation, a fixed fact of a block, a `why` rule, and the programs it refuses.

Run: uv run projects/uspecs/tests/test_datalog.py
"""

from __future__ import annotations

import io
import sys
import unittest
from pathlib import Path

ROOT: Path = Path(__file__).resolve().parents[3]
SKILL: Path = ROOT / ".claude" / "skills" / "uspecs-specshub"
sys.path.insert(0, str(SKILL / "scripts"))

from _lib.checks_logic import error_rules, read_logic  # noqa: E402
from _lib.datalog import DatalogError, Facts, Program, Row, parse  # noqa: E402

LINKED: str = """
linked(A, B) :- link(A, B).
linked(A, C) :- link(A, B), linked(B, C).
"""


def run(text: str, facts: Facts | None = None) -> Facts:
    return Program(parse(text, "test")).run(facts or {})


def rows(*values: tuple[str, ...]) -> set[Row]:
    return set(values)


class Datalog(unittest.TestCase):
    def test_recursion_to_a_fixpoint(self) -> None:
        derived: Facts = run(LINKED, {"link": rows(("a", "b"), ("b", "c"), ("c", "d"))})
        self.assertEqual(derived["linked"], rows(("a", "b"), ("b", "c"), ("c", "d"), ("a", "c"), ("b", "d"), ("a", "d")))

    def test_a_cycle_ends(self) -> None:
        derived: Facts = run(LINKED + 'error("cycle", X) :- linked(X, X).', {"link": rows(("a", "b"), ("b", "a"), ("b", "c"))})
        self.assertEqual(derived["error"], rows(("cycle", "a"), ("cycle", "b")))
        self.assertEqual(len(derived["linked"]), 6)

    def test_stratified_negation(self) -> None:
        text: str = LINKED + """
            reaches(X) :- goal(G), linked(G, X).
            error("unreached", X) :- item(X), not reaches(X), not goal(X).
        """
        derived: Facts = run(text, {"goal": rows(("g",)), "item": rows(("g",), ("a",), ("b",), ("z",)), "link": rows(("g", "a"), ("a", "b"))})
        self.assertEqual(derived["error"], rows(("unreached", "z")))

    def test_anonymous_variable_under_not(self) -> None:
        derived: Facts = run('error("unused", X) :- item(X), not used(X, _).', {"item": rows(("a",), ("b",)), "used": rows(("a", "u"),)})
        self.assertEqual(derived["error"], rows(("unused", "b")))

    def test_a_repeated_variable_in_an_atom(self) -> None:
        derived: Facts = run("self(X) :- link(X, X).", {"link": rows(("a", "a"), ("a", "b"))})
        self.assertEqual(derived["self"], rows(("a",)))

    def test_a_fixed_fact_of_a_block(self) -> None:
        text: str = """
            next_status("approved", "proposed").
            next_status("proposed", "deferred").
            more_decided(A, B) :- next_status(A, B).
            more_decided(A, C) :- next_status(A, B), more_decided(B, C).
        """
        self.assertIn(("approved", "deferred"), run(text)["more_decided"])

    def test_a_why_rule(self) -> None:
        text: str = """
            error("BR-1", X) :- upstream(X, U), not item(U).
            why("BR-1", X, "upstream {} names no item", U) :- upstream(X, U), not item(U).
        """
        derived: Facts = run(text, {"item": rows(("a",)), "upstream": rows(("a", "g"), ("a", "a"))})
        self.assertEqual(derived["why"], rows(("BR-1", "a", "upstream {} names no item", "g")))

    def test_comments_and_lines(self) -> None:
        rules = parse('% a comment\n\nlinked(A, B) :- link(A, B). % another\n', "file.md", 10)
        self.assertEqual((len(rules), rules[0].line, rules[0].source), (1, 12, "file.md"))

    def test_refused_a_variable_only_under_not(self) -> None:
        with self.assertRaises(DatalogError) as caught:
            Program(parse('error("x", X) :- item(X), not used(X, Y).', "test"))
        self.assertIn("Y is only under `not`", caught.exception.message)

    def test_refused_a_variable_only_in_the_head(self) -> None:
        with self.assertRaises(DatalogError):
            Program(parse("pair(X, Y) :- item(X).", "test"))

    def test_refused_negation_through_a_cycle(self) -> None:
        with self.assertRaises(DatalogError) as caught:
            Program(parse("p(X) :- item(X), not q(X).\nq(X) :- item(X), not p(X).", "test"))
        self.assertIn("through a cycle", caught.exception.message)

    def test_refused_two_arities(self) -> None:
        with self.assertRaises(DatalogError):
            Program(parse("p(X) :- item(X).\nq(X) :- p(X, X).", "test"))

    def test_refused_a_syntax_error(self) -> None:
        with self.assertRaises(DatalogError) as caught:
            parse("p(X) :- item(X)", "file.md", 3)
        self.assertEqual(caught.exception.line, 3)

    def test_the_blocks_of_the_skill(self) -> None:
        """Every `datalog` block of the skill parses into one program, in strata, and names the rules it checks."""
        rules, titles = read_logic(SKILL)
        Program(rules)
        checked: set[str] = error_rules(rules)
        self.assertTrue({"TraceableItem-BR-1", "TraceableItem-BR-4", "TraceableItem-BR-5", "BusinessRule-BR-2", "UseCase-BR-20", "SpecificationItem-BR-13", "UCRequirement-BR-3", "BR-5", "BR-6"} <= checked)
        self.assertTrue(checked <= set(titles))


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8")
    program = unittest.main(exit=False, verbosity=2)
    return 0 if program.result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())
