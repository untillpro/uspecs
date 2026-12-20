# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
# pyright: strict
"""Tests of the `progress` that an item of a specification writes itself, `- progress: implemented` or `- progress: verified`, in the checker of the
skill uspecs-specshub: where it is taken and where TraceableItem-BR-5 refuses it, that BR-5 takes an item written `verified` as verified, and that
`uspecs.py stale` lists an item whose words changed since it wrote it.

Each test has a copy of the example of the skill, the hub `examples/shop`, in a temporary folder, writes on its items, and runs `uspecs.py` on it.
The items are those of the example: in `ordering`, `R-ARCH-1`, approved, which no Scenario names and which writes `verified`; `R-UX-1`, approved,
which no Scenario names and which writes nothing; `R-POS-11` and the use case `UC-TAB-2`, approved, which `SC-3` names; `R-PAY-12`, proposed;
`BR-2`, a BusinessRule; and the grant `TableQR-CG-1`; in `kitchen`, `UC-KIT-1`, the only use case, with one Feature.

Run: uv run projects/uspecs/tests/test_progress.py
"""

from __future__ import annotations

import io
import re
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
ORDERING: str = "specs/products/ordering"
KITCHEN: str = "specs/products/kitchen/contexts/kitchen"
WRITTEN: str = "TraceableItem-BR-5"
APPROVED: str = "- status: approved"


def run(*args: str) -> list[str]:
    """The lines that `uspecs.py` prints, on both streams."""
    done: subprocess.CompletedProcess[str] = subprocess.run([sys.executable, str(CHECK), *args], capture_output=True, encoding="utf-8", check=False)
    return (done.stdout + done.stderr).splitlines()


def git(*args: str, cwd: Path) -> str:
    done: subprocess.CompletedProcess[str] = subprocess.run(["git", "-C", str(cwd), *args], capture_output=True, encoding="utf-8", check=False)
    if done.returncode != 0:
        raise AssertionError(f"git {' '.join(args)}: {done.stderr.strip()}")
    return done.stdout.strip()


def commit(repo: Path, message: str) -> None:
    git("add", "--all", cwd=repo)
    git("-c", "user.name=test", "-c", "user.email=test@example.com", "commit", "--quiet", "-m", message, cwd=repo)


def remove(folder: Path) -> None:
    """Remove a folder; git writes its objects read-only, which Windows does not delete."""
    for path in folder.rglob("*"):
        if path.is_file():
            path.chmod(stat.S_IREAD | stat.S_IWRITE)
    shutil.rmtree(folder)


def swap(path: Path, old: str, new: str) -> None:
    """Replace the one place of a file that reads `old`."""
    text: str = path.read_text(encoding="utf-8")
    if text.count(old) != 1:
        raise AssertionError(f"{path.name}: expected {old!r} once, found it {text.count(old)} times")
    path.write_text(text.replace(old, new), encoding="utf-8", newline="\n")


def write_progress(path: Path, progress: str, after: str = APPROVED) -> None:
    """Write `- progress:` after the status of an item, the only line of its file that reads `after`."""
    swap(path, after + "\n", f"{after}\n- progress: {progress}\n")


def of(lines: list[str], level: str, rule: str = "", file: str = "") -> list[str]:
    """The lines of a level, `error` or `todo`, of a rule, by its ID, and of a file, by its name: `error: <path>:<line>: <skill>/<rule>: ...`."""
    return [line for line in lines if line.startswith(f"{level}: ") and (not rule or f"/{rule}: " in line) and (not file or f"/{file}:" in line)]


