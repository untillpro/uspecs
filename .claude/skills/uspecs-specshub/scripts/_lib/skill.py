"""The rules of the skill, checked against the checks of uspecs.py, the links of its Markdown files, Pyright run on its scripts, and the files of the skill
that `uspecs.py skill --fix` writes."""

from __future__ import annotations

import ast
import json
import re
import subprocess
from dataclasses import dataclass
from pathlib import Path
from typing import NotRequired, TypedDict

from .checks_logic import error_rules, read_logic
from .datalog import DatalogError, Program
from .md import DEFINITION, INLINE_LINK, Doc, Section, description, natural, parse_doc, prose, table, table_cells
from .model import ENUM_TYPES, KIND_OF_ELEMENT, STRUCTURES, TRACING_RULE, Tracing, load_tracing, tracing_graph
from .query_model import map_problems

# The ID of a rule of the skill: `BR-n` across elements, `<Element>-BR-n` in the file of an element
RULE_ID: re.Pattern[str] = re.compile(r"(?:([A-Z][A-Za-z]*)-)?BR-(\d+)")
RULE_FIELD: re.Pattern[str] = re.compile(r"- (checked_by|when|violation|fix): (.+)")
CHECKED_BY: frozenset[str] = frozenset({"tool", "tool, partly", "agent"})
# The section of rules/README.md that `uspecs.py skill --fix` writes
RULES_SECTION: str = "Rules"
# The config of Pyright, beside uspecs.py: its mode, and its root, so that Pyright analyzes the scripts inside `.agents/`, a folder it skips
PYRIGHT_CONFIG: str = "pyrightconfig.json"
# Code in a line of Markdown, whose links are examples, e.g. a violation of BR-9
CODE_SPAN: re.Pattern[str] = re.compile(r"`[^`]*`")
# A link with a scheme, e.g. `https:`, which is not a file of the skill
SCHEME: re.Pattern[str] = re.compile(r"[a-z][a-z0-9+.-]*:")


class PyrightPosition(TypedDict):
    line: int


class PyrightRange(TypedDict):
    start: PyrightPosition


class PyrightDiagnostic(TypedDict):
    file: str
    severity: str
    message: str
    range: NotRequired[PyrightRange]
    rule: NotRequired[str]


class PyrightSummary(TypedDict):
    filesAnalyzed: int


class PyrightReport(TypedDict):
    """What `pyright --outputjson` prints: its diagnostics, and how many files it analyzed."""

    generalDiagnostics: list[PyrightDiagnostic]
    summary: PyrightSummary


@dataclass
class Rule:
    """A rule of the skill: of one element, in its file in `metamodel/`, or across elements, in `rules/`."""

    id: str
    name: str
    file: Path
    line: int
    anchor: str
    fields: dict[str, str]

    @property
    def element(self) -> str | None:
        """The element whose file holds the rule, or None for a rule across elements."""
        return self.file.stem if self.file.parent.name == "metamodel" else None


def registered_rules(skill: Path) -> set[str]:
    """The IDs of the rules that uspecs.py checks: those that the calls of `error`, `item_error`, and `item_todo` in the modules of its package name,
    and those whose `error` the Datalog of the skill derives."""
    result: set[str] = set()
    try:
        result |= error_rules(read_logic(skill)[0])
    except DatalogError:
        pass
    for path in sorted(Path(__file__).parent.glob("*.py")):
        tree: ast.Module = ast.parse(path.read_text(encoding="utf-8"))
        for node in ast.walk(tree):
            if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) and node.func.attr in ("error", "item_error", "item_todo"):
                position: int = 2 if node.func.attr == "error" else 1
                if len(node.args) > position:
                    for part in ast.walk(node.args[position]):
                        if isinstance(part, ast.Constant) and isinstance(part.value, str) and RULE_ID.fullmatch(part.value):
                            result.add(part.value)
    return result


def read_rule(doc: Doc, section: Section) -> Rule:
    rule_id, _, name = section.title.partition(": ")
    fields: dict[str, str] = {}
    for line in doc.lines[section.start : section.end]:
        if match := RULE_FIELD.fullmatch(line):
            fields[match.group(1)] = match.group(2).strip()
    return Rule(rule_id, name.strip(), doc.path, section.line, section.anchor, fields)


