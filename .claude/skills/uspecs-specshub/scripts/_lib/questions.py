"""Open questions and decisions: a GitHub alert in the text of the item that it is about, its ID and its question on its first line, then its
fields; an open question once answered is a decision, under the same ID. And the migration of a `// TODO` mark of before 0.35 into one."""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

from .format import PROPOSED, TODO, WHO
from .md import prose

# The prefix of the series of open questions, reserved as the series of items are, e.g. `Q-12`
QUESTION_SERIES: str = "Q"
QUESTION_ID: re.Pattern[str] = re.compile(r"Q-[1-9][0-9]*")
# The first line of an alert, at the top level, as GitHub draws one only there
ALERT: re.Pattern[str] = re.compile(r"> \[!(CAUTION|WARNING|NOTE)\]\s*")
# An alert indented, in a list or under another block, which GitHub draws as a plain quote
NESTED_ALERT: re.Pattern[str] = re.compile(r"\s+> \[!(?:CAUTION|WARNING|NOTE)\]\s*")
# The line after the alert: the ID in bold, then the question
HEAD: re.Pattern[str] = re.compile(r">\s*\*\*([^*]+)\*\*:?\s*(.*)")
FIELD: re.Pattern[str] = re.compile(r">\s?- ([a-z_]+):\s*(.*)")
SUB: re.Pattern[str] = re.compile(r">\s{2,}- (.*)")
# The fields of an open question, and of a decision
OPEN_FIELDS: tuple[str, ...] = ("owner", "kind", "severity", "quote", "problem", "proposed")
OPEN_REQUIRED: tuple[str, ...] = ("owner", "kind", "severity")
# The evidence, required of every open question once the specifications that exist have it, see EVIDENCE_REQUIRED
EVIDENCE: tuple[str, ...] = ("quote", "problem")
DECISION_REQUIRED: tuple[str, ...] = ("decided_by", "decided_on", "decision")
DECISION_FIELDS: tuple[str, ...] = ("decided_by", "derived_from", "decided_on", "decision")
# Who decided, in place of a Stakeholder, when an agent took the answer from the sources, and nobody has confirmed it yet
AGENT: str = "agent"
# A source of a decision: one link alone, an item of the specification, the backticks of a LanguageItem kept in its label, as they tell it from a
# TraceableItem, or a file elsewhere, at a commit, whose name may hold brackets and parentheses, in pairs, e.g. `app/(shop)/[id].tsx`
SOURCE_ITEM: re.Pattern[str] = re.compile(r"\[(`[^`\]]+`|[^`\]]+)\]")
SOURCE_FILE: re.Pattern[str] = re.compile(r"\[(?:[^\[\]]|\[[^\[\]]*\])+\]\((https?://(?:[^()\s]|\([^()\s]*\))+)\)")
# The address of a file at a commit, e.g. `https://github.com/example/app/blob/<40 hex digits>/src/order.py#L12`; never at a branch, which moves
AT_COMMIT: re.Pattern[str] = re.compile(r"https?://[^/\s]+/\S+/[0-9a-f]{40}/[^#\s]+(?:#\S*)?")
# The alert of an open question by its severity, and that of a decision
ALERT_OF: dict[str, str] = {"high": "CAUTION", "medium": "WARNING", "low": "WARNING"}
DECIDED: str = "NOTE"
# The last reading of an ambiguity, when more are possible than those listed
MORE: str = "…"
# A quote: where it is, an item linked, a step, or both, then its words in double quotes
QUOTE: re.Pattern[str] = re.compile(r'(?P<where>[^"]*?)[,:]?\s*"(?P<words>.+)"\s*')
QUOTE_ITEM: re.Pattern[str] = re.compile(r"\[`?([^`\]]+)`?\]")
# The label of the item that a quote names, its backticks kept, as they tell a LanguageItem from a TraceableItem
QUOTE_LABEL: re.Pattern[str] = re.compile(r"\[(`[^`\]]+`|[^`\]]+)\]")
# A statement of the design, which no item outside `design/` links, named by its ID in backticks, e.g. `` `POS/TableInfo` ``
QUOTE_DESIGN: re.Pattern[str] = re.compile(r"(`[^`]+`)")
# A file outside the specification that a quote names by an inline link, e.g. a deliverable of the hub, `[my-app](../../deliverables/my-app.md)`
QUOTE_FILE: re.Pattern[str] = re.compile(r"\[[^\]]+\]\((?P<path>[^)\s#]+)(?:#[^)\s]*)?\)")
DATE: re.Pattern[str] = re.compile(r"\d{4}-\d{2}-\d{2}")
# Whether an open question must have its evidence, a quote and its problem, and an ambiguity at least two readings: not yet, while the questions
# migrated from the marks of before 0.35 lack some; each missing one is a `todo:` until then
EVIDENCE_REQUIRED: bool = False


