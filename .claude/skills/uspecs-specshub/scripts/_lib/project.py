"""The specification of a software project: its files, its subsystems, its issues, its scope, and the checks of its rules."""

from __future__ import annotations

import os
import re
import subprocess
from dataclasses import dataclass, field
from functools import cache
from pathlib import Path

from .crash import Crashes
from .flows import MAX_LABEL_ITEMS, arrows, flowchart, foundations, label_items
from .format import FOUNDATION
from .issues import ISSUE_FILE, ISSUE_TITLE, RULE as ISSUE_RULE, read_head
from .md import Bullet, Doc, Section, first_paragraph, parse_bullets, parse_doc, prose

KEBAB: re.Pattern[str] = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
# The sections of a project, in their order, and those of a subsystem file
PROJECT_SECTIONS: list[str] = ["Scope", "Requires", "Commands", "Checks", "Components", "Subsystems", "Flows", "Issues", "Exposes", "Uses"]
SUBSYSTEM_SECTIONS: list[str] = ["Components", "Subsystems", "Flows"]
PROJECT_BULLETS: list[str] = ["root", "read_at", "stack", "owner", "part_owners", "docs", "project_spec_rule_sets", "code_rule_sets"]
# The commit that a project was read at, `read_at`, short or full, transitional, see drift.py
COMMIT: re.Pattern[str] = re.compile(r"[0-9a-f]{7,64}")
PROJECT_REQUIRED: frozenset[str] = frozenset({"root", "stack", "owner"})
# A line of components, subsystems, or uses: its name, linked or not, its paths in backticks, `(external)`, then what it is
ENTRY: re.Pattern[str] = re.compile(r"(?P<head>\[[^\]]+\]\([^)\s]+\)|[^,:`\[\]]+?)(?P<paths>(?:, `[^`]+`)*)(?P<external> \(external\))?: (?P<what>.+)")
LINK: re.Pattern[str] = re.compile(r"\[([^\]]+)\]\(([^)\s]+)\)")
FIELD: re.Pattern[str] = re.compile(r"([a-z_]+): ?(.*)")
GLOB_CHARS: re.Pattern[str] = re.compile(r"[*?\[]")
# A node of a flowchart: its ID, then its shape and label, then its class
# A line of `## Requires`: the tool, the command that `uspecs.py check-code` looks for, then what it is for
TOOL: re.Pattern[str] = re.compile(r"(?P<name>[^,:`]+?)(?:, `(?P<command>[^`\s]+)`)?: (?P<what>.+)")
# A line of `## Checks`: the command, what it covers, then its config file and the patterns of the files that trigger it
CHECK: re.Pattern[str] = re.compile(r"`(?P<command>[^`]+)`: (?P<what>.+?)(?:; config `(?P<config>[^`]+)`)?(?:; on (?P<on>`[^`]+`(?:, `[^`]+`)*))?")


class Reporter:
    """What collects the errors of the rules of the skill, the paths of their files from a root, and the notes."""

    def __init__(self, root: Path, crashes: Crashes | None = None) -> None:
        self.root: Path = root
        self.crashes: Crashes = crashes or Crashes()
        self.errors: list[tuple[str, int, str, str]] = []
        self.notes: list[str] = []

    def rel(self, path: Path) -> str:
        try:
            return path.resolve().relative_to(self.root.resolve()).as_posix()
        except ValueError:
            return path.as_posix()

    def error(self, path: Path, line: int, rule: str, message: str) -> None:
        """Report a violation of a rule of the skill, named by its ID, e.g. `ProjectSpecification-BR-1`."""
        self.errors.append((self.rel(path), line, rule, message))


@dataclass
class Entry:
    """A line of `## Components`, `## Subsystems`, or `## Uses`: a name, linked or not, its paths, and what it is."""

    name: str
    link: str | None
    paths: list[str]
    external: bool
    what: str
    line: int


@dataclass
class Part:
    """A file of a project: the project itself, or a subsystem with a file of its own."""

    file: Path
    doc: Doc
    title: str
    description: str
    bullets: dict[str, Bullet]
    sections: dict[str, Section]
    components: list[Entry] = field(default_factory=lambda: [])
    subsystems: list[Entry] = field(default_factory=lambda: [])
    parent: Part | None = None


@dataclass
class Tool:
    """A line of `## Requires`: a tool, and the command that `uspecs.py check-code` finds on the PATH before it runs the checks, when one is named."""

    name: str
    command: str | None
    line: int