def load_rules(skill: Path) -> list[Rule]:
    """The rules of the elements, in the order of their files, then the rules across elements."""
    rules: list[Rule] = []
    for path in sorted((skill / "metamodel").glob("*.md"), key=lambda path: natural(path.name)):
        if path.name == "README.md":
            continue
        doc: Doc = parse_doc(path)
        in_rules: bool = False
        for section in doc.sections:
            if section.level == 2:
                in_rules = section.title == "Rules"
            elif section.level == 3 and in_rules:
                rules.append(read_rule(doc, section))
    for path in sorted((skill / "rules").glob("BR-*.md"), key=lambda path: natural(path.name)):
        doc = parse_doc(path)
        if doc.sections and doc.sections[0].level == 1:
            rules.append(read_rule(doc, doc.sections[0]))
    return rules


def rules_index(rules: list[Rule]) -> str:
    """The text of `rules/README.md`: the index of the rules across elements."""
    rows: list[list[str]] = [[f"[{rule.id}]({rule.file.name})", rule.name, rule.fields.get("checked_by", ""), rule.fields.get("when", "")] for rule in rules]
    lines: list[str] = [
        "# Rules",
        "",
        "The rules across the elements of the MetaModel, one per file. The rules of one element are in the file of that element, see [the MetaModel](../metamodel/README.md#rules),"
        " which also says how a rule is written. `checked_by` says who checks a rule: `tool`, `uspecs.py`; `agent`, by reading, in [Check](../guides/check.md);"
        " `when` says when to apply it. `uspecs.py skill --fix` writes this index.",
        "",
        f"## {RULES_SECTION}",
        "",
        *table(["ID", "Name", "Checked by", "When"], rows),
    ]
    return "\n".join(lines) + "\n"


