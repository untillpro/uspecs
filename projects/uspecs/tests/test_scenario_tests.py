# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
# pyright: strict
"""Tests of the first part of `uspecs.py check-code` of the skill uspecs-specshub: that a test names each Scenario newly implemented, Scenario-BR-9.

Each test has a hub of its own in a temporary folder, a copy of the example of the skill, `examples/shop`, in a repository of git, with its branch
`main` and a branch `change`, and one more repository, `shop-web`, listed in `repos.yml` and mounted in `.repos/`. The checks of the projects of the
example, which need Go, are replaced by one that needs only git, so that a run shows whether they were reached.

The Scenarios are those of the example: in `ordering`, `SC-3`, flagged; in `kitchen`, `SC-1` and `SC-2`, flagged, whose flags a test takes off on
`main` and sets on the branch.

Run: uv run projects/uspecs/tests/test_scenario_tests.py
"""

from __future__ import annotations

import io
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from dataclasses import dataclass
from pathlib import Path

ROOT: Path = Path(__file__).resolve().parents[3]
SKILL: Path = ROOT / ".claude" / "skills" / "uspecs-specshub"
CHECK: Path = SKILL / "scripts" / "uspecs.py"
EXAMPLE: Path = SKILL / "examples" / "shop"
FEATURE: str = "specs/products/kitchen/contexts/kitchen/verification/UC-KIT-1.feature"
BACKEND: str = "specs/projects/ordering-backend/ordering-backend.md"
RULE: str = "/Scenario-BR-9: "
# What the check of the project prints, once it runs
REACHED: str = "run: ordering-backend: "


@dataclass
class Answer:
    code: int
    lines: list[str]

    @property
    def errors(self) -> list[str]:
        return [line for line in self.lines if line.startswith("error: ")]

    @property
    def ran(self) -> bool:
        """Whether the checks of the projects ran."""
        return any(line.startswith(REACHED) for line in self.lines)


def git(*args: str, cwd: Path) -> None:
    done: subprocess.CompletedProcess[str] = subprocess.run(["git", *args], cwd=cwd, capture_output=True, encoding="utf-8", check=False)
    if done.returncode != 0:
        raise AssertionError(f"git {' '.join(args)}: {done.stderr.strip()}")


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


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


def flag(feature: Path, key: str, on: bool) -> None:
    """Flag a Scenario of a Feature `@implemented`, or take its flag off."""
    plain: str = f"@{key} @approved @UC"
    flagged: str = f"@{key} @approved @implemented @UC"
    swap(feature, plain if on else flagged, flagged if on else plain)


