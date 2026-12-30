"""The owners of a project: its `owner`, the `part_owners` of some of its components and subsystems, the links of both, whose definitions the
checker writes, and the checks of their rules, ProjectSpecification-BR-8 to BR-11."""

from __future__ import annotations

import os
import re
from dataclasses import dataclass, field
from pathlib import Path

from .format import FIX_COMMAND, LIBRARY_ORIGINS, LIBRARY_QUALIFIER, index_name
from .library import CODE_SPAN
from .md import LABEL, Bullet, Doc, item_head, parse_doc, prose
from .project import FIELD, Project
from .questions import is_linked, questions_in, source_faults

# A link to an origin of the Library, alone, as an owner is written
OWNER_LINK: re.Pattern[str] = re.compile(rf"\[{LIBRARY_QUALIFIER}/([^\]/]+)\]")
# The links of `parts`, separated by commas
PARTS: re.Pattern[str] = re.compile(r"\[[^\]\[`]+\](?:, \[[^\]\[`]+\])*")
# A mark of an open question, with who answers it, if it says
MARK: re.Pattern[str] = re.compile(r"// TODO(?:\(([^)]*)\))?")
OWNER_FIELDS: list[str] = ["responsibility", "parts"]


@dataclass
class PartOwner:
    """An owner of some parts of a project, a sub-bullet of `part_owners`: their link, what they answer for, and the links of their parts."""

    id: str
    line: int
    responsibility: str = ""
    parts: list[tuple[str, int]] = field(default_factory=lambda: [])


def stakeholders(library: Path | None) -> dict[str, Path]:
    """The Stakeholders of the Library, the files of its `origins/` with `- type: Stakeholder`, by their IDs."""
    found: dict[str, Path] = {}
    folder: Path | None = library / LIBRARY_ORIGINS if library is not None else None
    if folder is None or not folder.is_dir():
        return found
    for path in sorted(folder.rglob("*.md")):
        if path.name == index_name():
            continue
        doc: Doc = parse_doc(path)
        if doc.sections and any(bullet.text == "type: Stakeholder" for bullet in item_head(doc, doc.sections[0])[1]):
            found[path.stem] = path
    return found


def part_targets(project: Project) -> dict[str, list[str]]:
    """The parts of a project by the label that links each, with the targets it has from the file of the project: a part that the file of the
    project lists by its name, one that a subsystem lists by `<ID of the subsystem>/<name>`; a subsystem its file, a component the
    `## Components` that lists it, as a line has no anchor of its own. A label of two targets is of two parts."""
    found: dict[str, list[str]] = {}
    for part in project.parts:
        own: bool = part is project.main
        qualifier: str = "" if own else f"{part.file.stem}/"
        file: str = "" if own else relative(part.file, project.file)
        for entry in part.components:
            found.setdefault(qualifier + entry.name, []).append(f"{file}#components")
        for entry in part.subsystems:
            target: str = relative((part.file.parent / entry.link.split("#")[0]).resolve(), project.file) if entry.link else f"{file}#subsystems"
            found.setdefault(qualifier + entry.name, []).append(target)
    return found


def relative(target: Path, source: Path) -> str:
    return os.path.relpath(target.resolve(), source.parent.resolve()).replace(os.sep, "/")