@dataclass
class Question:
    """An open question or a decision: its ID, the line of its alert, from 1, the kind of its alert, its question, and its fields, each with the
    items of the list under it, if any."""

    id: str
    line: int
    alert: str
    text: str
    fields: dict[str, str] = field(default_factory=lambda: {})
    lists: dict[str, list[str]] = field(default_factory=lambda: {})
    # The names of the fields written twice, or that are no field of its kind
    unknown: list[str] = field(default_factory=lambda: [])

    @property
    def decided(self) -> bool:
        return self.alert == DECIDED

    def entries(self, name: str) -> list[str]:
        """The value of a field, as one entry, or the items of the list under it, when it has one."""
        listed: list[str] = self.lists.get(name, [])
        value: str = self.fields.get(name, "").strip()
        return listed if listed else [value] if value else []

    @property
    def by_agent(self) -> bool:
        """Whether it is a decision that an agent took from the sources, which nobody has confirmed yet."""
        return self.decided and self.fields.get("decided_by", "").strip() == AGENT

    @property
    def owner(self) -> str | None:
        found: re.Match[str] | None = QUOTE_ITEM.search(self.fields.get("decided_by" if self.decided else "owner", ""))
        return found.group(1) if found is not None else None


def source_faults(question: Question, known: Callable[[str], bool]) -> list[str]:
    """What is wrong with the sources of a decision, a list, each one link: an item, whose label `known` tells, or a file at a commit; a decision of
    an agent has one at least (BR-3)."""
    faults: list[str] = []
    if question.by_agent and not question.entries("derived_from"):
        faults.append(f"is taken by `{AGENT}`, and names no source, `- derived_from:` and a list of them; with none, the question stays open")
    if question.fields.get("derived_from"):
        faults.append("lists its sources under `derived_from`, one link each, also when it has only one")
    for source in question.lists.get("derived_from", []):
        linked: re.Match[str] | None = SOURCE_FILE.fullmatch(source)
        named: re.Match[str] | None = SOURCE_ITEM.fullmatch(source)
        if linked is not None:
            if not AT_COMMIT.fullmatch(linked.group(1)):
                faults.append(f"links a file at a commit, its full hash in the address, not at a branch: {linked.group(1)}")
        elif named is None or not known(named.group(1)):
            faults.append(f"has a source that is no link to a file at a commit, nor to an item of the specification, e.g. `[BR-4]`: `{source[:60]}`")
    return faults


def questions_in(lines: list[str], first: int) -> list[Question]:
    """The open questions and the decisions in the lines, outside fenced blocks, `first` the line number of the first of them: each alert at the top
    level whose next line starts with an ID in bold."""
    found: list[Question] = []
    outside: dict[int, str] = dict(prose(lines))
    index: int = 0
    while index < len(lines):
        alert: re.Match[str] | None = ALERT.fullmatch(lines[index]) if index in outside else None
        head: re.Match[str] | None = HEAD.fullmatch(lines[index + 1]) if alert is not None and index + 1 < len(lines) else None
        if alert is None or head is None:
            index += 1
            continue
        question = Question(head.group(1).strip(), first + index, alert.group(1), head.group(2).strip())
        index += 2
        last: str | None = None
        while index < len(lines) and lines[index].startswith(">"):
            if (sub := SUB.fullmatch(lines[index])) is not None and last is not None:
                question.lists.setdefault(last, []).append(sub.group(1).strip())
            elif (entry := FIELD.fullmatch(lines[index])) is not None:
                name: str = entry.group(1)
                last = name
                allowed: tuple[str, ...] = DECISION_FIELDS if question.decided else OPEN_FIELDS
                if name in question.fields or name not in allowed:
                    question.unknown.append(name)
                question.fields[name] = entry.group(2).strip()
            index += 1
        found.append(question)
    return found


