"""The Library of a hub: its rule sets, which products and projects take by name, the own rule sets of a product or a
project, the rules that hold for a specification, and the checks of their form."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path

from .format import FIX_COMMAND, VAGUE_WHEN, index_name
from .hub_file import is_product
from .md import Doc, Section, first_paragraph, parse_bullets, parse_doc, table
from .project import KEBAB, Reporter

# The kinds of rule set: the folder of the Library that holds them, the prefix of their IDs, the title of their index, and the folder of
# the own rule set of a product or a project
KINDS: dict[str, tuple[str, str]] = {
    "product-spec-rules": ("PSR", "Product specification rule set"),
    "project-spec-rules": ("PJSR", "Project specification rule set"),
    "code-rules": ("CR", "Code rule set"),
}
OWN_FOLDERS: list[str] = ["spec-rules", "code-rules"]
# The name of the rule set of a kind of the Library that holds for every product or project of its kind, with nothing named (LibrarySpecification-BR-4)
DEFAULT: str = "default"
# The field of a product or a project that names the rule sets of a kind it takes
REFERENCE_FIELDS: dict[str, str] = {"product_spec_rule_sets": "product-spec-rules", "project_spec_rule_sets": "project-spec-rules", "code_rule_sets": "code-rules"}
# What the Library holds besides the kinds of rule set: the design systems that the channels name
LIBRARY_ENTRIES: frozenset[str] = frozenset({*KINDS, "design-systems", "origins"})
RULE_BULLETS: list[str] = ["status", "when", "violation", "fix"]
STATUSES: list[str] = ["proposed", "approved", "deferred", "rejected"]
RULES_SECTION: str = "Rules"
INDEX_HEADERS: list[str] = ["ID", "Name", "Status", "When", "File"]
HEADING: re.Pattern[str] = re.compile(r"([A-Z]+)-([1-9][0-9]*): (\S.*)")
BULLET_FIELD: re.Pattern[str] = re.compile(r"([a-z_]+): ?(.*)")
# A code span, whose text is quoted, not written, e.g. a `// TODO` that a rule about the marks shows
CODE_SPAN: re.Pattern[str] = re.compile(r"`[^`]*`")


@dataclass
class Rule:
    id: str
    name: str
    file: Path
    line: int
    lines: list[str]
    fields: dict[str, str] = field(default_factory=lambda: {})

    @property
    def status(self) -> str:
        return self.fields.get("status", "")

    @property
    def when(self) -> str:
        return self.fields.get("when", "")


@dataclass
class RuleSet:
    """A folder of rules of one kind: a rule set of the Library, named by its folder, or the own one of a product or a project, named by it."""

    kind: str
    name: str
    folder: Path
    own: bool
    rules: list[Rule] = field(default_factory=lambda: [])

    @property
    def prefix(self) -> str:
        return KINDS[self.kind][0]

    @property
    def title(self) -> str:
        return f"{KINDS[self.kind][1]}: {self.name}"

    def qualified(self, rule: Rule) -> str:
        return f"{self.name}/{rule.id}"


def own_kind(folder_name: str, of_product: bool) -> str | None:
    """The kind of the own rule set of a product or a project in a folder of that name, if any."""
    if folder_name == "spec-rules":
        return "product-spec-rules" if of_product else "project-spec-rules"
    if folder_name == "code-rules" and not of_product:
        return "code-rules"
    return None


def read_rule_set(folder: Path, kind: str, name: str, own: bool, report: Reporter) -> RuleSet:
    """A rule set from its folder: its index, `_index.md`, and a file per topic, each rule a `###` heading under its `## Rules`."""
    rule_set = RuleSet(kind, name, folder, own)
    index: Path = folder / index_name()
    if not index.is_file():
        report.error(folder, 1, "RuleSet-BR-1", f"a rule set has its index, `{index_name()}`, titled `# {rule_set.title}`")
    else:
        doc: Doc = parse_doc(index)
        if not doc.sections or doc.sections[0].level != 1 or doc.sections[0].title != rule_set.title:
            report.error(index, 1, "RuleSet-BR-1", f"the index of a rule set is titled `# {rule_set.title}`")
        elif not first_paragraph(doc, doc.sections[0].start, doc.sections[0].end)[0]:
            report.error(index, doc.sections[0].line, "RuleSet-BR-1", "its description follows its title: what the rules of the rule set are about")
    seen: dict[str, Rule] = {}
    for path in sorted(folder.iterdir()):
        if path.name == index_name() or path.name.startswith("."):
            continue
        if path.is_dir() or path.suffix != ".md" or not KEBAB.fullmatch(path.stem):
            report.error(path, 1, "RuleSet-BR-1", "a rule set holds its index and a file per topic, `<topic>.md` in kebab-case, alone")
            continue
        for rule in read_topic(path, rule_set, report):
            if rule.id in seen:
                report.error(path, rule.line, "AgentRule-BR-1", f"{rule.id} twice in the rule set {name}, at {report.rel(seen[rule.id].file)}:{seen[rule.id].line}; reserve its number by `uspecs.py reserve <rule set> {rule_set.prefix}`")
                continue
            seen[rule.id] = rule
            rule_set.rules.append(rule)
    rule_set.rules.sort(key=lambda rule: int(rule.id.rpartition("-")[2]))
    return rule_set


def read_topic(path: Path, rule_set: RuleSet, report: Reporter) -> list[Rule]:
    """The rules of a file of a rule set: after its title and what its topic is, `## Rules`, then a `### <PREFIX>-n: <statement>` each."""
    doc: Doc = parse_doc(path)
    if not doc.sections or doc.sections[0].level != 1 or not doc.sections[0].title:
        report.error(path, 1, "RuleSet-BR-1", "a file of a rule set starts with its title, `# <topic>`")
    rules: list[Rule] = []
    under_rules: bool = False
    for section in doc.sections[1:]:
        if section.level == 2:
            if section.title == RULES_SECTION and not under_rules:
                under_rules = True
            else:
                report.error(path, section.line, "RuleSet-BR-1", f"a file of a rule set has one `##` section, `## {RULES_SECTION}`, which holds its rules: {section.title}")
            continue
        if section.level != 3:
            continue
        if not under_rules:
            report.error(path, section.line, "RuleSet-BR-1", f"the rules of a file of a rule set are under `## {RULES_SECTION}`; run `{FIX_COMMAND}`: {section.title}")
        rule: Rule | None = read_rule(doc, section, rule_set, report)
        if rule is not None:
            rules.append(rule)
    if not rules:
        report.error(path, 1, "RuleSet-BR-1", f"a file of a rule set holds one rule at least, under `## {RULES_SECTION}`, `### {rule_set.prefix}-1: <statement>`")
    return rules


def read_rule(doc: Doc, section: Section, rule_set: RuleSet, report: Reporter) -> Rule | None:
    match = HEADING.fullmatch(section.title)
    if match is None or match.group(1) != rule_set.prefix:
        report.error(doc.path, section.line, "AgentRule-BR-1", f"a rule of {rule_set.title.lower()} is `### {rule_set.prefix}-<n>: <statement>`: {section.title}")
        return None
    end: int = section.end
    rule = Rule(f"{match.group(1)}-{match.group(2)}", match.group(3), doc.path, section.line, doc.lines[section.line - 1 : end])
    index: int = section.start
    bullets_at: int | None = None
    while index < end:
        if doc.lines[index].startswith("- ") and BULLET_FIELD.match(doc.lines[index][2:]):
            bullets_at = index
            break
        index += 1
    if bullets_at is None:
        report.error(doc.path, section.line, "AgentRule-BR-1", f"{rule.id} has its bullets {', '.join(RULE_BULLETS)}, in that order")
        return rule
    bullets, after = parse_bullets(doc.lines, bullets_at, end)
    order: list[str] = []
    for bullet in bullets:
        found = BULLET_FIELD.fullmatch(bullet.text)
        if found is None or found.group(1) not in RULE_BULLETS or found.group(1) in rule.fields:
            report.error(doc.path, bullet.line, "AgentRule-BR-1", f"a bullet of {rule.id} is one of {', '.join(RULE_BULLETS)}, each once: {bullet.text}")
            continue
        rule.fields[found.group(1)] = found.group(2).strip()
        order.append(found.group(1))
    missing: list[str] = [name for name in RULE_BULLETS if not rule.fields.get(name)]
    if missing:
        report.error(doc.path, section.line, "AgentRule-BR-1", f"{rule.id} has no {', '.join(missing)}")
    elif order != RULE_BULLETS:
        report.error(doc.path, section.line, "AgentRule-BR-1", f"the bullets of {rule.id} are {', '.join(RULE_BULLETS)}, in that order")
    if rule.status and rule.status not in STATUSES:
        report.error(doc.path, section.line, "AgentRule-BR-1", f"the status of {rule.id} is one of {', '.join(STATUSES)}: {rule.status}")
    if rule.when and rule.when.lower().rstrip(".") in VAGUE_WHEN:
        report.error(doc.path, section.line, "AgentRule-BR-2", f"the `when` of {rule.id} names the work that makes it matter, e.g. `adding a call of the backend`: {rule.when}")
    if any(line.strip() for line in doc.lines[after:end]):
        report.error(doc.path, section.line, "AgentRule-BR-1", f"{rule.id} ends with its bullets; its explanation goes before them")
    return rule


def approve_rules(rule_sets: list[RuleSet], within: Path | None, ids: frozenset[str] | None) -> tuple[int, dict[str, str]]:
    """Set `proposed` to `approved` in the status of every proposed rule of the rule sets, under a folder, or of the IDs, by its ID or its qualified
    ID, when given, but a rule with a `// TODO` mark, kept with why, as SpecificationItem-BR-12 says, a mark in a code span being a mention, as in
    a rule about the marks; a rule has no tracing, so none stays for a reference. Return how many, and the rules kept with why, by their qualified IDs."""
    kept: dict[str, str] = {}
    lines_of: dict[Path, list[int]] = {}
    for rule_set in rule_sets:
        for rule in rule_set.rules:
            if rule.status != "proposed":
                continue
            if within is not None and not (rule.file.resolve() == within.resolve() or rule.file.resolve().is_relative_to(within.resolve())):
                continue
            if ids is not None and rule.id not in ids and rule_set.qualified(rule) not in ids:
                continue
            if has_todo_mark(rule.lines):
                kept[rule_set.qualified(rule)] = "it has an open question"
                continue
            at: int | None = next((number for number, line in enumerate(rule.lines) if is_status_proposed(line)), None)
            if at is None:
                kept[rule_set.qualified(rule)] = "its `- status: proposed` bullet is not found as written"
                continue
            lines_of.setdefault(rule.file, []).append(rule.line + at)
    approved: int = 0
    for path, numbers in lines_of.items():
        lines: list[str] = path.read_text(encoding="utf-8").split("\n")
        for number in numbers:
            if is_status_proposed(lines[number - 1]):
                lines[number - 1] = re.sub(r"proposed\s*$", "approved", lines[number - 1])
                approved += 1
        path.write_text("\n".join(lines), encoding="utf-8", newline="\n")
    return approved, kept


def is_status_proposed(line: str) -> bool:
    """Whether a line is the bullet `- status: proposed` of a rule, as `read_rule` reads it, whatever its spaces."""
    found = BULLET_FIELD.fullmatch(line.strip()[2:]) if line.strip().startswith("- ") else None
    return found is not None and found.group(1) == "status" and found.group(2).strip() == "proposed"


# The alert of an open question, not of a decision, which keeps its rule from approval as a mark does
OPEN_ALERT: re.Pattern[str] = re.compile(r"> \[!(?:CAUTION|WARNING)\]\s*")


def has_todo_mark(lines: list[str]) -> bool:
    """Whether the lines hold a `// TODO` mark, outside a code span and outside a fenced block, where one is quoted, as a rule about the marks does."""
    fenced: bool = False
    for line in lines:
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced and ("// TODO" in CODE_SPAN.sub("", line) or OPEN_ALERT.fullmatch(line)):
            return True
    return False


def index_lines(rule_set: RuleSet) -> list[str]:
    """The table of `## Rules` of the index of a rule set, a row per rule."""
    rows: list[list[str]] = [[rule.id, rule.name, rule.status, rule.when, f"[{rule.file.name}]({rule.file.name})"] for rule in rule_set.rules]
    return table(INDEX_HEADERS, rows)


def write_index(rule_set: RuleSet) -> bool:
    """Write `## Rules` of the index of a rule set, the last section, from its rules; True when it changed."""
    index: Path = rule_set.folder / index_name()
    if not index.is_file():
        return False
    text: str = index.read_text(encoding="utf-8")
    lines: list[str] = text.splitlines()
    at: int = next((number for number, line in enumerate(lines) if line.strip() == f"## {RULES_SECTION}"), len(lines))
    head: list[str] = lines[:at]
    while head and not head[-1].strip():
        head.pop()
    new: str = "\n".join([*head, "", f"## {RULES_SECTION}", "", *index_lines(rule_set)]) + "\n"
    if new == text:
        return False
    index.write_text(new, encoding="utf-8", newline="\n")
    return True


def index_current(rule_set: RuleSet) -> bool:
    index: Path = rule_set.folder / index_name()
    if not index.is_file():
        return True
    lines: list[str] = index.read_text(encoding="utf-8").splitlines()
    at: int | None = next((number for number, line in enumerate(lines) if line.strip() == f"## {RULES_SECTION}"), None)
    if at is None:
        return False
    body: list[str] = [line for line in lines[at + 1 :] if line.strip()]
    return body == index_lines(rule_set)


class Library:
    """The Library of a hub, from its folder."""

    def __init__(self, folder: Path, report: Reporter) -> None:
        self.folder: Path = folder
        self.report: Reporter = report
        self.rule_sets: dict[tuple[str, str], RuleSet] = {}
        # The rule sets that did not load, by a crash; and whether one ended the load before it read them all
        self.unread: set[tuple[str, str]] = set()
        self.whole: bool = False

    def load(self) -> None:
        readme: Path = self.folder / index_name()
        if not readme.is_file():
            self.report.error(self.folder, 1, "LibrarySpecification-BR-1", f"the Library has its index, `{index_name()}`, titled `# Library`")
        else:
            doc: Doc = parse_doc(readme)
            if not doc.sections or doc.sections[0].level != 1 or doc.sections[0].title != "Library":
                self.report.error(readme, 1, "LibrarySpecification-BR-1", "the index of the Library is titled `# Library`")
            elif not first_paragraph(doc, doc.sections[0].start, doc.sections[0].end)[0]:
                self.report.error(readme, doc.sections[0].line, "LibrarySpecification-BR-1", "its description follows its title: what the products and the projects of the hub share")
        for path in sorted(self.folder.iterdir()):
            if path.name.startswith("."):
                continue
            if path.name != index_name() and (path.name not in LIBRARY_ENTRIES or not path.is_dir()):
                self.report.error(path, 1, "LibrarySpecification-BR-1", f"the Library holds `{index_name()}` and the folders {', '.join(f'`{name}/`' for name in sorted(LIBRARY_ENTRIES))} alone")
                continue
            if path.name not in KINDS:
                continue
            for inner in sorted(path.iterdir()):
                if not inner.is_dir() or not KEBAB.fullmatch(inner.name):
                    self.report.error(inner, 1, "LibrarySpecification-BR-1", f"`{path.name}/` holds a folder per rule set, named in kebab-case")
                    continue
                key: tuple[str, str] = (path.name, inner.name)
                self.unread.add(key)
                with self.report.crashes.at(inner / index_name()):
                    self.rule_sets[key] = read_rule_set(inner, path.name, inner.name, False, self.report)
                    self.unread.remove(key)
        self.whole = True

    def resolve(self, kind: str, name: str) -> RuleSet | None:
        """The rule set of the Library of a kind, by its name."""
        return self.rule_sets.get((kind, name))


@dataclass
class Taker:
    """A product or a project that takes rule sets of the Library, with its own rule sets."""

    name: str
    file: Path
    of_product: bool
    references: dict[str, list[tuple[str, int]]] = field(default_factory=lambda: {})
    own: list[RuleSet] = field(default_factory=lambda: [])
    taken: list[RuleSet] = field(default_factory=lambda: [])


def read_taker(name: str, file: Path, folder: Path, of_product: bool, report: Reporter) -> Taker:
    """The references to rule sets in the head of the file of a product or a project, and its own rule sets, in its folder."""
    taker = Taker(name, file, of_product)
    doc: Doc = parse_doc(file)
    for number, line in enumerate(doc.lines, start=1):
        match = re.fullmatch(r"- ([a-z_]+): (.+)", line)
        if match is None or match.group(1) not in REFERENCE_FIELDS:
            continue
        kind: str = REFERENCE_FIELDS[match.group(1)]
        if (kind == "product-spec-rules") != of_product:
            report.error(file, number, "LibrarySpecification-BR-2", f"`{match.group(1)}` is a field of a {'project' if of_product else 'product'}")
            continue
        names: list[str] = [name.strip() for name in match.group(2).split(",")]
        if not all(KEBAB.fullmatch(name) for name in names):
            report.error(file, number, "LibrarySpecification-BR-2", f"`{match.group(1)}` names the rule sets it takes, separated by commas, e.g. `security, go`: {match.group(2)}")
            continue
        taker.references.setdefault(kind, []).extend((name, number) for name in names)
    for folder_name in OWN_FOLDERS:
        own: Path = folder / folder_name
        kind_of: str | None = own_kind(folder_name, of_product)
        if own.is_dir() and kind_of is not None:
            taker.own.append(read_rule_set(own, kind_of, name, True, report))
    return taker


def kinds_of(of_product: bool) -> list[str]:
    """The kinds of rule set that hold for a product, or for a project."""
    return ["product-spec-rules"] if of_product else ["project-spec-rules", "code-rules"]


def check_takers(library: Library | None, takers: list[Taker], report: Reporter) -> None:
    """Each reference names a rule set of its kind in the Library, never `default`; the rule set `default` of each kind of the Library holds for
    every product or project of its kind, first among those of the Library."""
    for taker in takers:
        for kind in kinds_of(taker.of_product):
            default: RuleSet | None = library.resolve(kind, DEFAULT) if library else None
            if default is not None:
                taker.taken.append(default)
        for kind, references in taker.references.items():
            for name, line in references:
                if name == DEFAULT:
                    report.error(taker.file, line, "LibrarySpecification-BR-4", f"`{DEFAULT}` of `{kind}/` holds for every {'product' if taker.of_product else 'project'} without being named; remove it from this list")
                    continue
                rule_set: RuleSet | None = library.resolve(kind, name) if library else None
                if rule_set is None and library and (not library.whole or (kind, name) in library.unread):
                    continue
                if rule_set is None:
                    where: str = f"`{kind}/` of the Library" if library else "the Library, and the hub has none; add `library:` to hub.yml"
                    report.error(taker.file, line, "LibrarySpecification-BR-2", f"`{name}` names no rule set of {where}")
                elif rule_set not in taker.taken:
                    taker.taken.append(rule_set)


def check_indexes(rule_sets: list[RuleSet], fix: bool, report: Reporter) -> int:
    """The table of the rules of the index of each rule set, written by the checker; the number of indexes written."""
    written: int = 0
    for rule_set in rule_sets:
        if fix and write_index(rule_set):
            written += 1
        elif not index_current(rule_set):
            report.error(rule_set.folder / index_name(), 1, "RuleSet-BR-1", f"`## {RULES_SECTION}` of the index is not up to date, the last section, a row per rule; run `{FIX_COMMAND}`")
    return written


def overview(taker: Taker) -> str:
    """The approved rules that hold for a product or a project, a line each, by rule set: its own first, then the defaults of the Library, then those it
    takes."""
    out: list[str] = [f"# The rules of {taker.name}: `uspecs.py rules <path> <ID>...` prints those named in full", ""]
    rule_sets: list[RuleSet] = [*taker.own, *taker.taken]
    if not rule_sets:
        out.append("No rule set: it takes none of the Library, and has none of its own.")
    for rule_set in rule_sets:
        approved: list[Rule] = [rule for rule in rule_set.rules if rule.status == "approved"]
        source: str = "own" if rule_set.own else "Library, applies to all" if rule_set.name == DEFAULT else "Library"
        out.append(f"{rule_set.name} ({KINDS[rule_set.kind][1].lower()}, {source})")
        width: int = max((len(rule_set.qualified(rule)) for rule in approved), default=0)
        for rule in approved:
            out.append(f"  {rule_set.qualified(rule).ljust(width)}  {rule.name}  when: {rule.when}")
        if not approved:
            out.append("  no approved rule")
        out.append("")
    return "\n".join(out).rstrip("\n") + "\n"


def fetch(taker: Taker, ids: list[str], report: Reporter) -> tuple[str, list[str]]:
    """The rules named, in full, each by its qualified ID or, when one rule set holds it, its ID; the problems of the others."""
    rule_sets: list[RuleSet] = [*taker.own, *taker.taken]
    out: list[str] = []
    problems: list[str] = []
    for wanted in ids:
        scope, _, rule_id = wanted.rpartition("/")
        found: list[tuple[RuleSet, Rule]] = [
            (rule_set, rule) for rule_set in rule_sets for rule in rule_set.rules if rule.id == rule_id and (not scope or rule_set.name == scope)
        ]
        if not found:
            problems.append(f"{wanted} is no rule that holds for {taker.name}; `uspecs.py rules <path>` lists them")
        elif len(found) > 1:
            problems.append(f"{wanted} is in {', '.join(rule_set.name for rule_set, _ in found)}; name it as {found[0][0].name}/{rule_id}")
        elif found[0][1].status != "approved":
            rule_set, rule = found[0]
            problems.append(f"{rule_set.qualified(rule)} is {rule.status}, not approved, so it holds for nothing yet")
        else:
            rule_set, rule = found[0]
            out.append(f"<!-- {rule_set.qualified(rule)}, {report.rel(rule.file)}:{rule.line} -->")
            out.extend(line for line in rule.lines)
            while out and not out[-1].strip():
                out.pop()
            out.append("")
    return "\n".join(out), problems


def parse_series(tokens: list[str], prefix: str) -> list[tuple[str, int]]:
    """The series of a rule set with its count, `CR 2`, the prefix of the rule set alone."""
    if not tokens or tokens[0] != prefix or len(tokens) > 2 or (len(tokens) == 2 and not re.fullmatch(r"[1-9][0-9]*", tokens[1])):
        raise ValueError(f"a rule set of {prefix} rules reserves the series {prefix}, with a count at most, e.g. `uspecs.py reserve <rule set> {prefix} 2`")
    return [(prefix, int(tokens[1]) if len(tokens) == 2 else 1)]


def rule_set_at(folder: Path) -> tuple[str, str, bool] | None:
    """The kind and name of the rule set whose folder this is, and whether it is the own one of a product or a project; None when it is none."""
    parent: Path = folder.parent
    if parent.name in KINDS and (parent.parent / index_name()).is_file() and parse_doc(parent.parent / index_name()).sections[:1] and parse_doc(parent.parent / index_name()).sections[0].title == "Library":
        return parent.name, folder.name, False
    if folder.name not in OWN_FOLDERS:
        return None
    of_product: bool = is_product(parent)
    of_project: bool = (parent / f"{parent.name}.md").is_file()
    if of_product or of_project:
        kind: str | None = own_kind(folder.name, of_product)
        if kind is not None:
            return kind, parent.name, True
    return None
