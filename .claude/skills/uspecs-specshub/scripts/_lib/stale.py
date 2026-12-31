"""`uspecs.py stale <path>`: the flagged Scenarios, `@implemented` or `@verified`, that changed since they were flagged, or whose path, requirement,
or use case did, and the items that write their `progress` themselves, whose words changed since, by the history of git, so that they are checked
again, Scenario-BR-8 and TraceableItem-BR-5; a flag that is not committed yet is of the specification as it is."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path

from .format import DECIDED, FLAGS, MANUAL, STATUS
from .items import Item, field_value
from .md import prose
from .prd import Prd
from .check_code import git

TAGS: re.Pattern[str] = re.compile(r"@\S+")
# A heading of Gherkin, which ends the Scenario before it, and the one of the examples of an outline, which does not
KEYWORD: re.Pattern[str] = re.compile(r"(Scenario Outline|Scenario|Example|Background|Rule|Feature):\s*(.*)")
EXAMPLES: re.Pattern[str] = re.compile(r"(?:Examples|Scenarios):")
# A doc string of a step, whose lines are its text, whatever they start with
DOC_STRING: tuple[str, str] = ('"""', "```")
HEADING: re.Pattern[str] = re.compile(r"(#+)\s+(.*?)\s*$")
DEFINITION: re.Pattern[str] = re.compile(r"\[[^\]]+\]:\s")
# The field `progress` of an item that no Scenario verifies, in its file
PROGRESS: re.Pattern[str] = re.compile(r"- progress:\s*(\w+)")
# What a use case says of its paths together, which every Scenario of it checks
CONDITION: re.Pattern[str] = re.compile(r"- (precondition|success_guarantee|minimal_guarantee|applies_in|applies_when):")


@dataclass
class Written:
    """A Scenario as a version of its file writes it: its flag, if any, and its words, the rest of its tags but its status and `@manual`, its
    name, and its steps, with its examples, if it is an outline, and the `Background` of its Feature, which is a part of each; then its line, and
    whether it is tagged `@manual`."""

    flag: str | None
    words: list[str]
    line: int = 1
    manual: bool = False


def scenarios_of(text: str) -> dict[str, Written]:
    """The Scenarios of a `.feature` file, by their IDs."""
    found: dict[str, Written] = {}
    background: list[str] = []
    tags: list[str] = []
    # What the lines belong to: the `Background`, a Scenario, or nothing
    words: list[str] | None = None
    # The mark that ends the doc string that the line is in, if any
    doc_string: str | None = None
    for line_no, raw in enumerate(text.splitlines(), start=1):
        line: str = raw.strip()
        if doc_string is not None or line.startswith(DOC_STRING):
            doc_string = line[:3] if doc_string is None else None if line == doc_string else doc_string
            if words is not None:
                words.append(line)
            continue
        if not line or line.startswith("#"):
            continue
        if line.startswith("@"):
            # They are of what comes next: another Scenario, or the examples of this one
            tags += TAGS.findall(line)
            continue
        heading: re.Match[str] | None = KEYWORD.match(line)
        if heading is None:
            if EXAMPLES.match(line) and words is not None:
                words += tags
                tags = []
            if words is not None:
                words.append(line)
            continue
        words = None
        if heading.group(1) == "Background":
            words = background
        elif heading.group(1) not in ("Feature", "Rule"):
            names: list[str] = [tag[1:] for tag in tags]
            flag: str | None = next((name for name in names if name in FLAGS), None)
            words = [*sorted(name for name in names if name not in FLAGS and name not in DECIDED and name != MANUAL), heading.group(2)]
            if (key := next((name for name in names if name.startswith("SC-")), None)) is not None:
                found[key] = Written(flag, words, line_no, MANUAL in names)
        tags = []
    for scenario in found.values():
        scenario.words = [*background, *scenario.words]
    return found