def outside_alerts(lines: list[str]) -> list[str]:
    """The lines with those of each open question and decision blanked, so that a quote is looked for in what the specification says, not in the
    question that quotes it."""
    kept: list[str] = list(lines)
    outside: dict[int, str] = dict(prose(lines))
    index: int = 0
    while index < len(lines):
        if index in outside and ALERT.fullmatch(lines[index]) and index + 1 < len(lines) and HEAD.fullmatch(lines[index + 1]):
            while index < len(lines) and lines[index].startswith(">"):
                kept[index] = ""
                index += 1
            continue
        index += 1
    return kept


def quote_lines(lines: list[str]) -> set[int]:
    """The lines, from 1, of the `quote` of each open question and of the list under it, whose links may name any item of the hub, a deliverable,
    an item of another product or of a project, as the quote goes once the question is decided (ProductDeliverables-BR-2, SpecificationsHub-BR-4)."""
    found: set[int] = set()
    outside: dict[int, str] = dict(prose(lines))
    index: int = 0
    while index < len(lines):
        alert: re.Match[str] | None = ALERT.fullmatch(lines[index]) if index in outside else None
        if alert is None or index + 1 >= len(lines) or not HEAD.fullmatch(lines[index + 1]):
            index += 1
            continue
        index += 2
        last: str | None = None
        while index < len(lines) and lines[index].startswith(">"):
            if (entry := FIELD.fullmatch(lines[index])) is not None:
                last = entry.group(1)
            if last == "quote" and alert.group(1) != DECIDED:
                found.add(index + 1)
            index += 1
    return found


def nested_questions(lines: list[str], first: int) -> list[int]:
    """The lines, from `first`, of the alerts of open questions that are indented, which GitHub does not draw as alerts."""
    outside: dict[int, str] = dict(prose(lines))
    return [
        first + index for index, line in enumerate(lines)
        if index in outside and NESTED_ALERT.fullmatch(line) and index + 1 < len(lines) and HEAD.fullmatch(lines[index + 1].strip())
    ]


def plain(text: str) -> str:
    """Text as it reads, for comparing a quote with what it quotes: the targets of its links, its brackets, backticks, and stars gone, its spaces
    collapsed."""
    text = re.sub(r"\]\([^)\s]*\)", "]", text)
    text = re.sub(r"[\[\]`*]", "", text)
    return " ".join(text.split())


def quote_parts(entry: str) -> tuple[str | None, str] | None:
    """The item that a quote names, if any, and its words; None when it has no words in double quotes."""
    found: re.Match[str] | None = QUOTE.fullmatch(entry.strip())
    if found is None:
        return None
    item: re.Match[str] | None = QUOTE_LABEL.search(found.group("where")) or QUOTE_DESIGN.match(found.group("where").strip())
    return (item.group(1) if item is not None else None), found.group("words")


def is_linked(entry: str) -> bool:
    """Whether a quote starts with the link of its item, or of a file of the hub, or with the ID of a statement of the design in backticks, as
    a statement of a contradiction does."""
    found: re.Match[str] | None = QUOTE.fullmatch(entry.strip())
    return found is not None and found.group("where").strip().startswith(("[", "`"))


def quote_file(entry: str) -> str | None:
    """The path of the file that a quote names by an inline link, as written, if any."""
    found: re.Match[str] | None = QUOTE.fullmatch(entry.strip())
    linked: re.Match[str] | None = QUOTE_FILE.search(found.group("where")) if found is not None else None
    return linked.group("path") if linked is not None else None