class WrittenProgress(unittest.TestCase):
    def setUp(self) -> None:
        self.temp: Path = Path(tempfile.mkdtemp(prefix="uspecs-progress-"))
        self.addCleanup(remove, self.temp)
        self.hub: Path = self.temp / "shop"
        shutil.copytree(EXAMPLE, self.hub)
        self.ordering: Path = self.hub / ORDERING
        self.kitchen: Path = self.hub / KITCHEN

    def check(self) -> list[str]:
        return run("check", str(self.hub))

    def test_an_item_written_verified_is_verified(self) -> None:
        lines: list[str] = self.check()
        self.assertEqual(of(lines, "error"), [])
        # BR-5 asks nothing more of the requirement that writes `verified`, and still asks it of the one that writes nothing
        self.assertEqual(of(lines, "todo", "BR-5", "R-ARCH-1.md"), [])
        asked: list[str] = of(lines, "todo", "BR-5", "R-UX-1.md")
        self.assertEqual(len(asked), 1, lines)
        self.assertIn("is not `verified` yet", asked[0])

    def test_an_item_written_implemented_is_not_verified_yet(self) -> None:
        swap(self.ordering / "normative" / "R-ARCH-1.md", "- progress: verified", "- progress: implemented")
        lines: list[str] = self.check()
        self.assertEqual(of(lines, "error"), [])
        self.assertEqual(len(of(lines, "todo", "BR-5", "R-ARCH-1.md")), 1, lines)

    def test_refused_on_an_item_that_a_scenario_verifies(self) -> None:
        write_progress(self.ordering / "normative" / "R-POS-11.md", "verified")
        write_progress(self.ordering / "contexts" / "payment" / "uc" / "UC-TAB-2.md", "implemented")
        lines: list[str] = self.check()
        requirement: list[str] = of(lines, "error", WRITTEN, "R-POS-11.md")
        self.assertEqual(len(requirement), 1, lines)
        self.assertIn("SC-3 verifies it", requirement[0])
        # A Scenario of a path of the use case verifies a part of it, so the use case writes nothing either
        use_case: list[str] = of(lines, "error", WRITTEN, "UC-TAB-2.md")
        self.assertEqual(len(use_case), 1, lines)
        self.assertIn("SC-3 verifies it", use_case[0])
        self.assertEqual(len(of(lines, "error")), 2, lines)

    def test_refused_on_an_item_that_is_not_approved(self) -> None:
        write_progress(self.ordering / "normative" / "R-PAY-12.md", "implemented", "- status: proposed")
        lines: list[str] = self.check()
        refused: list[str] = of(lines, "error", WRITTEN, "R-PAY-12.md")
        self.assertEqual(len(refused), 1, lines)
        self.assertIn("it is not approved", refused[0])
        self.assertEqual(len(of(lines, "error")), 1, lines)

    def test_refused_partly_and_any_other_word(self) -> None:
        swap(self.ordering / "normative" / "R-ARCH-1.md", "- progress: verified", "- progress: partly")
        write_progress(self.ordering / "normative" / "R-UX-1.md", "done")
        lines: list[str] = self.check()
        partly: list[str] = of(lines, "error", WRITTEN, "R-ARCH-1.md")
        self.assertEqual(len(partly), 1, lines)
        self.assertIn("`partly` is never written", partly[0])
        # A word that is no Progress is refused as the value of any field of an enum type is
        self.assertEqual(len(of(lines, "error", "SpecificationItem-BR-9", "R-UX-1.md")), 1, lines)
        self.assertEqual(of(lines, "error", WRITTEN, "R-UX-1.md"), [])
        self.assertEqual(len(of(lines, "error")), 2, lines)

    def test_taken_on_a_business_rule_and_a_grant(self) -> None:
        write_progress(self.ordering / "normative" / "BR-2.md", "implemented")
        write_progress(self.ordering / "channels" / "TableQR.md", "verified", "### TableQR-CG-1: Who uses it\n\n" + APPROVED)
        self.assertEqual(of(self.check(), "error"), [])

    def test_a_use_case_with_no_scenario_writes_it_for_the_whole(self) -> None:
        # The only Feature of the context goes, and what its use case says of it; `fix` writes the indexes again
        shutil.rmtree(self.kitchen / "verification")
        use_case: Path = self.kitchen / "uc" / "UC-KIT-1.md"
        swap(use_case, "[UC-KIT-1.feature](../verification/UC-KIT-1.feature) tests it with two orders placed one after the other.\n\n", "")
        # The use case and its requirement have a status each: the place of the first is told by the field after it, of the second by
        # the upstream before it
        swap(use_case, APPROVED + "\n- primary_actor", APPROVED + "\n- progress: implemented\n- primary_actor")
        requirement: str = "- upstreams:\n  - [ProductManagement]\n" + APPROVED
        # It is no further than its requirement, which writes nothing yet
        behind: list[str] = of(run("fix", str(self.hub)), "error")
        self.assertEqual(len(behind), 1, behind)
        self.assertIn(f"/{WRITTEN}: its requirement UC-KIT-1-R1 is not implemented yet", behind[0])
        # The error is of the use case, at the line of it that names the requirement
        self.assertIn("/UC-KIT-1.md:", behind[0])
        # Both implemented: its paths are still to be verified, line 1, and its requirement, further down
        write_progress(use_case, "implemented", requirement)
        lines: list[str] = self.check()
        self.assertEqual(of(lines, "error"), [])
        paths: list[str] = of(lines, "todo", "BR-5", "UC-KIT-1.md:1")
        self.assertEqual(len(paths), 1, lines)
        self.assertIn("its path UC-KIT-1-main has no Scenario", paths[0])
        self.assertEqual(len(of(lines, "todo", "BR-5", "UC-KIT-1.md")), 2, lines)
        # Verified before its requirement is
        swap(use_case, APPROVED + "\n- progress: implemented\n- primary_actor", APPROVED + "\n- progress: verified\n- primary_actor")
        behind = of(self.check(), "error")
        self.assertEqual(len(behind), 1, behind)
        self.assertIn(f"/{WRITTEN}: its requirement UC-KIT-1-R1 is not verified yet", behind[0])
        # Both verified: the whole of it is, and BR-5 asks nothing more of it
        swap(use_case, requirement + "\n- progress: implemented", requirement + "\n- progress: verified")
        lines = self.check()
        self.assertEqual(of(lines, "error"), [])
        self.assertEqual(of(lines, "todo", "BR-5", "UC-KIT-1.md"), [])

    def test_a_deferred_requirement_holds_no_use_case_back(self) -> None:
        shutil.rmtree(self.kitchen / "verification")
        use_case: Path = self.kitchen / "uc" / "UC-KIT-1.md"
        swap(use_case, "[UC-KIT-1.feature](../verification/UC-KIT-1.feature) tests it with two orders placed one after the other.\n\n", "")
        swap(use_case, APPROVED + "\n- primary_actor", APPROVED + "\n- progress: verified\n- primary_actor")
        swap(use_case, "- upstreams:\n  - [ProductManagement]\n" + APPROVED, "- upstreams:\n  - [ProductManagement]\n- status: deferred")
        self.assertEqual(of(run("fix", str(self.hub)), "error", WRITTEN), [])

    def test_stale_lists_an_item_whose_words_changed(self) -> None:
        git("init", "--quiet", cwd=self.hub)
        commit(self.hub, "The example")
        lines: list[str] = run("stale", str(self.hub))
        self.assertRegex(lines[-1], r" flagged Scenarios, 1 item that writes its progress, 0 to check again$")
        swap(self.ordering / "normative" / "R-ARCH-1.md", "Our apps never handle card data.", "Our apps never handle or store card data.")
        commit(self.hub, "A requirement reworded")
        lines = run("stale", str(self.hub))
        self.assertRegex(lines[-1], r", 1 to check again$")
        listed: list[str] = [line for line in lines if re.search(r"R-ARCH-1\.md:1: R-ARCH-1, verified since [0-9a-f]+ of ", line)]
        self.assertEqual(len(listed), 1, lines)
        self.assertIn("changed since: itself", listed[0])


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8")
    program = unittest.main(exit=False, verbosity=2)
    return 0 if program.result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())