def section(text: str, names: tuple[str, ...]) -> list[str] | None:
    """The words of the section whose heading starts with one of the names, e.g. `main`, `3a.`, or `UC-12-R1:`, with the sections under it, but its
    status and the definitions of its links; None when there is none."""
    level: int = 0
    words: list[str] = []
    lines: list[str] = text.splitlines()
    # A `#` in a block of code is no heading
    outside: set[int] = {index for index, _ in prose(lines)}
    for index, raw in enumerate(lines):
        line: str = raw.strip()
        heading: re.Match[str] | None = HEADING.match(line) if index in outside else None
        if heading is not None and level and len(heading.group(1)) <= level:
            break
        if heading is not None and not level and any(heading.group(2) == name.rstrip(":.") or heading.group(2).startswith(name) for name in names):
            level = len(heading.group(1))
        if level and line and not DEFINITION.match(line) and not line.startswith(f"- {STATUS}:"):
            words.append(line)
    return words if level else None


def conditions(text: str) -> list[str]:
    """The precondition, the guarantees, and where it applies, of a use case, each with the lines under it."""
    words: list[str] = []
    inside: bool = False
    for raw in text.splitlines():
        if HEADING.match(raw) and raw.startswith("##"):
            break
        if raw.startswith("- "):
            inside = CONDITION.match(raw) is not None
        if inside and raw.strip():
            words.append(raw.strip())
    return words


@dataclass
class History:
    """The versions of the files of a product in the history of git, each read once."""

    top: Path
    texts: dict[tuple[str, str], str | None] = field(default_factory=lambda: {})
    logs: dict[str, list[tuple[str, str, str]]] = field(default_factory=lambda: {})
    files: dict[str, list[str]] = field(default_factory=lambda: {})

    def text(self, commit: str, path: str) -> str | None:
        if (commit, path) not in self.texts:
            self.texts[(commit, path)] = git(self.top, "show", f"{commit}:{path}")
        return self.texts[(commit, path)]

    def find(self, commit: str, path: str) -> str | None:
        """The text of a file in a commit, by its path, or, when it was elsewhere then, by its name, if only one file had it."""
        text: str | None = self.text(commit, path)
        if text is not None:
            return text
        if commit not in self.files:
            self.files[commit] = (git(self.top, "ls-tree", "-r", "-z", "--name-only", commit) or "").split("\0")
        named: list[str] = [other for other in self.files[commit] if other.rsplit("/", 1)[-1] == path.rsplit("/", 1)[-1]]
        return self.text(commit, named[0]) if len(named) == 1 else None

    def versions(self, path: str) -> list[tuple[str, str, str]]:
        """The commits that changed a file, the latest first, each with its date and the path of the file in it, through its renames: those of the
        branch itself, a merge as one, what it brought, since a commit of a branch merged later may be dated after a flag that it does not have."""
        if path in self.logs:
            return self.logs[path]
        log: str = git(self.top, "-c", "core.quotePath=false", "log", "--first-parent", "-m", "--follow", "--name-only", "--format=%x00%H %cs", "--", path) or ""
        found: list[tuple[str, str, str]] = []
        for entry in log.split("\0")[1:]:
            lines: list[str] = [line for line in entry.splitlines() if line]
            if len(lines) > 1:
                commit, date = lines[0].split(" ")
                found.append((commit, date, lines[-1]))
        self.logs[path] = found
        return found

    def flagged(self, path: str, key: str, flag: str) -> tuple[str, str, str] | None:
        """The commit that gave a Scenario the flag it has, with its date and the path of its file in it: the first of the latest commits in a row
        that hold it; None when the flag is not committed yet."""
        since: tuple[str, str, str] | None = None
        for commit, date, then in self.versions(path):
            written: Written | None = scenarios_of(self.text(commit, then) or "").get(key)
            if written is None or written.flag != flag:
                break
            since = (commit, date, then)
        return since

    def progressed(self, path: str, item: Item, progress: str) -> tuple[str, str, str] | None:
        """The commit that gave an item the `progress` it writes, as `flagged` gives it for a Scenario; None when it is not committed yet."""
        since: tuple[str, str, str] | None = None
        for commit, date, then in self.versions(path):
            written: Written | None = written_of(self.text(commit, then) or "", item)
            if written is None or written.flag != progress:
                break
            since = (commit, date, then)
        return since