def suppl_model(skill: Path) -> str:
    """The text of `_suppl/metamodel.md`, for people: the elements that others extend, and the class diagrams of the MetaModel, from its files and its Tracing."""
    model: Path = skill / "metamodel"
    files: dict[str, Path] = {path.stem: path for path in sorted(model.glob("*.md"), key=lambda path: path.name) if path.name not in ("README.md", ENUM_TYPES)}  # by name: Windows compares paths with no regard to case
    parents: dict[str, str] = {}
    sentences: dict[str, str] = {}
    # Each holder, with its parts: the field, its multiplicity, and the element it holds
    parts: dict[str, list[tuple[str, str, str]]] = {}
    # Each element, with the rows of its table of fields: the field, its type, where it is written, and "optional" or "derived"
    columns: dict[str, list[tuple[str, str | None, str, str | None]]] = {}
    for element, path in files.items():
        doc: Doc = parse_doc(path)
        paragraph: str = next((line for line in doc.lines[1:] if line.strip() and not line.startswith(("#", "-", "|"))), "")
        first: str = re.split(r"(?<!e\.g)(?<!i\.e)(?<=\.)\s+(?=[A-Z])", paragraph.strip(), maxsplit=1)[0]
        sentences[element] = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", first)
        for line in doc.lines:
            if extends := re.fullmatch(r"- extends: \[(\w+)\]\(\w+\.md\)", line):
                parents[element] = extends.group(1)
        fields: Section | None = next((section for section in doc.sections if section.level == 2 and section.title == "Fields"), None)
        rows: list[str] = [line for line in doc.lines[fields.start : fields.end] if line.startswith("|")] if fields is not None else []
        for row in rows[2:]:
            cells: list[str] = table_cells(row)
            if column := re.fullmatch(r"`(\w+)(?:: ([^`]+))?`(?: \((optional|derived)\))?", cells[0]):
                columns.setdefault(element, []).append((column.group(1), column.group(2), cells[1], column.group(3)))
            held: re.Match[str] | None = re.fullmatch(r"`(\w+): (\w+)([+*]?)`( \(optional\))?", cells[0])
            # The collections of the ProductSpecification are in its Structure, not in the diagrams
            if held is None or held.group(2) not in files or element == "ProductSpecification":
                continue
            # A single element held is a part only in a folder or a section of its own; elsewhere it is a reference
            if not held.group(3) and cells[1] not in ("folder", "section"):
                continue
            if cells[1] in ("folder", "section", "list", "heading", "sub-bullet") or held.group(2) in STRUCTURES:
                # A collection by its mark; a single element held, `1`, or `0..1` when optional
                many: str = {"+": "1..*", "*": "*"}.get(held.group(3), "0..1" if held.group(4) else "1")
                parts.setdefault(element, []).append((held.group(1), many, held.group(2)))
    graph: str = tracing_graph(model / TRACING_RULE.name)
    tracing: Tracing = load_tracing(model / TRACING_RULE.name)
    element_of: dict[str, str] = {kind: element for element, kind in KIND_OF_ELEMENT.items()}
    # A group of Tracing that no element extends is an interface, also when an element of that name groups its items in a folder, e.g. Normative
    interfaces: list[str] = sorted({parent for parent in tracing.parents.values() if element_of.get(parent, parent) not in parents.values()})
    realized: dict[str, list[str]] = {name: [element_of.get(kind, kind) for kind, parent in tracing.parents.items() if parent == name] for name in interfaces}

    def subtree(root: str) -> list[str]:
        """The root and the elements that extend it, breadth first."""
        order: list[str] = [root]
        for element in order:
            order += sorted(child for child, parent in parents.items() if parent == element)
        return order

    branches: dict[str, list[str]] = {root: subtree(root) for root in ("TraceableItem", "LanguageItem")}

    def branch(element: str) -> str | None:
        return next((root for root, members in branches.items() if element in members), None)

    def collections(element: str) -> dict[str, tuple[str, str]]:
        """The fields of an element, and of those it extends, that hold elements of the MetaModel in folders, sections or lists: the element held, and its mark."""
        chain: list[str] = [element]
        while chain[-1] in parents:
            chain.append(parents[chain[-1]])
        found: dict[str, tuple[str, str]] = {}
        for owner in reversed(chain):
            for name, kind, written, mark in columns.get(owner, []):
                if written in ("folder", "section", "list") and (held := re.fullmatch(r"(\w+)([+*]?)", kind or "")) and held.group(1) in files:
                    found[name] = (held.group(1), held.group(2) + (" (optional)" if mark == "optional" else ""))
        return found

    def structure(element: str, depth: int, above: list[str]) -> list[str]:
        """The collections of an element, each a level deeper with its own, down to an element already above it."""
        found: list[str] = []
        for name, (held, mark) in collections(element).items():
            line: str = f"{'  ' * depth}- {name}: [{held}](../metamodel/{held}.md){mark}"
            if held in above:
                found.append(f"{line}, nested")
                continue
            kinds: list[str] = sorted(child for child, parent in parents.items() if parent == held)
            found.append(f"{line} ({', '.join(kinds)})" if kinds else line)
            found += structure(held, depth + 1, [*above, held])
        return found

    core: list[str] = [element for element in subtree("SpecificationItem") if element in parents.values()]
    # The core classes with the fields they add, a collection as `Type[]`, since a trailing `*` means abstract in Mermaid; the fields an element
    # has not, and those derived, are notes, since parentheses make a member a method
    foundation: list[str] = []
    for element in core:
        added: list[str] = [
            f"{name}?" if mark == "optional" else f"{name}: {re.sub(r'[+*]$', '[]', kind)}" if kind else name
            for name, kind, written, mark in columns.get(element, [])
            if mark != "derived" and written not in ("never", "-")
        ]
        foundation += [f"  class {element} {{", *[f"    {member}" for member in added], "  }"] if added else []
    foundation += [f"  {parents[element]} <|-- {element}" for element in core if element in parents]
    foundation += [f'  {holder} *-- "{many}" {element} : {field}' for holder in core for field, many, element in parts.get(holder, [])]
    # A derived field says where it comes from, when "derived" alone would not
    sources: dict[str, str] = {"status": "status from its use case"}
    for element in core:
        noted: list[str] = [f"no {name}" for name, _, written, _ in columns.get(element, []) if written == "never"]
        noted += [sources.get(name, f"{name} derived") for name, _, _, mark in columns.get(element, []) if mark == "derived"]
        foundation += [f'  note for {element} "{", ".join(noted)}"'] if noted else []
    out: list[str] = [
        "# The MetaModel, for people",
        "",
        "Written by `uspecs.py skill --fix` from the files of [the MetaModel](../metamodel/README.md): the structure of a specification, what each element extends, the links of Tracing, and the fields that hold other elements. The agent reads the files of the MetaModel, not this page.",
        "",
        "## Structure",
        "",
        "The ProductSpecification and what it holds, from the fields of the MetaModel written `folder`, `section` or `list`; an abstract element has its types in parentheses.",
        "",
        "- [ProductSpecification](../metamodel/ProductSpecification.md)",
        *structure("ProductSpecification", 1, ["ProductSpecification"]),
        "",
        "## Foundation",
        "",
        "The elements that the others extend, with the fields they add:",
        "",
        "```mermaid",
        "classDiagram",
        *foundation,
        "```",
        "",
        *[f"- [{element}](../metamodel/{element}.md): {sentences[element]}" for element in core],
        "",
        "## Tracing",
        "",
        f"A copy of the graph of [Tracing](../metamodel/{TRACING_RULE.name}#tracing), the links allowed: an arrow joins the type of an upstream to the type of its item, and its label is the type of the link.",
        "",
        "```mermaid",
        *graph.rstrip("\n").splitlines(),
        "```",
        "",
    ]
    # The groups of Traceable: the subgraphs of Tracing at its top, and the types outside every subgraph, each a group of its own, in their order,
    # e.g. Origin, Goal, Knowledge, Normative
    subgraphs: list[str] = re.findall(r"^\s*subgraph (\w+)", graph, re.M)
    tops: list[str] = []
    depth: int = 0
    for raw in graph.splitlines():
        line: str = raw.strip()
        if line.startswith("subgraph "):
            tops += [line.split()[1]] if depth == 0 else []
            depth += 1
        elif line == "end":
            depth -= 1
        elif depth == 0 and re.fullmatch(r"\w+", line):
            tops.append(line)
    groups: list[str] = [element_of.get(name, name) for name in tops]
    grouped: set[str] = {element_of.get(name, name) for name in [*tracing.parents, *subgraphs, *tops]}

    def entry(element: str, depth: int) -> str:
        return f"{'  ' * depth}- [{element}](../metamodel/{element}.md): {sentences[element]}"

    def nested(element: str, depth: int, root: str, listed: set[str], tops: set[str]) -> list[str]:
        """An element, then, a level deeper, what extends it, and its parts of the same branch that are not at the top of a group."""
        if element in listed:
            return []
        listed.add(element)
        found: list[str] = [entry(element, depth)]
        for child in sorted(child for child, parent in parents.items() if parent == element):
            found += nested(child, depth + 1, root, listed, tops)
        for _, _, part in parts.get(element, []):
            if part not in tops and (branch(part) or root) == root:
                found += nested(part, depth + 1, root, listed, tops)
        return found

    drawn: set[str] = set(core)
    for root, title in (("TraceableItem", "Traceable"), ("LanguageItem", "Language")):
        lines: list[str] = [f"  {parents[root]} <|-- {root}"] if root in parents else []
        lines += [f"  {parents[element]} <|-- {element}" for element in branches[root][1:]]
        classes: set[str] = set(branches[root])
        if root == "TraceableItem":
            for name in interfaces:
                lines += [f"  class {name}", f"  <<interface>> {name}", *[f"  {name} <|.. {member}" for member in realized[name]]]
        for holder, held_parts in parts.items():
            for field, many, element in held_parts:
                if (branch(holder) or branch(element) or "TraceableItem") == root:
                    lines.append(f'  {holder} *-- "{many}" {element} : {field}')
                    classes |= {holder, element}
        drawn |= classes
        listed: set[str] = {root}
        items: list[str] = []

        def members(group: str, depth: int, root: str, listed: set[str]) -> list[str]:
            """The members of a group of Tracing, and under one that is a group that no element extends, e.g. ProductNormative, its own."""
            found: list[str] = []
            for member in [element_of.get(kind, kind) for kind, parent in tracing.parents.items() if element_of.get(parent, parent) == group]:
                found += nested(member, depth, root, listed, grouped)
                found += members(member, depth + 1, root, listed) if member in interfaces else []
            return found

        if root == "TraceableItem":
            for group in groups:
                if group in files:
                    items += nested(group, 0, root, listed, grouped)
                else:
                    items.append(f"- {group}")
                items += members(group, 1, root, listed)
        else:
            kinds: list[str] = sorted(child for child, parent in parents.items() if parent == root)
            for element in kinds:
                items += nested(element, 0, root, listed, set(kinds))
        rest: list[str] = sorted(element for element in classes - listed if element in files and (branch(element) or root) == root and element not in core)
        items += ["- Other", *[entry(element, 1) for element in rest]] if rest else []
        out += [f"## {title}", "", "```mermaid", "classDiagram", *lines, "```", "", "Grouped:", "", *items, ""]
    others: list[str] = [element for element in files if element not in drawn]
    out += ["## Other", "", *[entry(element, 0) for element in others], ""] if others else []
    return "\n".join(out).rstrip() + "\n"


