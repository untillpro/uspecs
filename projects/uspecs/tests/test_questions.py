# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
# pyright: strict
"""Tests of the quotes of an open question in the checker of the skill uspecs-specshub, BR-23: a contradiction quotes its two statements, each
after the link of its item, or the ID of a statement of the design in backticks; a quote is looked for in the file of its item without its open
questions, so that a question does not find a quote in itself; a quote names an item of the specification, not an origin; and a quote may link a
deliverable of the hub, which the rest of the PRD may not, ProductDeliverables-BR-2.

Each test has a copy of the example of the skill, the hub `examples/shop`, in a temporary folder, writes an open question into `BR-2` of the
product `ordering`, and runs `uspecs.py check` on it. The statements quoted are those of the example: `BR-2`, "Table QR orders go on the open tab,
with no upfront payment"; `R-UX-1`, "it is a scrollable menu with an always-visible cart"; the entity `Cart`, "The articles a guest has chosen but
not ordered yet"; and the interaction context `TableQR/Menu`, "Where the guest chooses from the menu of the table".

Run: uv run projects/uspecs/tests/test_questions.py
"""

from __future__ import annotations

import io
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT: Path = Path(__file__).resolve().parents[3]
SKILL: Path = ROOT / ".claude" / "skills" / "uspecs-specshub"
CHECK: Path = SKILL / "scripts" / "uspecs.py"
EXAMPLE: Path = SKILL / "examples" / "shop"
RULE: str = "specs/products/ordering/normative/BR-2.md"
FORM: str = "BR-23"
# The link definitions that the question needs, written as `uspecs.py fix` writes them
DEFINITIONS: str = "[R-UX-1]: R-UX-1.md\n[ProductManagement]: ../origins/ProductManagement.md\n[`Cart`]: ../contexts/ordering/model/Cart.md\n"
SELF: str = '[BR-2]: "Table QR orders go on the open tab, with no upfront payment"'
MENU: str = '[R-UX-1]: "it is a scrollable menu with an always-visible cart"'
# A deliverable of the hub, which no file of the PRD but `deliverables.md` links, ProductDeliverables-BR-2, but the quote of an open question
DELIVERABLE: str = "../../../deliverables/ordering-server.md"
SERVER: str = f'[ordering-server]({DELIVERABLE}): "keeps the tabs, sends the orders to the POS"'


def run(*args: str) -> list[str]:
    """The lines that `uspecs.py` prints, on both streams."""
    done: subprocess.CompletedProcess[str] = subprocess.run([sys.executable, str(CHECK), *args], capture_output=True, encoding="utf-8", check=False)
    return (done.stdout + done.stderr).splitlines()


def remove(folder: Path) -> None:
    """Remove a folder; a file written read-only is not deleted on Windows."""
    for path in folder.rglob("*"):
        if path.is_file():
            path.chmod(stat.S_IREAD | stat.S_IWRITE)
    shutil.rmtree(folder)


def of(lines: list[str], level: str, rule: str = FORM, file: str = "BR-2.md") -> list[str]:
    """The lines of a level, `error` or `todo`, of a rule, by its ID, and of a file, by its name: `error: <path>:<line>: <skill>/<rule>: ...`."""
    return [line for line in lines if line.startswith(f"{level}: ") and f"/{rule}: " in line and f"/{file}:" in line]


def question(kind: str, quotes: list[str], problem: str = "both hold when a guest orders at a table") -> str:
    """An open question of `BR-2` of a kind, with its quotes, a sub-list of two or more, or one on the line of the field."""
    quoted: str = f"> - quote: {quotes[0]}\n" if len(quotes) == 1 else "> - quote:\n" + "".join(f">   - {quote}\n" for quote in quotes)
    return (
        "> [!WARNING]\n> **Q-90**: does a table order wait for a payment?\n> - owner: [ProductManagement]\n"
        f"> - kind: {kind}\n> - severity: medium\n{quoted}> - problem: {problem}\n"
    )


