"""What `uspecs.py metamodel` prints: the MetaModel and the format for the kinds of item that the agent writes, compact, and a rule of the skill
in full, with its Datalog, the facts that it reads, and the predicates that it calls."""

from __future__ import annotations

import re
from pathlib import Path

from .checks_logic import ERROR, TODO, WHY, read_logic
from .datalog import Rule
from .format import MODEL_COMMON, MODEL_MAP
from .md import HEADING, table_cells
from .model import SKILL_DIR

EXTENDS: re.Pattern[str] = re.compile(r"- extends: \[(\w+)\]\(\w+\.md\)")
RULE_HEADING: re.Pattern[str] = re.compile(r"### (\S+): (.*)")
# The ID of a rule of the skill, which `uspecs.py metamodel` prints in full: `BR-n` across elements, `<Element>-BR-n` of an element
RULE_ID: re.Pattern[str] = re.compile(r"(?:([A-Z][A-Za-z]*)-)?BR-\d+")
# A fact that the checker gives to the rules in Datalog, as `## Facts` of TraceableItem lists it, by its name
FACT: re.Pattern[str] = re.compile(r"- `(\w+)\(")
FACTS_ELEMENT: str = "TraceableItem"
FACTS_SECTION: str = "## Facts"
DATALOG_FENCE: str = "```datalog"
MARK: re.Pattern[str] = re.compile(r"- (checked_by|when|violation|fix): (.*)")
INLINE: re.Pattern[str] = re.compile(r"\[([^\]]+)\]\([^)\s]+\)")
DASHES: re.Pattern[str] = re.compile(r":?-+:?")
# A line that a paragraph of a rule does not continue: a list, a table, a heading, or a fence
NOT_PARAGRAPH: re.Pattern[str] = re.compile(r"\s*(?:[-*]|\d+\.) |\||#|```")


def compact(line: str) -> str:
    """A line of the MetaModel or the format as uspecs.py metamodel prints it: its links as their text, and a row of a table without the padding of its columns."""
    line = INLINE.sub(r"\1", line)
    if not line.lstrip().startswith("|"):
        return line
    cells: list[str] = table_cells(line)
    if all(DASHES.fullmatch(cell) for cell in cells):
        return "| " + " | ".join("---" for _ in cells) + " |"
    return "| " + " | ".join(cell.replace("|", "\\|") for cell in cells) + " |"


def outside_fences(lines: list[str]) -> list[bool]:
    """For each line, whether it is outside a fenced code block; a fence line counts as inside."""
    result: list[bool] = []
    in_fence: bool = False
    for line in lines:
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            result.append(False)
        else:
            result.append(not in_fence)
    return result


def model_lines(element: str) -> list[str]:
    path: Path = SKILL_DIR / "metamodel" / f"{element}.md"
    return path.read_text(encoding="utf-8").splitlines() if path.is_file() else []


def parent_of(element: str) -> str | None:
    """The element that an element of the MetaModel extends, if any."""
    return next((match.group(1) for line in model_lines(element) if (match := EXTENDS.fullmatch(line))), None)


def with_parents(element: str) -> list[str]:
    """An element of the MetaModel, after the elements it extends, the most general first."""
    chain: list[str] = [element]
    while (parent := parent_of(chain[0])) is not None and parent not in chain:
        chain.insert(0, parent)
    return chain


def without_datalog(lines: list[str]) -> list[str]:
    """The lines of a rule but its blocks of Datalog, which the checker runs and the agent does not read."""
    out: list[str] = []
    inside: bool = False
    for line in lines:
        if inside:
            inside = not line.startswith("```")
        elif line.startswith(DATALOG_FENCE):
            inside = True
        else:
            out.append(line)
    return out


def without_facts(lines: list[str]) -> list[str]:
    """The lines of an element but its section of the facts of the rules in Datalog, which a rule printed in full gives."""
    out: list[str] = []
    inside: bool = False
    for line in lines:
        if line.startswith("## "):
            inside = line == FACTS_SECTION
        if not inside:
            out.append(line)
    return out


def rules_text(lines: list[str]) -> list[str]:
    """The rules of an element: a rule that the tool checks as its ID and its title, which states it; a rule that the agent checks, in full or
    in part, with its statement, without its Datalog, and with its violation and its fix."""
    out: list[str] = []
    blocks: list[list[str]] = []
    for line in lines:
        if RULE_HEADING.fullmatch(line):
            blocks.append([line])
        elif blocks:
            blocks[-1].append(line)
    for block in blocks:
        heading: re.Match[str] | None = RULE_HEADING.fullmatch(block[0])
        if heading is None:
            continue
        marks: dict[str, str] = {}
        body: list[str] = []
        for line in without_datalog(block[1:]):
            if mark := MARK.fullmatch(line):
                marks[mark.group(1)] = mark.group(2)
            else:
                body.append(compact(line))
        while body and not body[0].strip():
            body.pop(0)
        while body and not body[-1].strip():
            body.pop()
        who: str = marks.get("checked_by", "?")
        head: str = f"- {heading.group(1)}: {heading.group(2)} ({who})"
        if "when" in marks:
            head += f", when {marks['when']}"
        if who == "tool":
            out.append(head)
            continue
        if body and not any(not line.strip() or NOT_PARAGRAPH.match(line) for line in body):
            out.append(f"{head} -- {' '.join(line.strip() for line in body)}")
        else:
            out.append(head)
            out += [f"  {line}" if line.strip() else "" for line in body]
        out += [f"  - {key}: {marks[key]}" for key in ("violation", "fix") if key in marks]
    return out