def suppl_readmes(skill: Path) -> list[tuple[str, int, str]]:
    """The folders of `_suppl/` with no README.md, and the files and folders that the README.md of their folder does not link."""
    problems: list[tuple[str, int, str]] = []
    suppl: Path = skill / "_suppl"
    for folder in sorted([suppl, *(path for path in suppl.rglob("*") if path.is_dir())]):
        readme: Path = folder / "README.md"
        where: str = readme.relative_to(skill).as_posix()
        if not readme.is_file():
            problems.append((where, 0, f"{folder.relative_to(skill).as_posix()}/ has no README.md that links its files"))
            continue
        text: str = readme.read_text(encoding="utf-8")
        targets: list[str] = [*INLINE_LINK.findall(text), *(match.group(2) for match in DEFINITION.finditer(text))]
        linked: list[Path] = [(folder / path).resolve() for path in (target.split("#", 1)[0] for target in targets) if path and "://" not in path]
        for entry in sorted(folder.iterdir()):
            if entry.name == "README.md" or entry.name.startswith("."):
                continue
            if not any(path.is_relative_to(entry.resolve()) for path in linked):
                problems.append((where, 1, f"{where} does not link {entry.name}{'/' if entry.is_dir() else ''}"))
    return problems


def skill_readmes(skill: Path) -> list[tuple[str, int, str]]:
    """The README.md files of the skill, in `metamodel/`, `rules/`, `examples/`, and `_suppl/` and its folders, that say nothing of what their folder holds
    in a sentence right after their title, as those of a specification do (BR-28); a specification in `examples/` is checked by uspecs.py."""
    problems: list[tuple[str, int, str]] = []
    folders: list[Path] = [skill / "metamodel", skill / "rules", skill / "examples", skill / "_suppl", *sorted(path for path in (skill / "_suppl").rglob("*") if path.is_dir())]
    for folder in folders:
        readme: Path = folder / "README.md"
        if readme.is_file() and not description(parse_doc(readme)):
            problems.append((readme.relative_to(skill).as_posix(), 1, f"{readme.relative_to(skill).as_posix()} says nothing of what its folder holds in a sentence right after its title"))
    return problems


