# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
# pyright: strict
"""Tests of `uspecs.py reserve` of the skill uspecs-specshub, the reservation of the next numbers of series of numbered items.

Each test has a remote of its own, a bare repository in a temporary folder, and a clone of it that holds a copy of the example of the skill at
`products/ordering`. The expected numbers follow the files of the items of the example, named by their IDs, read apart from the checker.

Run: uv run projects/uspecs/tests/test_reserve.py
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
EXAMPLE: Path = SKILL / "examples" / "shop" / "specs" / "products" / "ordering"
COUNTERS: str = "refs/uspecs/ids"
# The branch that held the counters before
OLD: str = "refs/heads/_uspecs-ids"
# The path of the specification in the repository, which names its counters
SPEC: str = "products/ordering"


def git(*args: str, cwd: Path) -> str:
    done: subprocess.CompletedProcess[str] = subprocess.run(["git", "-C", str(cwd), *args], capture_output=True, encoding="utf-8", check=False)
    if done.returncode != 0:
        raise AssertionError(f"git {' '.join(args)}: {done.stderr.strip()}")
    return done.stdout.strip()


def command(clone: Path, *series: str) -> list[str]:
    return [sys.executable, str(CHECK), "reserve", str(clone / SPEC), *series]


def reserve(clone: Path, *series: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command(clone, *series), capture_output=True, encoding="utf-8", check=False)


def highest(spec: Path, series: str) -> int:
    """The highest number of a series among the files of the items, each named by its ID (BR-13)."""
    pattern: re.Pattern[str] = re.compile(rf"{re.escape(series)}-([0-9]+)\.md")
    return max((int(match.group(1)) for path in spec.rglob("*.md") if (match := pattern.fullmatch(path.name))), default=0)


def remove(folder: Path) -> None:
    """Remove a folder; git writes its objects read-only, which Windows does not delete."""
    for path in folder.rglob("*"):
        if path.is_file():
            path.chmod(stat.S_IREAD | stat.S_IWRITE)
    shutil.rmtree(folder)


class Reserve(unittest.TestCase):
    def setUp(self) -> None:
        self.temp: Path = Path(tempfile.mkdtemp(prefix="uspecs-reserve-"))
        self.addCleanup(remove, self.temp)
        self.remote: Path = self.temp / "remote.git"
        git("init", "--bare", "--quiet", str(self.remote), cwd=self.temp)
        self.clone: Path = self.clone_of("one")
        shutil.copytree(EXAMPLE, self.clone / SPEC)
        git("add", "--all", cwd=self.clone)
        git("-c", "user.name=test", "-c", "user.email=test@example.com", "commit", "--quiet", "-m", "The example", cwd=self.clone)
        git("push", "--quiet", "origin", "HEAD", cwd=self.clone)

    def clone_of(self, name: str) -> Path:
        git("clone", "--quiet", str(self.remote), name, cwd=self.temp)
        return self.temp / name

    def counter(self, series: str) -> str:
        return git("show", f"{COUNTERS}:{SPEC}/{series}", cwd=self.remote)

    def test_the_first_reservation_follows_the_ids_of_the_checkout(self) -> None:
        g: int = highest(self.clone / SPEC, "G")
        uc: int = highest(self.clone / SPEC, "UC-TAB")
        done = reserve(self.clone, "G", "UC-TAB", "2")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(done.stdout.split(), [f"G-{g + 1}", f"UC-TAB-{uc + 1}", f"UC-TAB-{uc + 2}"])
        self.assertEqual((self.counter("G"), self.counter("UC-TAB")), (str(g + 1), str(uc + 2)))

    def test_the_next_reservation_follows_the_counter(self) -> None:
        g: int = highest(self.clone / SPEC, "G")
        self.assertEqual(reserve(self.clone, "G").stdout.split(), [f"G-{g + 1}"])
        self.assertEqual(reserve(self.clone, "G").stdout.split(), [f"G-{g + 2}"])

    def test_an_id_written_by_hand_moves_the_counter_on(self) -> None:
        reserve(self.clone, "G")
        written: int = highest(self.clone / SPEC, "G") + 10
        (self.clone / SPEC / "goals" / f"G-{written}.md").write_text(f"# G-{written}: Written by hand\n", encoding="utf-8")
        self.assertEqual(reserve(self.clone, "G").stdout.split(), [f"G-{written + 1}"])

    def test_reservations_at_once_get_numbers_of_their_own(self) -> None:
        # Six at once, three in each of two clones, so that they race on the remote, and in one repository too
        uc: int = highest(self.clone / SPEC, "UC-TAB")
        clones: list[Path] = [self.clone, self.clone_of("two")]
        runs: list[subprocess.Popen[str]] = [
            subprocess.Popen(command(clones[n % 2], "UC-TAB", "2"), stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8") for n in range(6)
        ]
        # All of them end before any check, so that none is left running in the folder that the cleanup removes
        outputs: list[tuple[str, str]] = [run.communicate() for run in runs]
        ids: list[str] = []
        for run, (out, err) in zip(runs, outputs):
            self.assertEqual(run.returncode, 0, err)
            ids += out.split()
        self.assertEqual(sorted(ids, key=lambda id: int(id.rpartition("-")[2])), [f"UC-TAB-{n}" for n in range(uc + 1, uc + 13)])
        self.assertEqual(self.counter("UC-TAB"), str(uc + 12))

    def old_branch(self, **counters: int) -> str:
        """The branch of the counters as an older copy of the skill left it, with no ref yet; its tip."""
        work: Path = self.clone_of("old")
        git("checkout", "--quiet", "--orphan", "counters", cwd=work)
        git("rm", "-r", "--quiet", "--force", ".", cwd=work)
        for series, number in counters.items():
            (work / SPEC).mkdir(parents=True, exist_ok=True)
            (work / SPEC / series).write_text(f"{number}\n", encoding="utf-8", newline="\n")
        git("add", "--all", cwd=work)
        git("-c", "user.name=test", "-c", "user.email=test@example.com", "commit", "--quiet", "-m", "Reserve", cwd=work)
        git("push", "--quiet", "origin", f"HEAD:{OLD}", cwd=work)
        return git("rev-parse", "HEAD", cwd=work)

    def test_the_counters_of_the_old_branch_are_taken_over(self) -> None:
        old: str = self.old_branch(G=70, UC=80)
        self.assertEqual(reserve(self.clone, "G").stdout.split(), ["G-71"])
        self.assertEqual(reserve(self.clone, "UC").stdout.split(), ["UC-81"])
        self.assertEqual((self.counter("G"), self.counter("UC")), ("71", "81"))
        # With the history of the branch
        git("merge-base", "--is-ancestor", old, COUNTERS, cwd=self.remote)

    def test_the_old_branch_is_closed(self) -> None:
        # An older copy stops at a counter that is no number, so each of them holds a text
        self.old_branch(G=70, UC=80)
        self.assertEqual(reserve(self.clone, "G").returncode, 0)
        for series in ("G", "UC"):
            self.assertTrue(git("show", f"{OLD}:{SPEC}/{series}", cwd=self.remote).startswith(f"moved to {COUNTERS}"))
        closed: str = git("rev-parse", OLD, cwd=self.remote)
        self.assertEqual(reserve(self.clone, "G").stdout.split(), ["G-72"])
        self.assertEqual(git("rev-parse", OLD, cwd=self.remote), closed)

    def test_a_fork_with_the_closed_branch_alone_starts_from_what_it_held(self) -> None:
        self.old_branch(G=70, UC=80)
        self.assertEqual(reserve(self.clone, "G").returncode, 0)
        git("update-ref", "-d", COUNTERS, cwd=self.remote)
        self.assertEqual(reserve(self.clone, "R").returncode, 0)
        self.assertEqual(reserve(self.clone, "UC").stdout.split(), ["UC-81"])

    def test_a_remote_with_no_atomic_push_is_taken_over_too(self) -> None:
        self.old_branch(G=70)
        git("config", "receive.advertiseAtomic", "false", cwd=self.remote)
        self.assertEqual(reserve(self.clone, "G").stdout.split(), ["G-71"])
        self.assertTrue(git("show", f"{OLD}:{SPEC}/G", cwd=self.remote).startswith("moved"))

    def test_reservations_at_once_take_over_the_old_branch_once(self) -> None:
        self.old_branch(G=70)
        runs: list[subprocess.Popen[str]] = [
            subprocess.Popen(command(self.clone, "G"), stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8") for _ in range(4)
        ]
        outputs: list[tuple[str, str]] = [run.communicate() for run in runs]
        self.assertEqual(sorted(out.strip() for out, _ in outputs), [f"G-{n}" for n in range(71, 75)], outputs)

    def test_a_remote_that_cannot_be_reached_reserves_nothing(self) -> None:
        git("remote", "set-url", "origin", str(self.temp / "missing.git"), cwd=self.clone)
        done = reserve(self.clone, "G")
        self.assertEqual(done.returncode, 1)
        self.assertEqual(done.stdout, "")
        self.assertTrue(done.stderr.startswith(f"error: no ID reserved: cannot fetch {COUNTERS} from origin"), done.stderr)

    def test_a_wrong_series_reserves_nothing(self) -> None:
        done = reserve(self.clone, "X")
        self.assertEqual(done.returncode, 2)
        self.assertIn("X: expected a series of numbered items", done.stderr)
        self.assertEqual(git("ls-remote", str(self.remote), COUNTERS, cwd=self.temp), "")


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8")
    program = unittest.main(exit=False, verbosity=2)
    return 0 if program.result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())