def written_of(text: str, item: Item) -> Written | None:
    """An item that writes its `progress` itself, as a version of its file writes it: its progress, if any, and its words, the rest of its section.
    Its progress is that of its own lines, before the first heading under it: a section under it, a UCRequirement or a grant, writes its own."""
    words: list[str] | None = section(text, names_of(item))
    if words is None:
        return None
    under: int = next((index for index, word in enumerate(words) if index and HEADING.match(word) is not None), len(words))
    flags: list[str] = [found.group(1) for word in words[1:under] if (found := PROGRESS.fullmatch(word)) is not None]
    return Written(flags[0] if flags else None, [word for word in words if PROGRESS.fullmatch(word) is None])


def names_of(item: Item) -> tuple[str, ...]:
    """What the heading of an item starts with in its file: the label of a path, or its ID."""
    if item.kind == "Path":
        return (item.label,) if item.label == "main" else (f"{item.label}.",)
    return (f"{item.id}:",)


def changes(prd: Prd, scenario: Item, history: History, since: tuple[str, str, str]) -> list[str]:
    """What of a Scenario changed since a commit: the Scenario itself, what it verifies, a step with its path, and the conditions of its use case."""
    commit, _, then = since
    found: list[str] = []
    before: Written | None = scenarios_of(history.text(commit, then) or "").get(scenario.id)
    now: Written | None = scenarios_of(scenario.file.read_text(encoding="utf-8")).get(scenario.id)
    if before is None or now is None or before.words != now.words:
        found.append("itself")
    # The items it verifies, a step as its path, each once, then the use cases they are of
    verified: list[Item] = []
    use_cases: list[Item] = []
    for upstream in scenario.upstreams:
        item: Item | None = prd.by_qid.get(upstream.id)
        item = item.path if item is not None and item.path is not None else item
        if item is None:
            continue
        if item not in verified:
            verified.append(item)
        if item.uc is not None and item.uc not in use_cases:
            use_cases.append(item.uc)
    for item in verified:
        old: str | None = history.find(commit, item.file.relative_to(history.top).as_posix())
        if old is None or section(old, names_of(item)) != section(item.file.read_text(encoding="utf-8"), names_of(item)):
            found.append(item.qid)
    for use_case in use_cases:
        old = history.find(commit, use_case.file.relative_to(history.top).as_posix())
        if old is not None and conditions(old) != conditions(use_case.file.read_text(encoding="utf-8")):
            found.append(f"the conditions of {use_case.qid}")
    return found


def stale(prd: Prd) -> tuple[list[str], int, int] | None:
    """The flagged Scenarios of a product to check again, and the items that write their `progress` themselves, a line each, with the commit that
    flagged it and what changed since; then how many Scenarios are flagged, and how many items write their progress; None when its folder is in no
    repository of git."""
    top: str | None = git(prd.root, "rev-parse", "--show-toplevel")
    if top is None:
        return None
    history: History = History(Path(top.strip()).resolve())
    flagged: list[Item] = [item for item in prd.items if item.kind == "Scenario" and item.flag is not None]
    lines: list[str] = []
    for scenario in flagged:
        since = history.flagged(scenario.file.relative_to(history.top).as_posix(), scenario.id, scenario.flag or "")
        if since is not None and (found := changes(prd, scenario, history, since)):
            lines.append(f"{prd.rel(scenario.file)}:{scenario.line}: {scenario.id}, {scenario.flag} since {since[0][:7]} of {since[1]}; changed since: {', '.join(found)}")
    # An item that writes its progress itself is checked again once its own words change
    progressed: list[tuple[Item, str]] = [(item, progress) for item in prd.items if item.kind != "Scenario" and (progress := field_value(item, "progress")) is not None]
    for item, progress in progressed:
        since = history.progressed(item.file.relative_to(history.top).as_posix(), item, progress.strip())
        if since is None:
            continue
        before: Written | None = written_of(history.text(since[0], since[2]) or "", item)
        now: Written | None = written_of(item.file.read_text(encoding="utf-8"), item)
        if before is None or now is None or before.words != now.words:
            lines.append(f"{prd.rel(item.file)}:{item.line}: {item.id}, {progress.strip()} since {since[0][:7]} of {since[1]}; changed since: itself")
    return lines, len(flagged), len(progressed)
