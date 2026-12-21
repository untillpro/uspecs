# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
# pyright: strict
"""Tests of the identifiers in the text in the checker of the skill uspecs-specshub, BR-8: an item named by its ID is its link, `[R-UX-1]`; a part
of a source names its source by its link in its line, `[PRD], R-QR-5` or `R-QR-5 of [PRD]`; a word of the form of the ID of an item names one,
unless its line links an origin, whose part it is, or it is in backticks.

Each test has a copy of the example of the skill, the hub `examples/shop`, in a temporary folder, writes a sentence into the text of `BR-2` of the
product `ordering`, whose upstream is the part `R-QR-5` of the origin `PRD`, and runs `uspecs.py check` on it.

Run: uv run projects/uspecs/tests/test_identifiers.py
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
# The link definition of `R-UX-1`, written as `uspecs.py fix` writes it
DEFINITIONS: str = "[R-UX-1]: R-UX-1.md\n"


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


class Identifiers(unittest.TestCase):
    def setUp(self) -> None:
        self.temp: Path = Path(tempfile.mkdtemp(prefix="uspecs-identifiers-"))
        self.addCleanup(remove, self.temp)
        self.hub: Path = self.temp / "shop"
        shutil.copytree(EXAMPLE, self.hub)

    def check(self, sentence: str) -> list[str]:
        """Write the sentence in the body of `BR-2`, after its fields, and check the hub; the errors of BR-8 in `BR-2.md`."""
        path: Path = self.hub / RULE
        head, _, definitions = path.read_text(encoding="utf-8").partition("\n[PRD]:")
        path.write_text(f"{head}\n{sentence}\n\n[PRD]:{definitions}{DEFINITIONS}", encoding="utf-8", newline="\n")
        return [line for line in run("check", str(self.hub)) if line.startswith("error: ") and "/BR-8: " in line and "/BR-2.md:" in line]

    def test_links_and_parts_with_their_source(self) -> None:
        self.assertEqual(self.check("As [R-UX-1] shows the cart, [PRD], R-QR-5, keeps the tab open, as R-QR-5 of [PRD] says; `UC-9` is an example."), [])

    def test_an_item_written_bare(self) -> None:
        found: list[str] = self.check("As R-UX-1 shows the cart.")
        self.assertEqual(len(found), 1, found)
        self.assertIn("R-UX-1 is an item", found[0])

    def test_a_part_with_no_source(self) -> None:
        found: list[str] = self.check("The tab stays open, as R-QR-5 says.")
        self.assertEqual(len(found), 1, found)
        self.assertIn("R-QR-5 is a part of [PRD]", found[0])

    def test_an_id_that_names_no_item(self) -> None:
        found: list[str] = self.check("As R-UX-99 says.")
        self.assertEqual(len(found), 1, found)
        self.assertIn("names none", found[0])


if __name__ == "__main__":
    sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8")
    sys.stderr = io.TextIOWrapper(sys.stderr.buffer, encoding="utf-8")
    unittest.main(verbosity=2)