@dataclass
class Check:
    """A line of `## Checks`: a command run from the root, what it covers, its config file, and the patterns of the files that trigger it, none for any."""

    command: str
    what: str
    config: str | None
    on: Scope | None
    line: int

    def triggered(self, changed: list[str]) -> bool:
        """Whether a file changed, by its path from the root of the project, triggers the check."""
        return bool(changed) and (self.on is None or any(self.on.holds(rel) for rel in changed))


@dataclass
class Issue:
    """A file of `issues/`, `I-<n>.md`, with the fields of its alert, and its ID, empty when its title has none."""

    file: Path
    doc: Doc
    bullets: dict[str, Bullet]
    id: str = ""


def backticked(text: str) -> list[str]:
    return re.findall(r"`([^`]+)`", text)


def pattern_regex(pattern: str) -> tuple[re.Pattern[str], bool]:
    """A pattern in the syntax of `.gitignore`, without its `!`, as a regex over paths relative to the root, and whether it matches folders only."""
    folder_only: bool = pattern.endswith("/")
    body: str = pattern.rstrip("/")
    anchored: bool = body.startswith("/") or "/" in body
    body = body.lstrip("/")
    out: str = ""
    index: int = 0
    while index < len(body):
        if body.startswith("**/", index):
            out += "(?:.*/)?"
            index += 3
        elif body.startswith("**", index):
            out += ".*"
            index += 2
        elif body[index] == "*":
            out += "[^/]*"
            index += 1
        elif body[index] == "?":
            out += "[^/]"
            index += 1
        else:
            out += re.escape(body[index])
            index += 1
    return re.compile(("" if anchored else "(?:.*/)?") + out), folder_only


@dataclass
class Scope:
    """The patterns of `## Scope`: a pattern selects, `!` leaves out, the last that matches decides; with no pattern that selects, the whole root, less those left out."""

    patterns: list[tuple[bool, re.Pattern[str], bool]]

    @staticmethod
    def parse(lines: list[str]) -> Scope:
        patterns: list[tuple[bool, re.Pattern[str], bool]] = []
        for raw in lines:
            text: str = raw.strip()
            if not text or text.startswith("#"):
                continue
            negated: bool = text.startswith("!")
            regex, folder_only = pattern_regex(text[1:] if negated else text)
            patterns.append((negated, regex, folder_only))
        return Scope(patterns)

    def holds(self, rel: str, is_dir: bool = False) -> bool:
        """Whether a path relative to the root, a file or a folder, is in the scope."""
        rel = rel.strip("/")
        if not rel:
            return True
        parts: list[str] = rel.split("/")
        prefixes: list[tuple[str, bool]] = [("/".join(parts[: count + 1]), count + 1 < len(parts) or is_dir) for count in range(len(parts))]
        inside: bool = not any(not negated for negated, _, _ in self.patterns)
        for negated, regex, folder_only in self.patterns:
            if any(regex.fullmatch(prefix) and (folder or not folder_only) for prefix, folder in prefixes):
                inside = not negated
        return inside


def is_listed_file(folder: Path, name: str, listing: dict[str, dict[str, bool]]) -> bool:
    """Whether a file that git lists under a folder is a file there, by the listing of its folder, read once for all its files, `listing`,
    not a system call of its own; by `is_file` when its folder does not list it, e.g. as git and the disk spell it in another case. A file
    deleted, a submodule, and a link to a folder are no files."""
    parent, _, leaf = name.rpartition("/")
    if parent not in listing:
        entries: dict[str, bool] = {}
        try:
            with os.scandir(folder / parent) as found:
                for entry in found:
                    try:
                        entries[entry.name] = entry.is_file()
                    except OSError:
                        entries[entry.name] = False
        except OSError:
            pass
        listing[parent] = entries
    known: bool | None = listing[parent].get(leaf)
    return known if known is not None else (folder / name).is_file()


def list_files(folder: Path) -> list[str]:
    """The files under a folder, relative to it, as git lists them, tracked or not, but ignored; by a walk when it is in no repository; listed
    once for each folder, as two projects may have one root, e.g. a project and its docs."""
    return list(listed_files(folder.resolve()))


@cache
def listed_files(folder: Path) -> tuple[str, ...]:
    """The files under a folder, resolved, as `list_files` gives them."""
    return tuple(git_files(folder))