def readings(question: Question) -> list[str]:
    """The readings of an ambiguity, the items of the list of its problem, but the last `…`."""
    return [entry for entry in question.lists.get("problem", []) if entry.strip() != MORE]


def highest_question(texts: list[str]) -> int:
    """The highest number of an open question or a decision in the texts, 0 for none."""
    numbers: list[int] = [int(found.group(0)[2:]) for text in texts for found in re.finditer(r"\*\*(Q-[1-9][0-9]*)\*\*", text)]
    return max(numbers, default=0)


# --- the migration of a `// TODO` mark of before 0.35


LIST_START: re.Pattern[str] = re.compile(r"\s*(?:(\d+)\.|[-*])\s+")
PATH_HEADING: re.Pattern[str] = re.compile(r"##\s+(main|[0-9*]+[a-z]+)\b")
CONTRADICTION: re.Pattern[str] = re.compile(r'Statement 1, (?P<a>.+?),? says "(?P<sa>.+?)"; statement 2, (?P<b>.+?),? says "(?P<sb>.+?)";?\s*(?P<rest>.*)', re.DOTALL)
DEFINITION_LINE: re.Pattern[str] = re.compile(r"\[[^\]]+\]:\s+\S+")
# Who answers a mark, not linked, e.g. `(Maxim): `
OWNER: re.Pattern[str] = re.compile(r"\(([^)\[\]]*)\):?\s*")


def step_of(lines: list[str], index: int) -> str | None:
    """The label of the step that a line of a path starts, e.g. `step 4a1` or `step 3`, by the heading of its path; None on another line."""
    number: re.Match[str] | None = LIST_START.match(lines[index])
    if number is None or number.group(1) is None or lines[index].startswith(" "):
        return None
    for above in range(index - 1, -1, -1):
        if lines[above].startswith("#"):
            path: re.Match[str] | None = PATH_HEADING.match(lines[above])
            if path is None:
                return None
            return f"step {number.group(1)}" if path.group(1) == "main" else f"step {path.group(1)}{number.group(1)}"
    return None


def block_of(owner: str | None, kind: str | None, text: str, quote: str | None, number: int) -> list[str]:
    """The lines of an open question migrated from the text after `// TODO`: its question up to its first question mark, the rest its problem;
    the two statements of a contradiction its quotes; a severity `medium`, which its owner sets."""
    question, *proposal = PROPOSED.split(text, maxsplit=1)
    mark: int = question.find("?")
    asked, rest = (question[: mark + 1], question[mark + 1 :]) if mark >= 0 else (question, "")
    lines: list[str] = ["> [!WARNING]", f"> **{QUESTION_SERIES}-{number}**: {asked.strip()}"]
    if owner:
        lines.append(f"> - owner: {owner}")
    if kind:
        lines.append(f"> - kind: {kind}")
    lines.append("> - severity: medium")
    rest = rest.strip()
    two: re.Match[str] | None = CONTRADICTION.match(rest) if kind == "contradiction" else None
    if two is not None:
        lines += ["> - quote:", f'>   - {two.group("a").strip()}: "{two.group("sa")}"', f'>   - {two.group("b").strip()}: "{two.group("sb")}"']
        rest = two.group("rest").strip()
    elif quote:
        lines.append(f"> - quote: {quote}")
    if rest:
        lines.append(f"> - problem: {rest.rstrip('.') if rest.endswith('.') and rest.count('.') == 1 else rest}")
    if proposal and proposal[0].strip():
        lines.append(f"> - proposed: {proposal[0].strip()}")
    return lines


def end_of_section(lines: list[str], index: int) -> int:
    """Where a block goes after the section of a line: before the next heading, or before the link definitions at the end of the file."""
    end: int = next((at for at in range(index + 1, len(lines)) if lines[at].startswith("#")), len(lines))
    while end > index + 1 and (not lines[end - 1].strip() or DEFINITION_LINE.match(lines[end - 1])):
        end -= 1
    return end