class ScenarioTests(unittest.TestCase):
    template: Path

    @classmethod
    def setUpClass(cls) -> None:
        """The hub and its repository, made once, of which each test gets a copy."""
        cls.template = Path(tempfile.mkdtemp(prefix="uspecs-scenario-tests-"))
        cls.addClassCleanup(remove, cls.template)
        hub: Path = cls.template / "shop"
        shutil.copytree(EXAMPLE, hub)
        swap(hub / BACKEND, "- `go vet ./...`: the mistakes that the compiler lets through; on `*.go`\n- `go test ./...`: its tests; on `*.go`, `go.mod`", "- `git --version`: a check that passes")
        swap(hub / BACKEND, "- Go, `go`: builds", "- Go: builds")
        write(hub / ".specshub" / "repos.yml", "repos:\n  - name: shop-web\n    url: https://example.com/shop-web\n    default_branch: main\n")
        write(hub / ".gitignore", ".repos/\n")
        # Neither Scenario of the kitchen is implemented on `main`
        flag(hub / FEATURE, "SC-1", False)
        flag(hub / FEATURE, "SC-2", False)
        git("init", "--quiet", "--initial-branch=main", ".", cwd=hub)
        commit(hub, "The hub")
        git("checkout", "--quiet", "-b", "change", cwd=hub)
        web: Path = hub / ".repos" / "shop-web"
        write(web / "readme.txt", "The web app\n")
        git("init", "--quiet", "--initial-branch=main", ".", cwd=web)
        commit(web, "The web app")
        # A change of the code of a project, whose check is to run
        write(hub / "code" / "backend" / "tabs" / "new.go", "package tabs\n")

    def setUp(self) -> None:
        self.temp: Path = Path(tempfile.mkdtemp(prefix="uspecs-scenario-tests-"))
        self.addCleanup(remove, self.temp)
        self.hub: Path = self.temp / "shop"
        shutil.copytree(self.template / "shop", self.hub)
        self.feature: Path = self.hub / FEATURE
        self.web: Path = self.hub / ".repos" / "shop-web"

    def flag(self, key: str) -> None:
        flag(self.feature, key, True)

    def check(self, *args: str) -> Answer:
        env: dict[str, str] = {name: value for name, value in os.environ.items() if name != "USPECS_BASE"}
        done: subprocess.CompletedProcess[str] = subprocess.run([sys.executable, str(CHECK), "check-code", str(self.hub), *args], capture_output=True, encoding="utf-8", env=env, check=False)
        return Answer(done.returncode, (done.stdout + done.stderr).splitlines())

    def assert_passes(self, answer: Answer, first: str) -> None:
        self.assertEqual(answer.code, 0, answer.lines)
        self.assertEqual(answer.errors, [])
        self.assertIn(first, answer.lines)
        self.assertTrue(answer.ran, answer.lines)

    def assert_no_test(self, answer: Answer, *names: str) -> None:
        self.assertEqual(answer.code, 1, answer.lines)
        self.assertEqual(len(answer.errors), len(names), answer.lines)
        for name, error in zip(names, answer.errors):
            self.assertIn(RULE + name + " is newly implemented", error)
            self.assertIn("UC-KIT-1.feature:", error)
        self.assertFalse(answer.ran, answer.lines)

    def test_a_test_in_the_hub_names_it(self) -> None:
        self.flag("SC-1")
        # Neither the flag nor the test is committed
        write(self.hub / "code" / "backend" / "kitchen" / "tickets_test.go", 't.Run("test:kitchen:SC-1: the tickets, the oldest first", nil)\n')
        self.assert_passes(self.check(), "1 Scenario(s) newly implemented: kitchen:SC-1")

    def test_committed_or_not(self) -> None:
        self.flag("SC-1")
        commit(self.hub, "The Scenario implemented")
        self.assert_no_test(self.check(), "kitchen:SC-1")

    def test_a_test_in_another_repository_names_it(self) -> None:
        self.flag("SC-1")
        write(self.web / "src" / "queue.test.ts", "// test:kitchen:SC-1: the tickets, the oldest first\n")
        self.assert_passes(self.check(), "1 Scenario(s) newly implemented: kitchen:SC-1")

    def test_one_test_names_two(self) -> None:
        self.flag("SC-1")
        self.flag("SC-2")
        write(self.web / "queue.test.ts", 'test("test:kitchen:SC-1 test:kitchen:SC-2: the tickets", () => {})\n')
        self.assert_passes(self.check(), "2 Scenario(s) newly implemented: kitchen:SC-1, kitchen:SC-2")

    def test_no_test_names_it(self) -> None:
        self.flag("SC-1")
        self.flag("SC-2")
        write(self.web / "queue.test.ts", "// test:kitchen:SC-2: the backend can't be reached\n")
        answer: Answer = self.check()
        self.assert_no_test(answer, "kitchen:SC-1")
        self.assertTrue(answer.errors[0].endswith("and no test names it, `test:kitchen:SC-1`"), answer.errors[0])

    def test_the_repository_with_the_test_is_not_there(self) -> None:
        self.flag("SC-1")
        remove(self.web)
        answer: Answer = self.check()
        self.assert_no_test(answer, "kitchen:SC-1")
        self.assertIn("not searched, as not there: shop-web", answer.errors[0])

    def test_a_repository_not_there_is_no_matter_once_a_test_is_found(self) -> None:
        self.flag("SC-1")
        remove(self.web)
        write(self.hub / "code" / "backend" / "kitchen" / "tickets_test.go", "// test:kitchen:SC-1: the tickets\n")
        self.assert_passes(self.check(), "1 Scenario(s) newly implemented: kitchen:SC-1")

    def test_checked_by_hand(self) -> None:
        swap(self.feature, "@SC-1 @approved @UC", "@SC-1 @approved @implemented @manual @UC")
        self.assert_passes(self.check(), "1 Scenario(s) newly implemented: kitchen:SC-1 (manual)")
        # The tag is no upstream, which the checker would say names no item
        done: subprocess.CompletedProcess[str] = subprocess.run([sys.executable, str(CHECK), str(self.hub)], capture_output=True, encoding="utf-8", check=False)
        lines: list[str] = (done.stdout + done.stderr).splitlines()
        self.assertIn("2 products", lines[-1])
        self.assertEqual([line for line in lines if line.startswith("error: ") and "UC-KIT-1.feature:" in line], [])

    def test_flagged_on_main_already(self) -> None:
        # SC-3 is flagged on `main` with no test, and its file changes
        swap(self.hub / "specs/products/ordering/contexts/payment/verification/UC-TAB-2.feature", "@SC-3 @approved @implemented", "@SC-3 @approved @verified")
        self.assert_passes(self.check(), "0 Scenario(s) newly implemented, no test looked for")

    def test_its_file_was_moved(self) -> None:
        folder: Path = self.hub / "specs/products/ordering/contexts/payment/verification"
        (folder / "UC-TAB-2.feature").rename(folder / "settle.feature")
        self.assert_passes(self.check(), "0 Scenario(s) newly implemented, no test looked for")

    def test_a_feature_in_a_folder_of_its_own(self) -> None:
        # SC-3 is flagged on `main`, in a folder of `verification/`, which is moved
        folder: Path = self.hub / "specs/products/ordering/contexts/payment/verification"
        (folder / "bill").mkdir()
        (folder / "UC-TAB-2.feature").rename(folder / "bill" / "UC-TAB-2.feature")
        commit(self.hub, "In a folder")
        git("branch", "--force", "main", "HEAD", cwd=self.hub)
        (folder / "bill").rename(folder / "check")
        write(self.hub / "code" / "backend" / "tabs" / "newer.go", "package tabs\n")
        self.assert_passes(self.check(), "0 Scenario(s) newly implemented, no test looked for")

    def test_another_hub_has_a_product_of_the_same_name(self) -> None:
        # Its SC-1 is flagged on `main`, and its file changes
        other: Path = self.hub / "examples/cafe/specs/products/kitchen/contexts/kitchen/verification/UC-1.feature"
        write(other, "Feature: Another\n\n  @SC-1 @approved @implemented @UC-1-main\n  Scenario: Another\n    Given a cafe\n")
        commit(self.hub, "Another hub")
        git("branch", "--force", "main", "HEAD", cwd=self.hub)
        swap(other, "Given a cafe", "Given another cafe")
        self.flag("SC-1")
        self.assert_no_test(self.check(), "kitchen:SC-1")

    def test_the_code_of_a_project_is_a_repository_in_the_hub(self) -> None:
        self.flag("SC-1")
        code: Path = self.hub / "code" / "backend"
        write(code / "kitchen" / "tickets_test.go", "// test:kitchen:SC-1: the tickets\n")
        git("rm", "-r", "--quiet", "--cached", "code/backend", cwd=self.hub)
        git("init", "--quiet", "--initial-branch=main", ".", cwd=code)
        commit(code, "The backend")
        write(code / "tabs" / "newer.go", "package tabs\n")
        self.assert_passes(self.check(), "1 Scenario(s) newly implemented: kitchen:SC-1")

    def test_git_is_set_to_color_always(self) -> None:
        self.flag("SC-1")
        git("config", "color.ui", "always", cwd=self.web)
        write(self.web / "queue.test.ts", "// test:kitchen:SC-1: the tickets\n")
        self.assert_passes(self.check(), "1 Scenario(s) newly implemented: kitchen:SC-1")

    def test_only_a_longer_name_is_found(self) -> None:
        self.flag("SC-1")
        write(self.web / "queue.test.ts", "// test:kitchen:SC-12, test:kitchen:SC-10: others\n// test:big-kitchen:SC-1: another product\n")
        self.assert_no_test(self.check(), "kitchen:SC-1")

    def test_only_the_id_or_another_product_is_found(self) -> None:
        self.flag("SC-1")
        write(self.web / "queue.test.ts", "// test:SC-1: with no product\n// test:ordering:SC-1: another product\n")
        self.assert_no_test(self.check(), "kitchen:SC-1")

    def test_a_mention_is_no_test(self) -> None:
        self.flag("SC-1")
        write(self.web / "src" / "queue.ts", "// see kitchen:SC-1, and the latest:kitchen:SC-1\n")
        self.assert_no_test(self.check(), "kitchen:SC-1")

    def test_a_specification_and_markdown_are_no_test(self) -> None:
        self.flag("SC-1")
        write(self.web / "README.md", "test:kitchen:SC-1 is tested by hand\n")
        write(self.hub / "specs" / "projects" / "kitchen-web" / "notes.txt", "test:kitchen:SC-1\n")
        swap(self.feature, "Feature: ", "# test:kitchen:SC-1\nFeature: ")
        self.assert_no_test(self.check(), "kitchen:SC-1")

    def test_the_base_is_unknown(self) -> None:
        self.flag("SC-1")
        answer: Answer = self.check("--base", "nowhere")
        self.assertEqual(answer.code, 2, answer.lines)
        self.assertEqual(len(answer.errors), 1, answer.lines)
        self.assertIn("`nowhere` is no reference of git there", answer.errors[0])
        self.assertIn("--base", answer.errors[0])
        self.assertFalse(answer.ran, answer.lines)

    def test_a_base_of_its_own(self) -> None:
        self.flag("SC-1")
        commit(self.hub, "The Scenario implemented")
        # Against the commit itself, nothing is new, nor is any file of a project changed
        answer: Answer = self.check("--base", "HEAD")
        self.assertEqual(answer.code, 0, answer.lines)
        self.assertIn("0 Scenario(s) newly implemented, no test looked for", answer.lines)

    def test_a_project_named_runs_its_checks_alone(self) -> None:
        self.flag("SC-1")
        answer: Answer = self.check("ordering-backend")
        self.assertEqual(answer.code, 0, answer.lines)
        self.assertTrue(answer.ran, answer.lines)
        self.assertFalse(any("newly implemented" in line for line in answer.lines), answer.lines)


if __name__ == "__main__":
    for stream in (sys.stdout, sys.stderr):
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8")
    unittest.main()