def rule_lines(rule_id: str) -> tuple[str, int, list[str]] | None:
    """A rule of the skill as it is written: its file in the skill, the line of its heading, from 1, and its lines, the heading first; None when
    the skill has no such rule."""
    match: re.Match[str] | None = RULE_ID.fullmatch(rule_id)
    if match is None:
        return None
    element: str | None = match.group(1)
    path: Path = SKILL_DIR / "metamodel" / f"{element}.md" if element else SKILL_DIR / "rules" / f"{rule_id}.md"
    if not path.is_file():
        return None
    lines: list[str] = path.read_text(encoding="utf-8").splitlines()
    outside: list[bool] = outside_fences(lines)
    marks: str = "###" if element else "#"
    start: int | None = next((index for index, line in enumerate(lines) if outside[index] and line.startswith(f"{marks} {rule_id}: ")), None)
    if start is None:
        return None
    end: int = next((index for index in range(start + 1, len(lines)) if outside[index] and re.match(r"#{1,3} ", lines[index])), len(lines))
    return path.relative_to(SKILL_DIR).as_posix(), start + 1, lines[start:end]


def fact_lines() -> dict[str, str]:
    """The facts that the checker gives to the rules in Datalog, each by its name with the line that defines it."""
    lines: list[str] = model_lines(FACTS_ELEMENT)
    start: int = next((index for index, line in enumerate(lines) if line == FACTS_SECTION), len(lines))
    found: dict[str, str] = {}
    for line in lines[start + 1 :]:
        if line.startswith("#"):
            break
        if fact := FACT.match(line):
            found[fact.group(1)] = compact(line)
    return found


def rule_text(rule_id: str) -> list[str] | None:
    """A rule of the skill in full, to explain it: its words, its Datalog, the facts that its Datalog reads, and the rules of the predicates that
    it calls, at any distance; None when the skill has no such rule."""
    found: tuple[str, int, list[str]] | None = rule_lines(rule_id)
    if found is None:
        return None
    source, first, lines = found
    outside: list[bool] = outside_fences(lines)
    out: list[str] = [f"## {lines[0].lstrip('#').strip()}", "", *(compact(line) if outside[index] else line for index, line in enumerate(lines[1:], 1))]
    while not out[-1].strip():
        out.pop()
    program: list[Rule] = read_logic(SKILL_DIR)[0]
    own: list[Rule] = [rule for rule in program if rule.source == source and first <= rule.line < first + len(lines)]
    if not own:
        return out
    defined: dict[str, list[Rule]] = {}
    for rule in program:
        defined.setdefault(rule.head.pred, []).append(rule)
    called: list[str] = []
    queue: list[str] = [atom.pred for rule in own for atom in rule.body]
    while queue:
        pred: str = queue.pop(0)
        # What a rule reports, `error`, `todo`, and `why`, is of every rule, and explains none
        if pred in called or pred in (ERROR, TODO, WHY):
            continue
        called.append(pred)
        queue += [atom.pred for rule in defined.get(pred, []) for atom in rule.body]
    facts: dict[str, str] = fact_lines()
    read: list[str] = [facts[pred] for pred in facts if pred in called]
    if read:
        out += ["", "### The facts it reads", "", *read]
    others: list[Rule] = [rule for pred in called for rule in defined.get(pred, []) if rule not in own]
    if others:
        out += ["", "### The predicates it calls", "", "```datalog"]
        where: str | None = None
        for rule in others:
            if rule.source != where:
                where = rule.source
                out.append(f"% {where}")
            out.append(re.sub(r"\b_\d+\b", "_", str(rule)))
        out.append("```")
    return out


def element_text(element: str) -> list[str]:
    """An element of the MetaModel as uspecs.py metamodel prints it: its definition, its fields, and its rules, compact."""
    lines: list[str] = without_facts(without_datalog(model_lines(element)))
    rules_at: int = next((index for index, line in enumerate(lines) if line.strip() == "## Rules"), len(lines))
    out: list[str] = [f"## {element}", ""]
    outside: list[bool] = outside_fences(lines)
    for index in range(1, rules_at):
        line: str = lines[index]
        if outside[index] and (parent := EXTENDS.fullmatch(line)):
            out.append(f"Extends {parent.group(1)}.")
        elif outside[index] and line.startswith("## "):
            out.append(f"### {line[3:]}")
        else:
            out.append(compact(line) if outside[index] else line)
    rules: list[str] = rules_text(lines[rules_at + 1 :])
    if rules:
        out += ["", "### Rules", "", *rules]
    return out