def git_files(folder: Path) -> list[str]:
    """The files under a folder, as git lists them, or by a walk."""
    listing: dict[str, dict[str, bool]] = {}
    try:
        result: subprocess.CompletedProcess[bytes] = subprocess.run(
            ["git", "-C", str(folder), "ls-files", "--cached", "--others", "--exclude-standard", "-z"], capture_output=True, check=True
        )
        names: set[str] = {name for name in result.stdout.decode("utf-8", "surrogateescape").split("\0") if name}
        return sorted(name for name in names if is_listed_file(folder, name, listing))
    except (OSError, subprocess.CalledProcessError):
        found: list[str] = []
        for current, dirs, files in os.walk(folder):
            dirs[:] = [name for name in dirs if not name.startswith(".")]
            found += [(Path(current) / name).relative_to(folder).as_posix() for name in files]
        return sorted(found)


class Project:
    """The specification of a software project, `<ID>/<ID>.md` with `subsystems/` and `issues/`, loaded from its folder."""

    def __init__(self, folder: Path, workspace_root: Path, report: Reporter) -> None:
        self.folder: Path = folder
        self.id: str = folder.name
        self.file: Path = folder / f"{folder.name}.md"
        self.workspace_root: Path = workspace_root
        self.report: Reporter = report
        self.parts: list[Part] = []
        self.issues: list[Issue] = []
        self.uses: list[Entry] = []
        self.exposes: list[str] = []
        self.tools: list[Tool] = []
        self.checks: list[Check] = []
        self.root_rel: str | None = None
        self.root_line: int = 1
        self.read_at: str | None = None
        self.scope: Scope = Scope([])
        self.files: list[str] | None = None
        self.scoped: list[Path] | None = None

    @property
    def main(self) -> Part:
        return self.parts[0]

    @property
    def root(self) -> Path | None:
        return None if self.root_rel is None else self.workspace_root / self.root_rel

    def error(self, path: Path, line: int, rule: str, message: str) -> None:
        self.report.error(path, line, rule, message)

    # --- loading

    def read_part(self, file: Path, sections: list[str], bullets: list[str], required: frozenset[str]) -> Part:
        doc: Doc = parse_doc(file)
        title_section: Section | None = doc.sections[0] if doc.sections and doc.sections[0].level == 1 else None
        if title_section is None:
            self.error(file, 1, "ProjectSpecification-BR-1", "a file of a project starts with its title, `# <name>`")
            return Part(file, doc, "", "", {}, {})
        description, index = first_paragraph(doc, title_section.start, title_section.end)
        if not description:
            self.error(file, title_section.line, "ProjectSpecification-BR-1", "its description follows its title: what it is for, or what it does, in a sentence or two")
        while index < title_section.end and not doc.lines[index].strip():
            index += 1
        found: dict[str, Bullet] = {}
        if index < title_section.end and doc.lines[index].startswith("- "):
            listed, _ = parse_bullets(doc.lines, index, title_section.end)
            for bullet in listed:
                match = FIELD.fullmatch(bullet.text)
                if match is None or match.group(1) not in bullets:
                    self.error(file, bullet.line, "ProjectSpecification-BR-1", f"a bullet of its head is one of {', '.join(bullets)}: {bullet.text}")
                    continue
                if match.group(1) in found:
                    self.error(file, bullet.line, "ProjectSpecification-BR-1", f"`{match.group(1)}` twice")
                found[match.group(1)] = bullet
        for name in [name for name in bullets if name in required and name not in found]:
            self.error(file, title_section.line, "ProjectSpecification-BR-1", f"no `- {name}:`")
        titles: dict[str, Section] = {}
        last: int = -1
        for section in doc.sections[1:]:
            if section.level != 2:
                continue
            if section.title not in sections:
                self.error(file, section.line, "ProjectSpecification-BR-1", f"`## {section.title}` is no section of it; its sections: {', '.join(sections)}")
                continue
            position: int = sections.index(section.title)
            if position <= last:
                self.error(file, section.line, "ProjectSpecification-BR-1", f"`## {section.title}` is out of the order {', '.join(sections)}")
            last = max(last, position)
            titles[section.title] = section
        part = Part(file, doc, title_section.title, description, found, titles)
        part.components = self.entries(part, "Components", True)
        part.subsystems = self.entries(part, "Subsystems", True)
        return part

    def entries(self, part: Part, title: str, with_paths: bool) -> list[Entry]:
        """The lines of a section of components, subsystems, or uses."""
        section: Section | None = part.sections.get(title)
        if section is None:
            return []
        result: list[Entry] = []
        for index, line in prose(part.doc.lines[section.start : section.end]):
            if not line.startswith("- "):
                continue
            number: int = section.start + index + 1
            match = ENTRY.fullmatch(line[2:].strip())
            paths: list[str] = backticked(match.group("paths")) if match else []
            if match is None or (with_paths and not paths) or (not with_paths and paths):
                form: str = "``- Name, `path`: what it does``" if with_paths else "`- [project](../project/project.md): what it uses`, or `- Name (external): what it uses`"
                self.error(part.file, number, "ProjectSpecification-BR-1", f"a line of `## {title}` is {form}: {line}")
                continue
            head: str = match.group("head").strip()
            link = LINK.fullmatch(head)
            result.append(Entry(link.group(1) if link else head, link.group(2) if link else None, paths, bool(match.group("external")), match.group("what"), number))
        return result

    def load(self) -> None:
        main: Part = self.read_part(self.file, PROJECT_SECTIONS, PROJECT_BULLETS, PROJECT_REQUIRED)
        self.parts.append(main)
        if "Components" not in main.sections and main.title:
            self.error(self.file, 1, "ProjectSpecification-BR-1", "no `## Components`, the components of its root")
        if root := main.bullets.get("root"):
            self.root_line = root.line
            field_match = FIELD.fullmatch(root.text)
            value: str = field_match.group(2) if field_match else ""
            paths: list[str] = backticked(value)
            if len(paths) != 1 or not paths[0].endswith("/") or paths[0].startswith(("/", "../")) or ".." in paths[0].split("/"):
                self.error(self.file, root.line, "ProjectSpecification-BR-1", f"`root` is a folder, a path from the root of the hub in backticks, ending in `/`: {value}")
            else:
                self.root_rel = paths[0]
        if read_at := main.bullets.get("read_at"):
            read_match = FIELD.fullmatch(read_at.text)
            commit: str = read_match.group(2).strip() if read_match else ""
            if COMMIT.fullmatch(commit):
                self.read_at = commit
            else:
                self.error(self.file, read_at.line, "ProjectSpecification-BR-1", f"`read_at` is the commit of its repository that it was read at, 7 to 64 lowercase hex digits, unquoted: {commit}")
        if scope := main.sections.get("Scope"):
            lines: list[str] = main.doc.lines[scope.start : scope.end]
            fenced: list[str] = []
            inside: bool = False
            for line in lines:
                if line.lstrip().startswith("```"):
                    inside = not inside
                elif inside:
                    fenced.append(line)
            self.scope = Scope.parse(fenced)
        self.uses = self.entries(main, "Uses", False)
        self.tools = self.read_tools(main)
        self.checks = self.read_checks(main)
        if exposes := main.sections.get("Exposes"):
            self.exposes = [line[2:] for _, line in prose(main.doc.lines[exposes.start : exposes.end]) if line.startswith("- ")]
        # The subsystems with a file of their own, from the root down
        queue: list[Part] = [main]
        seen: set[Path] = {self.file.resolve()}
        while queue:
            part: Part = queue.pop(0)
            for entry in part.subsystems:
                if entry.link is None:
                    continue
                target: Path = (part.file.parent / entry.link.split("#")[0]).resolve()
                if target in seen or not target.is_file() or target.parent != (self.folder / "subsystems").resolve():
                    continue
                seen.add(target)
                child: Part = self.read_part(target, SUBSYSTEM_SECTIONS, ["path"], frozenset({"path"}))
                child.parent = part
                self.parts.append(child)
                queue.append(child)
        if issues_section := main.sections.get("Issues"):
            for index, line in prose(main.doc.lines[issues_section.start : issues_section.end]):
                if not line.startswith("- "):
                    continue
                link = LINK.match(line[2:])
                target = (self.folder / link.group(2)).resolve() if link else self.folder
                if link is None or target.parent != (self.folder / "issues").resolve():
                    self.error(self.file, issues_section.start + index + 1, "ProjectSpecification-BR-1", f"a line of `## Issues` starts with the title of an issue, linked to its file in `issues/`: {line}")
                elif target.is_file():
                    self.issues.append(self.read_issue(target))

    def bullet_lines(self, part: Part, title: str) -> list[tuple[int, str]]:
        """The bullets of a section of the main file, with their lines."""
        section: Section | None = part.sections.get(title)
        if section is None:
            return []
        return [(section.start + index + 1, line[2:].strip()) for index, line in prose(part.doc.lines[section.start : section.end]) if line.startswith("- ")]

    def read_tools(self, part: Part) -> list[Tool]:
        tools: list[Tool] = []
        for number, text in self.bullet_lines(part, "Requires"):
            match = TOOL.fullmatch(text)
            if match is None:
                self.error(part.file, number, "ProjectSpecification-BR-1", f"a line of `## Requires` is ``- Tool: what it is for, where its version is pinned``, or ``- Tool, `command`: ...`` for a tool that its checks run: {text}")
                continue
            tools.append(Tool(match.group("name").strip(), match.group("command"), number))
        return tools

    def read_checks(self, part: Part) -> list[Check]:
        checks: list[Check] = []
        for number, text in self.bullet_lines(part, "Checks"):
            match = CHECK.fullmatch(text)
            if match is None:
                self.error(part.file, number, "ProjectSpecification-BR-1", f"a line of `## Checks` is ``- `command`: what it covers``, then optionally ``; config `file` `` and ``; on `pattern`, ...``: {text}")
                continue
            on: Scope | None = Scope.parse(backticked(match.group("on"))) if match.group("on") else None
            checks.append(Check(match.group("command"), match.group("what"), match.group("config"), on, number))
        return checks

    def read_issue(self, file: Path) -> Issue:
        doc: Doc = parse_doc(file)
        title: Section | None = doc.sections[0] if doc.sections and doc.sections[0].level == 1 else None
        if title is None:
            self.error(file, 1, "ProjectSpecification-BR-1", "an issue starts with its title, `# I-<n>: <what is wrong>`")
            return Issue(file, doc, {})
        heading: re.Match[str] | None = ISSUE_TITLE.fullmatch(doc.lines[title.line - 1].strip())
        issue_id: str = heading.group(1) if heading is not None else ""
        if heading is None:
            self.error(file, title.line, ISSUE_RULE, "an issue is titled by its ID and what is wrong, `# I-<n>: <what is wrong>`, its ID reserved by `uspecs.py reserve <project> I`")
        elif file.name != f"{issue_id}.md":
            self.error(file, title.line, ISSUE_RULE, f"the file of an issue is named by its ID, `{issue_id}.md`")
        head = read_head(doc.lines, title.start, title.end)
        for line, message in head.faults:
            self.error(file, line, ISSUE_RULE, message)
        if head.alert is not None:
            for index, line in prose(doc.lines):
                if "// TODO" in line:
                    self.error(file, index + 1, ISSUE_RULE, "an issue has no `// TODO`: what would fix it is its field `fix`")
        return Issue(file, doc, head.fields, issue_id)

    # --- checks

    def check(self, projects: dict[Path, Project]) -> None:
        for check in (self.check_files, self.check_links, self.check_subsystem_files, self.check_names, self.check_flows):
            with self.report.crashes.at(self.file):
                check()
        with self.report.crashes.at(self.file):
            self.check_uses(projects)

    def check_files(self) -> None:
        """Its file is `<ID>/<ID>.md` in kebab-case, titled by its ID, and every file of its folder is linked: a subsystem by its parent, an issue by `## Issues`."""
        if not KEBAB.fullmatch(self.id):
            self.error(self.file, 1, "ProjectSpecification-BR-1", f"the ID of a project is in kebab-case, e.g. `order-backend`: {self.id}")
        if self.main.title and self.main.title != self.id:
            self.error(self.file, 1, "ProjectSpecification-BR-1", f"its title is its ID, `# {self.id}`, the name of its folder and of its file")
        linked: set[Path] = {part.file.resolve() for part in self.parts} | {issue.file.resolve() for issue in self.issues}
        for path in sorted(self.folder.iterdir()):
            if path.name.startswith("."):
                continue
            if path.is_dir() and path.name in ("spec-rules", "code-rules"):
                continue
            if path.is_dir() and path.name in ("subsystems", "issues"):
                for inner in sorted(path.iterdir()):
                    if path.name == "issues" and not ISSUE_FILE.fullmatch(inner.name):
                        self.error(inner, 1, "ProjectSpecification-BR-1", "`issues/` holds files `I-<n>.md`, an issue each, by its ID")
                    elif path.name == "subsystems" and (inner.suffix != ".md" or not KEBAB.fullmatch(inner.stem)):
                        self.error(inner, 1, "ProjectSpecification-BR-1", f"`{path.name}/` holds files `<ID>.md`, the ID in kebab-case")
                    elif inner.resolve() not in linked:
                        whose: str = "the `## Subsystems` of its parent" if path.name == "subsystems" else "`## Issues` of the project"
                        self.error(inner, 1, "ProjectSpecification-BR-1", f"no line of {whose} links it")
            elif path.resolve() != self.file.resolve():
                self.error(path, 1, "ProjectSpecification-BR-1", f"the folder of a project holds `{self.id}.md`, `subsystems/`, `issues/`, and its own rules, `spec-rules/` and `code-rules/`, alone")

    def check_subsystem_files(self) -> None:
        """Every subsystem is a file of `subsystems/`, with its components and its flows, and the line of its parent links it."""
        folder: Path = (self.folder / "subsystems").resolve()
        for part in self.parts:
            for entry in part.subsystems:
                target: Path | None = (part.file.parent / entry.link.split("#")[0]).resolve() if entry.link else None
                if target is None or target.parent != folder:
                    self.error(part.file, entry.line, "Subsystem-BR-9", f"the subsystem {entry.name} is a file of `subsystems/`, with its components and its flows, linked by this line; or a component, in `## Components`, when it has no parts of its own")
        for part in self.parts[1:]:
            count: int = len(part.components) + len(part.subsystems)
            if count < 2:
                title: Section | None = part.doc.sections[0] if part.doc.sections else None
                self.error(part.file, title.line if title else 1, "Subsystem-BR-9", f"a subsystem has two parts at least, in `## Components` and `## Subsystems`, and it has {count}; with one part or none it is a component of its parent")

    def check_names(self) -> None:
        """The name of a component or a subsystem is unique in the project, case aside, in whatever files they are, and that of a subsystem is the title of its file."""
        files: dict[Path, Part] = {part.file.resolve(): part for part in self.parts[1:]}
        seen: dict[str, tuple[Part, Entry]] = {}
        for part in self.parts:
            for entry in sorted(part.components + part.subsystems, key=lambda entry: entry.line):
                file: Path | None = self.file_of(part, entry)
                own: Part | None = files.get(file) if file else None
                if own is not None and own.title and own.title != entry.name:
                    self.error(own.file, own.doc.sections[0].line, "Subsystem-BR-10", f"its title is its name on the line of its parent, {entry.name}: {own.title}")
                first: tuple[Part, Entry] | None = seen.get(entry.name.casefold())
                if first is None:
                    seen[entry.name.casefold()] = (part, entry)
                    continue
                where: str = f"{self.report.rel(first[0].file)}:{first[1].line}"
                if file is not None and file == self.file_of(*first):
                    self.error(part.file, entry.line, "Subsystem-BR-10", f"the subsystem {entry.name} is listed twice, first in {where}: remove one of the lines")
                else:
                    self.error(part.file, entry.line, "Subsystem-BR-10", f"{entry.name} names another part of the project too, {where}: name each by what it does; their folders stay as they are")

    @staticmethod
    def file_of(part: Part, entry: Entry) -> Path | None:
        """The file that the line of a part links, a subsystem."""
        return (part.file.parent / entry.link.split("#")[0]).resolve() if entry.link else None

    def check_links(self) -> None:
        docs: list[Doc] = [part.doc for part in self.parts] + [issue.doc for issue in self.issues]
        for doc in docs:
            for target, line in doc.links:
                if re.match(r"[a-z]+:", target) or target.startswith("#"):
                    continue
                if not (doc.path.parent / target.split("#")[0]).exists():
                    self.error(doc.path, line, "ProjectSpecification-BR-1", f"{target} names no file")

    def check_flows(self) -> None:
        """A file with two parts or more has flows; the nodes of each diagram are defined above it, each has an edge, and the labels of its edges name three items at most."""
        uses: set[str] = {entry.name for entry in self.uses}
        for part in self.parts:
            section: Section | None = part.sections.get("Flows")
            if section is None:
                count: int = len(part.components) + len(part.subsystems)
                if count >= 2:
                    title: Section | None = part.doc.sections[0] if part.doc.sections else None
                    self.error(part.file, title.line if title else 1, "Subsystem-BR-4", f"it has {count} parts, components and subsystems, and no `## Flows`: its principle, then a `flowchart TD` of how they interact")
                continue
            own: set[str] = {entry.name for entry in part.components + part.subsystems}
            # The parts of each subsystem above it, up to the file of the project, which a flow that crosses its border reaches
            parent: set[str] = set()
            above: Part | None = part.parent
            while above is not None:
                parent |= {entry.name for entry in above.components + above.subsystems}
                above = above.parent
            # `## Flows` with its subsections, a `### <Part>` per foundation part, up to the next `##`
            end: int = next((other.line - 1 for other in part.doc.sections if other.line > section.line and other.level <= 2), len(part.doc.lines))
            subsections: list[Section] = [other for other in part.doc.sections if section.line < other.line <= end and other.level == 3]
            nodes, labels, linked = flowchart(part.doc.lines, section.start, end)
            for line_no, label in labels:
                if label_items(label) > MAX_LABEL_ITEMS:
                    self.error(part.file, line_no, "Subsystem-BR-2", f"a label of an edge names {MAX_LABEL_ITEMS} items at most, then `...`: {label}")
            named: set[str] = set()
            for node_id, (label, shape, cls) in nodes.items():
                names: list[str] = [name.strip() for name in label.split(",")]
                named.update(names)
                if cls == "technology" or shape.startswith("(["):
                    continue
                unknown: list[str] = [name for name in names if name not in own | parent | uses]
                if unknown:
                    self.error(part.file, section.line, "Subsystem-BR-2", f"the node {node_id} names {', '.join(unknown)}, which is no component or subsystem of the file or of a subsystem above it, and no project or system of `## Uses`; or mark it `:::technology`, or draw an actor `([...])`")
            if nodes:
                for name in sorted(own - named):
                    self.error(part.file, section.line, "Subsystem-BR-2", f"{name} is a component or a subsystem of the file, and no node of its diagram")
                for node_id in sorted(set(nodes) - linked):
                    self.error(part.file, section.line, "Subsystem-BR-2", f"the node {node_id} has no edge: draw what it sends or receives, or remove it")
            self.check_foundations(part, section, subsections, nodes, arrows(part.doc.lines, section.start, end), own)

    def check_foundations(self, part: Part, section: Section, subsections: list[Section], nodes: dict[str, tuple[str, str, str | None]], drawn: list[tuple[int, str, str]], own: set[str]) -> None:
        """One arrow per direction between two nodes, Subsystem-BR-2; each foundation part, Subsystem-BR-8, with a diagram of its own,
        `### <name>`, which holds its arrows, and every arrow of a subsection one of its part."""
        seen: dict[tuple[str, str], int] = {}
        for line_no, sender, receiver in drawn:
            if (sender, receiver) in seen:
                self.error(part.file, line_no, "Subsystem-BR-2", f"a second arrow from {sender} to {receiver}, after line {seen[(sender, receiver)]}: one arrow per direction, its label what is sent")
            else:
                seen[(sender, receiver)] = line_no
        parts: set[str] = {node_id for node_id, (label, _, _) in nodes.items() if all(name.strip() in own for name in label.split(","))}
        found: dict[str, set[str]] = foundations(drawn, parts)

        def under(line_no: int) -> Section | None:
            return next((sub for sub in reversed(subsections) if sub.line < line_no), None)

        for node_id, with_ in sorted(found.items()):
            name: str = nodes[node_id][0]
            own_section: Section | None = next((sub for sub in subsections if sub.title == name), None)
            if own_section is None:
                self.error(part.file, section.line, "Subsystem-BR-8", f"{name} has arrows with {len(with_)} of the {len(parts) - 1} other parts, more than {FOUNDATION} and a third of them: a foundation part, its arrows in a diagram of its own, `### {name}` under `## Flows`")
                continue
            for line_no, sender, receiver in drawn:
                if node_id in (sender, receiver) and (where := under(line_no)) is not own_section and not (where is not None and nodes.get(sender if receiver == node_id else receiver, ("",))[0] == where.title):
                    self.error(part.file, line_no, "Subsystem-BR-8", f"the arrow {sender} to {receiver} is of the foundation part {name}: in its diagram, `### {name}`, alone")
        for sub in subsections:
            node_id_of: str | None = next((node_id for node_id in found if nodes[node_id][0] == sub.title), None)
            if node_id_of is None:
                self.error(part.file, sub.line, "Subsystem-BR-8", f"`### {sub.title}` is no foundation part: only a part with arrows to more than {FOUNDATION} other parts, and to more than a third of them, has a diagram of its own")
                continue
            for line_no, sender, receiver in drawn:
                if under(line_no) is sub and node_id_of not in (sender, receiver):
                    self.error(part.file, line_no, "Subsystem-BR-8", f"the arrow {sender} to {receiver} is not of {sub.title}: in the main diagram")

    def check_uses(self, projects: dict[Path, Project]) -> None:
        """Each linked use is a project of the hub; an unlinked one is marked `(external)`."""
        for entry in self.uses:
            if entry.link is None:
                if not entry.external:
                    self.error(self.file, entry.line, "ProjectSpecification-BR-4", f"{entry.name} is no project of the hub: link it, or mark it `(external)`")
                continue
            target: Path = (self.file.parent / entry.link.split("#")[0]).resolve()
            if target not in projects:
                self.error(self.file, entry.line, "ProjectSpecification-BR-4", f"{entry.link} names no project of the hub")

    def code_paths(self) -> list[tuple[Path, int, str]]:
        """The paths that its files give, from its root: of components, of subsystems, and of issues, with where each is written."""
        found: list[tuple[Path, int, str]] = []
        for part in self.parts:
            for entry in part.components + part.subsystems:
                found += [(part.file, entry.line, path) for path in entry.paths]
            if bullet := part.bullets.get("path"):
                found += [(part.file, bullet.line, path) for path in backticked(bullet.text)]
        found += [(self.file, check.line, check.config) for check in self.checks if check.config]
        for issue in self.issues:
            if bullet := issue.bullets.get("path"):
                found += [(issue.file, bullet.line, path) for path in backticked(bullet.text)]
        return found

    def check_paths(self) -> None:
        """Each path exists and is in its scope; when its code is there."""
        root: Path | None = self.root
        if root is None or not root.is_dir():
            return
        for file, line, path in self.code_paths():
            rel: str = path.strip("/")
            if GLOB_CHARS.search(rel):
                exists: bool = any(True for _ in root.glob(rel))
            else:
                exists = (root / rel).exists()
            if not exists:
                self.error(file, line, "ProjectSpecification-BR-3", f"`{path}` names nothing under the root of {self.id}, `{self.root_rel}`")
            elif not GLOB_CHARS.search(rel) and not self.scope.holds(rel, (root / rel).is_dir()):
                self.error(file, line, "ProjectSpecification-BR-3", f"`{path}` is out of the scope of {self.id}")

    def check_coverage(self) -> None:
        """Every file of the scope in a folder is in a component or a subsystem, by a path that names it, its folder, or a pattern; the
        files right at the root are the project's own; each gap named once, by the highest folder that no component covers any of."""
        root: Path | None = self.root
        if root is None or not root.is_dir():
            return
        self.scoped_files()
        files: list[str] = [rel for rel in self.files or [] if "/" in rel]
        # A leading `/` anchors a pattern at the root, as in the scope; a plain path is from the root either way
        paths: list[str] = [path.strip().removeprefix("./").rstrip("/") for part in self.parts for entry in part.components + part.subsystems for path in entry.paths]
        patterns: list[re.Pattern[str]] = [pattern_regex(path)[0] for path in paths if GLOB_CHARS.search(path)]
        plain: list[str] = [path.lstrip("/") for path in paths if path.lstrip("/") and not GLOB_CHARS.search(path)]

        def covered(rel: str) -> bool:
            folders: list[str] = ["/".join(rel.split("/")[: count + 1]) for count in range(rel.count("/") + 1)]
            return any(rel == path or rel.startswith(path + "/") for path in plain) or any(pattern.fullmatch(prefix) for pattern in patterns for prefix in folders)

        gaps: list[str] = [rel for rel in files if not covered(rel)]
        if not gaps:
            return
        open_: set[str] = set(gaps)
        named: list[str] = []
        for rel in gaps:
            pieces: list[str] = rel.split("/")
            # The highest folder over it of which no file is covered, or the file itself
            name: str = rel
            for count in range(1, len(pieces)):
                folder: str = "/".join(pieces[:count]) + "/"
                if all(other in open_ for other in files if other.startswith(folder)):
                    name = folder
                    break
            if name not in named:
                named.append(name)
        section: Section | None = self.main.sections.get("Components")
        line: int = section.line if section else 1
        for name in named:
            self.error(self.file, line, "ProjectSpecification-BR-6", f"`{name}`, in the scope of {self.id}, is in no component or subsystem: a component for it, a path added to one, or `!{name}` in the scope when it is no part of the project")

    def scoped_files(self) -> list[Path]:
        """The files of its code in its scope, absolute, its root resolved once and each file joined to it, not resolved one by one; worked out
        once; none when the code is not there."""
        root: Path | None = self.root
        if root is None or not root.is_dir():
            return []
        if self.scoped is None:
            if self.files is None:
                self.files = [rel for rel in list_files(root) if self.scope.holds(rel)]
            base: Path = root.resolve()
            self.scoped = [base / rel for rel in self.files]
        return self.scoped