class Owners:
    """The owners of a project, read from the bullets of its file."""

    def __init__(self, project: Project, people: dict[str, Path]) -> None:
        self.project: Project = project
        self.people: dict[str, Path] = people
        self.parts: dict[str, list[str]] = part_targets(project)
        self.owner: str | None = None
        self.part_owners: list[PartOwner] = []

    def error(self, path: Path, line: int, rule: str, message: str) -> None:
        self.project.error(path, line, rule, message)

    # --- reading, with the checks of the form

    def read(self) -> None:
        bullets: dict[str, Bullet] = self.project.main.bullets
        if owner := bullets.get("owner"):
            match = FIELD.fullmatch(owner.text)
            value: str = match.group(2).strip() if match else ""
            self.owner = self.person(value, owner.line, "ProjectSpecification-BR-8", "`owner` is one link to a Stakeholder of the Library, `- owner: [library/JaneDoe]`, and the owners of some parts are in `part_owners`")
            for child in owner.children:
                self.error(self.project.file, child.line, "ProjectSpecification-BR-8", f"`owner` has no bullets under it; the owners of some parts are in `part_owners`: {child.text}")
        if listed := bullets.get("part_owners"):
            self.read_part_owners(listed)

    def person(self, value: str, line: int, rule: str, form: str) -> str | None:
        """The ID of a Stakeholder of the Library from its link."""
        link = OWNER_LINK.fullmatch(value)
        if link is None:
            self.error(self.project.file, line, rule, f"{form}: {value or 'nothing'}")
            return None
        if link.group(1) not in self.people:
            self.error(self.project.file, line, rule, f"{value} is no Stakeholder of the Library, `{LIBRARY_ORIGINS}/{link.group(1)}.md` with `- type: Stakeholder`" + (f"; its Stakeholders: {', '.join(self.people)}" if self.people else ""))
            return None
        return link.group(1)

    def read_part_owners(self, listed: Bullet) -> None:
        rule: str = "ProjectSpecification-BR-10"
        if listed.text != "part_owners:" or not listed.children:
            self.error(self.project.file, listed.line, rule, "`part_owners` has a bullet per owner under it, `- [library/JohnRoe]`, and nothing on its line; with none, it is left out")
        for bullet in listed.children:
            person: str | None = self.person(bullet.text, bullet.line, rule, "an owner of `part_owners` is a link to a Stakeholder of the Library, `- [library/JohnRoe]`, its `responsibility` and its `parts` under it")
            entry = PartOwner(person or "", bullet.line)
            found: set[str] = set()
            for child in bullet.children:
                match = FIELD.fullmatch(child.text)
                name: str = match.group(1) if match else ""
                value: str = match.group(2).strip() if match else ""
                if name not in OWNER_FIELDS or name in found or child.children:
                    self.error(self.project.file, child.line, rule, f"an owner of `part_owners` has `responsibility` and `parts`, once each, on a line each: {child.text}")
                    continue
                found.add(name)
                if name == "responsibility":
                    entry.responsibility = value
                elif PARTS.fullmatch(value):
                    entry.parts = [(str(label), child.line) for label in LABEL.findall(value)]
                else:
                    self.error(self.project.file, child.line, rule, f"`parts` is links to components and subsystems, separated by commas, `[Payments], [payments/Bill]`: {value or 'nothing'}")
            if not entry.responsibility:
                self.error(self.project.file, bullet.line, rule, "an owner of `part_owners` has a `responsibility`, what they answer for, in words")
            if "parts" not in found:
                self.error(self.project.file, bullet.line, rule, "an owner of `part_owners` has `parts`, one at least")
            self.part_owners.append(entry)

    # --- checks

    def check(self) -> None:
        self.check_people()
        self.check_parts()
        self.check_marks()

    def check_people(self) -> None:
        """Each owner of `part_owners` once, and not the owner of the project."""
        seen: set[str] = set()
        for entry in self.part_owners:
            if entry.id and entry.id == self.owner:
                self.error(self.project.file, entry.line, "ProjectSpecification-BR-10", f"{entry.id} is the owner of the project, who answers for every part that `part_owners` does not name")
            elif entry.id and entry.id in seen:
                self.error(self.project.file, entry.line, "ProjectSpecification-BR-10", f"{entry.id} twice in `part_owners`; one bullet with all their parts")
            seen.add(entry.id)

    def check_parts(self) -> None:
        """Each link of `parts` a component or a subsystem of the project, with one owner; a part that none names is of the owner of the
        subsystem it is in, else of the owner of the project, so that each has one."""
        taken: dict[str, int] = {}
        for entry in self.part_owners:
            for label, line in entry.parts:
                targets: list[str] = self.parts.get(label, [])
                if not targets:
                    inside: list[str] = [other for other in self.parts if other.endswith(f"/{label}")]
                    self.error(self.project.file, line, "ProjectSpecification-BR-10", f"[{label}] is no component or subsystem of {self.project.id}, by its name in the file of the project, or `<subsystem>/<name>` in the file of a subsystem" + (f"; {', '.join(f'[{other}]' for other in inside)}" if inside else ""))
                elif len(targets) > 1:
                    self.error(self.project.file, line, "ProjectSpecification-BR-10", f"[{label}] names {len(targets)} parts of {self.project.id}; rename one")
                if label in taken:
                    self.error(self.project.file, line, "ProjectSpecification-BR-9", f"[{label}] has an owner already, at line {taken[label]}; a component or a subsystem has exactly one")
                taken.setdefault(label, line)

    def check_marks(self) -> None:
        """Each open question of the file of the project and of those of its subsystems names an owner of it, and has its kind and severity; the
        sources of a decision are links to files at a commit, to parts of the project, or to what its file defines; a `// TODO` of before 0.35 is an error; the owner of an issue, who fixes it, is a Stakeholder of the Library."""
        owners: set[str] = {entry.id for entry in self.part_owners if entry.id} | ({self.owner} if self.owner else set())
        written: Bullet | None = self.project.main.bullets.get("owner")
        for part in self.project.parts:
            for index, line in prose(part.doc.lines):
                if part is self.project.main and written is not None and index + 1 == written.line:
                    continue
                if MARK.search(CODE_SPAN.sub("…", line)):
                    self.error(part.file, index + 1, "BR-23", "since 0.35 an open question of a project is a GitHub alert, `> [!WARNING]`, then `> **Q-<n>**: question?` and its fields, `- owner: [library/<ID>]` first; `uspecs.py fix` migrates a `// TODO` of before")
            # The open questions of the project, since 0.35, name an owner of it, and have their kind and severity
            for question in questions_in(part.doc.lines, 1):
                if question.decided:
                    for fault in source_faults(question, lambda label: label in self.parts or label in part.doc.defs):
                        self.error(part.file, question.line, "BR-3", f"the decision {question.id} of the project {fault}")
                    continue
                link = OWNER_LINK.fullmatch(f"[{question.owner}]" if question.owner else "")
                if link is None or link.group(1) not in owners:
                    whom = ", ".join(f"[{LIBRARY_QUALIFIER}/{owner}]" for owner in sorted(owners)) or "none yet"
                    self.error(part.file, question.line, "ProjectSpecification-BR-11", f"an open question of a project names an owner of it, `- owner: [{LIBRARY_QUALIFIER}/<ID>]`, and {question.id} names {question.fields.get('owner') or 'nobody'}; its owners are {whom}")
                for name in ("kind", "severity"):
                    if not question.fields.get(name):
                        self.error(part.file, question.line, "BR-23", f"{question.id} of the project has no `{name}`")
                quotes: list[str] = question.entries("quote")
                if question.fields.get("kind") == "contradiction" and quotes and (len(quotes) != 2 or not all(is_linked(entry) for entry in quotes)):
                    self.error(part.file, question.line, "BR-23", f"{question.id} of the project, a contradiction, quotes its two statements, a sub-list, each after the link of its part, `[<component>]: \"…\"`")
        for issue in self.project.issues:
            owner: Bullet | None = issue.bullets.get("owner")
            if owner is None:
                continue
            named: str = owner.text.partition(":")[2].strip()
            link = OWNER_LINK.fullmatch(named)
            if link is None or link.group(1) not in self.people:
                self.error(issue.file, owner.line, "Issue-BR-1", f"the owner of an issue, who fixes it, is a Stakeholder of the Library by their link, `[{LIBRARY_QUALIFIER}/<ID>]`, and {named or 'nobody'} is none")

    # --- the link definitions

    def definitions(self, doc: Doc) -> dict[str, str]:
        """The definitions of the links of a file, in the order of the labels: an origin of the Library anywhere, a part in `parts`, and a label that
        the file defines itself as it has it."""
        in_parts: set[str] = {label for entry in self.part_owners for label, _ in entry.parts} if doc is self.project.main.doc else set()
        result: dict[str, str] = {}
        for label, _ in doc.labels:
            link = OWNER_LINK.fullmatch(f"[{label}]")
            if link is not None and link.group(1) in self.people:
                result[label] = relative(self.people[link.group(1)], doc.path)
            elif label in in_parts and label in self.parts:
                result[label] = self.parts[label][0]
            elif label in doc.defs:
                result[label] = doc.defs[label]
        return result

    def define(self, fix: bool) -> int:
        """Write the link definitions at the end of each file of the project, or report those not up to date (BR-10); the number of files written."""
        written: int = 0
        for doc in [part.doc for part in self.project.parts] + [issue.doc for issue in self.project.issues]:
            targets: dict[str, str] = self.definitions(doc)
            if list(targets.items()) == list(doc.defs.items()):
                continue
            if not fix:
                self.error(doc.path, len(doc.lines), "BR-10", f"the link definitions at the end are not up to date; run `{FIX_COMMAND}`")
                continue
            text: str = "\n".join(doc.lines).rstrip() + "\n"
            if targets:
                text += "\n" + "\n".join(f"[{label}]: {target}" for label, target in targets.items()) + "\n"
            doc.path.write_text(text, encoding="utf-8", newline="\n")
            doc.defs = targets
            written += 1
        return written


def check_owners(project: Project, people: dict[str, Path], fix: bool) -> int:
    """Read and check the owners of a project, and write the link definitions of its files; the number of files written."""
    owners = Owners(project, people)
    owners.read()
    owners.check()
    return owners.define(fix)