class Quotes(unittest.TestCase):
    def setUp(self) -> None:
        self.temp: Path = Path(tempfile.mkdtemp(prefix="uspecs-questions-"))
        self.addCleanup(remove, self.temp)
        self.hub: Path = self.temp / "shop"
        shutil.copytree(EXAMPLE, self.hub)

    def check(self, kind: str, quotes: list[str], *problem: str) -> list[str]:
        """Write the question after the fields of `BR-2`, before its link definitions, and check the hub."""
        path: Path = self.hub / RULE
        text: str = path.read_text(encoding="utf-8")
        head, _, definitions = text.partition("\n[PRD]:")
        path.write_text(f"{head}\n{question(kind, quotes, *problem)}\n[PRD]:{definitions}{DEFINITIONS}", encoding="utf-8", newline="\n")
        return run("check", str(self.hub))

    def test_two_statements_each_after_its_link(self) -> None:
        # The overview and the order of the link definitions, which `uspecs.py fix` writes, are not up to date, and are not what is tested
        lines: list[str] = self.check("contradiction", [SELF, MENU])
        self.assertEqual(of(lines, "error"), [])
        self.assertEqual(of(lines, "todo"), [])

    def test_a_label_with_backticks_and_a_statement_of_the_design(self) -> None:
        cart: str = '[`Cart`]: "The articles a guest has chosen but not ordered yet"'
        design: str = '`TableQR/Menu`: "Where the guest chooses from the menu of the table"'
        lines: list[str] = self.check("contradiction", [cart, design])
        self.assertEqual(of(lines, "error"), [])
        self.assertEqual(of(lines, "todo"), [])

    def test_a_contradiction_that_quotes_one_statement(self) -> None:
        lines: list[str] = self.check("contradiction", [SELF])
        found: list[str] = of(lines, "error")
        self.assertEqual(len(found), 1, lines)
        self.assertIn("quotes its two statements", found[0])

    def test_a_statement_with_no_link(self) -> None:
        lines: list[str] = self.check("contradiction", ['this rule: "Table QR orders go on the open tab, with no upfront payment"', MENU])
        found: list[str] = of(lines, "error")
        self.assertEqual(len(found), 1, lines)
        self.assertIn("each after the link of its item", found[0])

    def test_a_quote_is_not_found_in_its_own_question(self) -> None:
        # The words are in the question alone, which a quote is no longer looked for in, so the checker says that the file does not say them
        lines: list[str] = self.check("gap", ['"does a table order wait for a payment"'])
        found: list[str] = of(lines, "todo")
        self.assertEqual(len(found), 1, lines)
        self.assertIn("does not say, word for word", found[0])

    def test_a_quote_links_a_deliverable(self) -> None:
        # The quote of an open question may link any item of the hub, which the rest of the PRD may not, as it goes once the question is decided
        lines: list[str] = self.check("contradiction", [SELF, SERVER])
        self.assertEqual(of(lines, "error"), [])
        self.assertEqual(of(lines, "todo"), [])
        self.assertEqual(of(lines, "error", "ProductDeliverables-BR-2"), [])

    def test_a_problem_links_no_deliverable(self) -> None:
        lines: list[str] = self.check("contradiction", [SELF, MENU], f"both hold when [ordering-server]({DELIVERABLE}) settles a bill")
        found: list[str] = of(lines, "error", "ProductDeliverables-BR-2")
        self.assertEqual(len(found), 1, lines)

    def test_a_mark_in_deliverables_md(self) -> None:
        # `deliverables.md` is no item, so `uspecs.py fix` does not migrate a mark there, and the checker reports it
        path: Path = self.hub / "specs/products/ordering/deliverables.md"
        text: str = path.read_text(encoding="utf-8")
        path.write_text(text.replace("## Overview\n", "## Overview\n\n// TODO([ProductManagement]): gap: which app runs at the kiosk?\n", 1), encoding="utf-8", newline="\n")
        found: list[str] = of(run("check", str(self.hub)), "error", FORM, "deliverables.md")
        self.assertEqual(len(found), 1, found)
        self.assertIn("`// TODO` mark", found[0])

    def test_a_quote_of_an_origin_or_of_no_item(self) -> None:
        lines: list[str] = self.check("contradiction", ['[PRD]: "Table QR orders go on the open tab"', '[R-UX-99]: "a scrollable menu"'])
        found: list[str] = of(lines, "error")
        self.assertEqual(len(found), 2, lines)
        self.assertIn("quotes the origin [PRD]", found[0] + found[1])
        self.assertIn("names no item of the specification", found[0] + found[1])


if __name__ == "__main__":
    sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8")
    sys.stderr = io.TextIOWrapper(sys.stderr.buffer, encoding="utf-8")
    unittest.main(verbosity=2)