def format_lines() -> list[str]:
    """The lines of format.md, then those of each of its parts, the files of `format/`."""
    lines: list[str] = (SKILL_DIR / "format.md").read_text(encoding="utf-8").splitlines()
    for part in sorted((SKILL_DIR / "format").glob("*.md")):
        lines += part.read_text(encoding="utf-8").splitlines()
    return lines


def format_headings() -> list[tuple[int, int, str]]:
    """The headings of format.md and of its parts outside their code blocks: the index of each line, its level, and its title."""
    lines: list[str] = format_lines()
    outside: list[bool] = outside_fences(lines)
    return [(index, len(heading.group(1)), heading.group(2)) for index, line in enumerate(lines) if outside[index] and (heading := HEADING.fullmatch(line))]


def format_part(title: str) -> list[str]:
    """A part of format.md, by its heading, up to the next heading of its level or above, as uspecs.py metamodel prints it."""
    lines: list[str] = format_lines()
    headings: list[tuple[int, int, str]] = format_headings()
    found: tuple[int, int, str] | None = next((heading for heading in headings if heading[2] == title), None)
    if found is None:
        return []
    start, level, _ = found
    end: int = next((index for index, other, _ in headings if index > start and other <= level), len(lines))
    outside: list[bool] = outside_fences(lines)
    body: list[str] = [compact(lines[index]) if outside[index] else lines[index] for index in range(start + 1, end)]
    return [f"## format.md: {title}", *body]


def rules_index() -> list[str]:
    """The rules across the elements, one line each, from the index that `uspecs.py skill --fix` writes in rules/README.md."""
    path: Path = SKILL_DIR / "rules" / "README.md"
    out: list[str] = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| ["):
            continue
        cells: list[str] = [INLINE.sub(r"\1", cell) for cell in table_cells(line)]
        if len(cells) >= 4:
            out.append(f"- {cells[0]}: {cells[1]} ({cells[2]}) -- {cells[3]}")
    return out


def model_text(wanted: list[str]) -> tuple[str, list[str]]:
    """What uspecs.py metamodel prints for kinds of item, then for rules of the skill, each in full, and the kinds and the rules it does not know."""
    explained: dict[str, list[str] | None] = {name: rule_text(name) for name in wanted if RULE_ID.fullmatch(name)}
    kinds: list[str] = [name for name in wanted if name not in explained]
    unknown: list[str] = [name for name in wanted if explained.get(name) is None and name not in MODEL_MAP]
    full: list[str] = [line for lines in explained.values() if lines is not None for line in [*lines, ""]]
    if not any(kind in MODEL_MAP for kind in kinds):
        return (re.sub(r"\n{3,}", "\n\n", "\n".join(full)).strip() + "\n" if full else ""), unknown
    elements: list[str] = []
    parts: list[str] = []
    for names, titles in [MODEL_COMMON, *(MODEL_MAP[kind] for kind in kinds if kind in MODEL_MAP)]:
        for name in names:
            elements += [element for element in with_parents(name) if element not in elements]
        parts += [title for title in titles if title not in parts]
    out: list[str] = [f"# The model for {', '.join(kind for kind in kinds if kind in MODEL_MAP)}", ""]
    out += [f"Elements: {', '.join(elements)}; format.md: {', '.join(parts)}; then the rules across the elements.", ""]
    for element in elements:
        out += [*element_text(element), ""]
    for title in parts:
        out += [*format_part(title), ""]
    out += [
        "## Rules across the elements",
        "",
        "Open a rule, in rules/ of the skill, when it applies:",
        "",
        *rules_index(),
        "",
        "A rule that the tool checks is its ID and its title, which states it; `uspecs.py metamodel <rule ID>...` prints rules in full, to explain them.",
        *(["", *full] if full else []),
    ]
    text: str = re.sub(r"\n{3,}", "\n\n", "\n".join(out)).strip() + "\n"
    return text, unknown


def map_problems(skill: Path) -> list[tuple[str, int, str]]:
    """The elements and the parts of format.md that the map of uspecs.py metamodel names, and that do not exist."""
    problems: list[tuple[str, int, str]] = []
    titles: set[str] = {title for _, _, title in format_headings()}
    for kind, (names, parts) in [("every kind", MODEL_COMMON), *MODEL_MAP.items()]:
        for name in names:
            if not (skill / "metamodel" / f"{name}.md").is_file():
                problems.append(("scripts/_lib/format.py", 0, f"MODEL_MAP gives {kind} the element {name}, which has no file in model/"))
        for title in parts:
            if title not in titles:
                problems.append(("scripts/_lib/format.py", 0, f"MODEL_MAP gives {kind} the part {title}, which is no heading of format.md"))
    return problems