def migrate_text(text: str, start: int) -> tuple[str, int]:
    """A file with each `// TODO` mark written as an open question, numbered from `start`, outside fenced blocks and code spans; the text and the
    next number. A mark on a line of its own takes its place; one at the end of a step, a bullet, a paragraph, or a row of a table goes after
    the section, after its fields, with what it ends as its quote, but a row of a table."""
    lines: list[str] = text.split("\n")
    outside: set[int] = {index for index, _ in prose(lines)}
    inserts: list[tuple[int, list[str]]] = []
    number: int = start
    for index in range(len(lines)):
        line: str = lines[index]
        if index not in outside or TODO not in re.sub(r"`[^`]*`", "", line):
            continue
        at: int = line.index(TODO)
        before: str = line[:at].rstrip()
        parts: list[str] = line[at:].split(TODO)[1:]
        blocks: list[list[str]] = []
        for part in parts:
            body: str = part.strip(" :")
            who: re.Match[str] | None = WHO.match(body)
            paren: re.Match[str] | None = OWNER.match(body)
            owner: str | None = f"[{who.group(1)}]" if who is not None else paren.group(1) if paren is not None else None
            rest: str = body[who.end() :] if who is not None else body[paren.end() :] if paren is not None else body
            kind_match: re.Match[str] | None = re.match(r"(contradiction|ambiguity|vagueness|gap):\s*", rest)
            kind: str | None = kind_match.group(1) if kind_match is not None else None
            rest = rest[kind_match.end() :] if kind_match is not None else rest
            quote: str | None = None
            if before.strip() and not before.lstrip().startswith("|"):
                words: str = LIST_START.sub("", before, count=1).strip()
                step: str | None = step_of(lines, index)
                quote = f'{step}, "{words}"' if step else f'"{words}"'
            blocks.append(block_of(owner, kind, rest, quote, number))
            number += 1
        if not before.strip() and not line.startswith(" "):
            # A mark on a line of its own: the questions in its place
            lines[index] = "\n\n".join("\n".join(block) for block in blocks)
            continue
        lines[index] = before
        where: int = end_of_section(lines, index)
        inserts += [(where, block) for block in blocks]
    for where, block in sorted(inserts, key=lambda insert: insert[0], reverse=True):
        lines[where:where] = ["", *block, ""] if where < len(lines) else ["", *block]
    result: str = "\n".join(lines)
    # A question in place of a mark of its own line stands apart, with blank lines around it
    result = re.sub(r"([^\n])\n(> \[!WARNING\])", r"\1\n\n\2", result)
    result = re.sub(r"(\n> [^\n]*)\n(?!>|\n)", r"\1\n\n", result)
    return re.sub(r"\n{3,}", "\n\n", result), number


def migrate_folder(folder: Path, skip: set[str]) -> tuple[int, int]:
    """Each `// TODO` mark in the Markdown files of a product or a project written as an open question, numbered after the highest that it holds,
    the files in their order, the generated ones and those of `skip`, such as `issues/`, left out; how many files and marks."""
    files: list[Path] = sorted(
        path for path in folder.rglob("*.md")
        if not any(part.startswith(".") for part in path.relative_to(folder).parts)
        and not any(part in skip for part in path.relative_to(folder).parts) and path.name not in (".overview.md", "deliverables.md")
    )
    texts: dict[Path, str] = {path: path.read_text(encoding="utf-8") for path in files}
    number: int = highest_question(list(texts.values())) + 1
    first: int = number
    changed: int = 0
    for path, text in texts.items():
        if TODO not in text:
            continue
        new, number = migrate_text(text.replace("\r\n", "\n"), number)
        if new != text.replace("\r\n", "\n"):
            # The ends of its lines kept, as git may have checked it out with CRLF
            path.write_text(new, encoding="utf-8", newline="\r\n" if "\r\n" in text else "\n")
            changed += 1
    return changed, number - first