def skill_links(skill: Path) -> list[tuple[str, int, str]]:
    """The relative links of the Markdown files of the skill, inline links and link definitions, whose file or anchor does not exist; links in code
    are skipped, and so are the files of `examples/`, specifications whose links uspecs.py checks."""
    problems: list[tuple[str, int, str]] = []
    anchors: dict[Path, set[str]] = {}
    for path in sorted(skill.rglob("*.md")):
        if path.relative_to(skill).parts[0] == "examples":
            continue
        where: str = path.relative_to(skill).as_posix()
        for index, line in prose(path.read_text(encoding="utf-8").splitlines()):
            definition: re.Match[str] | None = DEFINITION.fullmatch(line.strip())
            targets: list[str] = [definition.group(2)] if definition else INLINE_LINK.findall(CODE_SPAN.sub("", line))
            for target in targets:
                if SCHEME.match(target):
                    continue
                file, _, anchor = target.partition("#")
                linked: Path = (path.parent / file).resolve() if file else path
                if not linked.exists():
                    problems.append((where, index + 1, f"{where} links {target}, which does not exist"))
                    continue
                if not anchor or linked.suffix != ".md" or linked.is_dir():
                    continue
                if linked not in anchors:
                    anchors[linked] = {section.anchor for section in parse_doc(linked).sections}
                if anchor not in anchors[linked]:
                    problems.append((where, index + 1, f"{where} links {target}, whose anchor is no heading of {linked.name}"))
    return problems


def pyright(skill: Path) -> list[tuple[str, int, str]]:
    """The errors and warnings that Pyright finds in `scripts/`, in the mode of its config, and a run that analyzes no file, which would pass with none."""
    where: str = f"scripts/{PYRIGHT_CONFIG}"
    config: Path = skill / "scripts" / PYRIGHT_CONFIG
    # Without its config, Pyright checks the folder it runs in instead, in its default mode
    if not config.is_file():
        return [(where, 0, f"{where} is missing: it sets the mode of Pyright, and its root, the folder of the scripts")]
    command: list[str] = ["uvx", "pyright", "--outputjson", "-p", str(config)]
    try:
        run: subprocess.CompletedProcess[str] = subprocess.run(command, cwd=config.parent, capture_output=True, encoding="utf-8", errors="replace")
    except FileNotFoundError:
        return [(where, 0, "Pyright did not run: uvx is not on the PATH")]
    try:
        report: PyrightReport = json.loads(run.stdout)
    except json.JSONDecodeError:
        return [(where, 0, f"Pyright did not run: {(run.stderr or run.stdout).strip()[-300:]}")]
    problems: list[tuple[str, int, str]] = []
    if report["summary"]["filesAnalyzed"] == 0:
        problems.append((where, 0, "Pyright analyzed no file of scripts/"))
    for diagnostic in report["generalDiagnostics"]:
        if diagnostic["severity"] not in ("error", "warning"):
            continue
        path: Path = Path(diagnostic["file"])
        file: str = path.relative_to(skill).as_posix() if path.is_relative_to(skill) else path.as_posix()
        line: int = diagnostic["range"]["start"]["line"] + 1 if "range" in diagnostic else 0
        message: str = " ".join(part.strip() for part in diagnostic["message"].splitlines())
        rule: str = f" ({diagnostic['rule']})" if "rule" in diagnostic else ""
        problems.append((file, line, f"Pyright: {message}{rule}"))
    return problems


def check_skill(skill: Path, fix: bool) -> tuple[list[Rule], list[tuple[str, int, str]], int]:
    """Check the rules of the skill against uspecs.py, and the links of its Markdown files, run Pyright on its scripts, and write the indexes of the
    rules with `fix`; return the rules, the problems, and the files written."""
    rules: list[Rule] = load_rules(skill)
    problems: list[tuple[str, int, str]] = []

    def problem(rule: Rule, message: str) -> None:
        problems.append((rule.file.relative_to(skill).as_posix(), rule.line, message))

    seen: dict[str, Rule] = {}
    numbers: dict[str, list[tuple[int, Rule]]] = {}
    for rule in rules:
        match: re.Match[str] | None = RULE_ID.fullmatch(rule.id)
        expected: str = f"{rule.element}-BR-n" if rule.element else f"{rule.file.stem}, the name of its file"
        if match is None or (match.group(1) or None) != rule.element or (rule.element is None and rule.id != rule.file.stem):
            problem(rule, f"{rule.id} is not the ID of a rule of this file: {expected}")
        elif rule.id in seen:
            problem(rule, f"{rule.id} is not unique")
        else:
            numbers.setdefault(rule.element or "", []).append((int(match.group(2)), rule))
        seen.setdefault(rule.id, rule)
        if not rule.name:
            problem(rule, f"{rule.id} has no name: `<ID>: <name>`")
        if rule.fields.get("checked_by") not in CHECKED_BY:
            problem(rule, f"{rule.id} has `- checked_by:` " + ", or ".join(f"`{value}`" for value in sorted(CHECKED_BY)))
        for key in ("violation", "fix", *(() if rule.element else ("when",))):
            if key not in rule.fields:
                problem(rule, f"{rule.id} has no `- {key}:`")
    for owned in numbers.values():
        for expected_number, (number, rule) in enumerate(sorted(owned, key=lambda pair: pair[0]), 1):
            if number != expected_number:
                problem(rule, f"the rules of a file are numbered from 1 with no gap; expected {expected_number}")
                break
    registered: set[str] = registered_rules(skill)
    try:
        Program(read_logic(skill)[0])
    except DatalogError as refused:
        problems.append((refused.source, refused.line, f"Datalog: {refused.message}"))
    for rule in rules:
        checked_by: str | None = rule.fields.get("checked_by")
        if checked_by in ("tool", "tool, partly") and rule.id not in registered:
            problem(rule, f"{rule.id} is checked by the tool, and uspecs.py has no check for it")
        elif checked_by == "agent" and rule.id in registered:
            problem(rule, f"uspecs.py checks {rule.id}, whose `checked_by` is `agent`")
    for rule_id in sorted(registered - set(seen), key=natural):
        problems.append(("scripts/uspecs.py", 0, f"uspecs.py checks {rule_id}, which is no rule of the skill"))
    problems += skill_links(skill)
    problems += map_problems(skill)
    problems += suppl_readmes(skill)
    problems += skill_readmes(skill)
    problems += pyright(skill)
    written: int = 0
    generated: list[tuple[Path, str]] = [
        (skill / "rules" / "README.md", rules_index([rule for rule in rules if rule.element is None])),
        (skill / "_suppl" / "metamodel.md", suppl_model(skill)),
    ]
    for path, text in generated:
        current: str = path.read_text(encoding="utf-8") if path.is_file() else ""
        if current == text:
            continue
        if fix:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8", newline="\n")
            written += 1
        else:
            problems.append((path.relative_to(skill).as_posix(), 1, f"{path.relative_to(skill).as_posix()} is not up to date; run `uspecs.py skill --fix`"))
    return rules, problems, written
