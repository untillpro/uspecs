"""Markdown: the files of a specification parsed into headings, bullets, and links, and the tables written."""

from __future__ import annotations

import re
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path

HEADING: re.Pattern[str] = re.compile(r"(#{1,6})\s+(.*?)\s*")
DEFINITION: re.Pattern[str] = re.compile(r"\[([^\]]+)\]:\s+(\S+)")
# The label of a link; not the kind of a GitHub alert, `[!WARNING]`
LABEL: re.Pattern[str] = re.compile(r"\[(?!!)(`[^`\]]+`|[^\]\[`]+)\](?![(\[:])")
INLINE_LINK: re.Pattern[str] = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
LINK_LIST: re.Pattern[str] = re.compile(r"\[[^\]]+\](?:, \[[^\]]+\])*")
TRAILING_LINKS: re.Pattern[str] = re.compile(r"(.*?) \((\[[^\]]+\](?:, \[[^\]]+\])*)\)")
# A field, `- name: value`; the lifecycle of an Entity is the one field whose name has a field of its own, `- transitions of status:`
FIELD_LINE: re.Pattern[str] = re.compile(r"- (?:transitions of )?[a-z_]+:(?: .*)?")
FIELD_TEXT: re.Pattern[str] = re.compile(r"((?:transitions of )?[a-z_]+):(?: (.*))?")
# A line that does not continue a paragraph: a list, a heading, a fence, a table, a quote, such as an open question, or a `// TODO` mark
NOT_PROSE: re.Pattern[str] = re.compile(r"\s*(?:[-*]|\d+\.) |#|```|\||//|>")
BULLET: re.Pattern[str] = re.compile(r"( *)- (.*)")
# A line of frontmatter, `key: value`, at any indentation, the value without its quotes
FRONTMATTER_LINE: re.Pattern[str] = re.compile(r"\s*([A-Za-z_-]+):\s*[\"']?(.*?)[\"']?\s*")


@dataclass
class Section:
    """A heading and the lines up to the next heading."""

    level: int
    title: str
    line: int
    anchor: str
    start: int
    end: int


@dataclass
class Doc:
    """A Markdown file, without the link definitions at its end."""

    path: Path
    lines: list[str]
    defs: dict[str, str]
    sections: list[Section]
    labels: list[tuple[str, int]]
    links: list[tuple[str, int]]
    # The keys and values of the frontmatter at its top, between two `---` lines, if any
    frontmatter: dict[str, str] = field(default_factory=lambda: {})


def frontmatter(lines: list[str]) -> dict[str, str] | None:
    """The keys and values of the frontmatter that a file starts with, between two `---` lines, a nested key by its own name; None when it has none."""
    if not lines or lines[0].strip() != "---":
        return None
    found: dict[str, str] = {}
    for line in lines[1:]:
        if line.strip() == "---":
            return found
        if (entry := FRONTMATTER_LINE.fullmatch(line)) is not None and entry.group(2):
            found[entry.group(1)] = entry.group(2)
    return None


def only_version(lines: list[str]) -> bool | None:
    """Whether the frontmatter that a file starts with has the version of the format at most, no other key, list, or comment on a line of its own;
    None when it has none."""
    if frontmatter(lines) is None:
        return None
    end: int = next(at for at, line in enumerate(lines) if at and line.strip() == "---")
    return all(not line.strip() or line.strip().startswith("specshub:") for line in lines[1:end])


@dataclass
class Bullet:
    text: str
    line: int
    children: list[Bullet] = field(default_factory=lambda: [])


def slug(title: str) -> str:
    """The anchor GitHub gives a heading, before duplicates are numbered."""
    text: str = re.sub(r"\[`?([^`\]]+)`?\]", r"\1", title).lower()
    text = re.sub(r"[^\w\- ]", "", text)
    return text.replace(" ", "-")


def prose(lines: list[str]) -> list[tuple[int, str]]:
    """The lines outside fenced code blocks, with their indexes."""
    result: list[tuple[int, str]] = []
    in_fence: bool = False
    for index, line in enumerate(lines):
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
        elif not in_fence:
            result.append((index, line))
    return result


def parse_doc(path: Path) -> Doc:
    raw: list[str] = path.read_text(encoding="utf-8").splitlines()
    end: int = len(raw)
    while end > 0 and not raw[end - 1].strip():
        end -= 1
    defs: dict[str, str] = {}
    while end > 0 and (definition := DEFINITION.fullmatch(raw[end - 1].strip())):
        defs[definition.group(1)] = definition.group(2)
        end -= 1
    defs = dict(reversed(list(defs.items())))
    while end > 0 and not raw[end - 1].strip():
        end -= 1
    lines: list[str] = raw[:end]
    headings: list[tuple[int, int, str]] = []
    links: list[tuple[str, int]] = []
    for index, line in prose(lines):
        if heading := HEADING.fullmatch(line):
            headings.append((index, len(heading.group(1)), heading.group(2)))
        links.extend((target, index + 1) for target in INLINE_LINK.findall(line))
    labels: list[tuple[str, int]] = [(label, index + 1) for index, line in prose(lines) for label in LABEL.findall(line)]
    seen: Counter[str] = Counter()
    sections: list[Section] = []
    for position, (index, level, title) in enumerate(headings):
        base: str = slug(title)
        anchor: str = base if seen[base] == 0 else f"{base}-{seen[base]}"
        seen[base] += 1
        next_index: int = headings[position + 1][0] if position + 1 < len(headings) else len(lines)
        sections.append(Section(level, title, index + 1, anchor, index + 1, next_index))
    return Doc(path, lines, defs, sections, labels, links, frontmatter(lines) or {})


def parse_bullets(lines: list[str], start: int, end: int) -> tuple[list[Bullet], int]:
    """Parse the bullet list that starts at lines[start], up to the first line that is not a bullet; return it and the index after it."""
    roots: list[Bullet] = []
    stack: list[tuple[int, Bullet]] = []
    index: int = start
    while index < end and (match := BULLET.fullmatch(lines[index])):
        indent: int = len(match.group(1))
        bullet = Bullet(match.group(2).strip(), index + 1)
        while stack and stack[-1][0] >= indent:
            stack.pop()
        (stack[-1][1].children if stack else roots).append(bullet)
        stack.append((indent, bullet))
        index += 1
    return roots, index


def first_paragraph(doc: Doc, start: int, end: int) -> tuple[str, int]:
    """The paragraph of plain text that starts lines[start:end] after blank lines, on one line, and the index after it."""
    index: int = start
    while index < end and not doc.lines[index].strip():
        index += 1
    paragraph: list[str] = []
    while index < end and doc.lines[index].strip() and not NOT_PROSE.match(doc.lines[index]):
        paragraph.append(doc.lines[index].strip())
        index += 1
    return " ".join(paragraph), index


def item_head(doc: Doc, section: Section) -> tuple[str, list[Bullet], int]:
    """The description right after a heading, the field bullets after it, and the index after them."""
    description, index = first_paragraph(doc, section.start, section.end)
    after: int = index
    while index < section.end and not doc.lines[index].strip():
        index += 1
    if index < section.end and FIELD_LINE.fullmatch(doc.lines[index]):
        bullets, after = parse_bullets(doc.lines, index, section.end)
        return description, bullets, after
    return description, [], after


def table(headers: list[str], rows: list[list[str]]) -> list[str]:
    """A Markdown table whose columns line up."""
    cells: list[list[str]] = [headers, *[[cell.replace("|", "\\|") for cell in row] for row in rows]]
    widths: list[int] = [max(len(row[column]) for row in cells) for column in range(len(headers))]

    def render(row: list[str]) -> str:
        return "| " + " | ".join(cell.ljust(widths[column]) for column, cell in enumerate(row)) + " |"

    return [render(headers), "| " + " | ".join("-" * width for width in widths) + " |", *[render(row) for row in cells[1:]]]


def natural(text: str) -> list[tuple[int, str]]:
    """A key that sorts IDs by their numbers, so that G-2 comes before G-10."""
    return [(int(part), "") if part.isdigit() else (-1, part) for part in re.split(r"(\d+)", text)]


def description(doc: Doc) -> str:
    """What a file says of itself: the paragraph right after its `#` title, before anything else; empty when it has none."""
    if not doc.sections or doc.sections[0].level != 1:
        return ""
    title: Section = doc.sections[0]
    return first_paragraph(doc, title.start, title.end)[0]


def first_sentence(text: str) -> str:
    """The first sentence of a paragraph, as an entry of a list shows it: without its full stop, and lowercase when it starts with a plain word."""
    match: re.Match[str] | None = re.match(r"(.+?)\.(?:\s|$)", text)
    sentence: str = match.group(1) if match is not None else text.rstrip(".")
    if len(sentence) > 1 and sentence[0].isupper() and sentence[1].islower():
        sentence = sentence[0].lower() + sentence[1:]
    return sentence


def feature_title(path: Path) -> str:
    """The name of the Feature of a `.feature` file, from its `Feature:` line; empty when it has none."""
    for line in path.read_text(encoding="utf-8").splitlines():
        if match := re.match(r"\s*Feature:\s*(.+)", line):
            return match.group(1).strip()
    return ""


def readme_title(path: Path) -> str | None:
    """The `#` title of a Markdown file, if it has one."""
    if not path.is_file():
        return None
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("# "):
            return line[2:].strip()
    return None


def realign(lines: list[str]) -> list[str]:
    """The lines with each Markdown table in them lined up again, after cells of it changed."""
    result: list[str] = []
    rows: list[str] = []
    for line in [*lines, ""]:
        if line.startswith("|"):
            rows.append(line)
            continue
        if len(rows) > 2:
            cells: list[list[str]] = [table_cells(row) for row in rows]
            result += table(cells[0], cells[2:])
        else:
            result += rows
        rows = []
        result.append(line)
    return result[:-1]


def table_cells(line: str) -> list[str]:
    """The cells of a row of a Markdown table, with the escaped `|` in them unescaped."""
    cells: list[str] = re.split(r"(?<!\\)\|", line.strip().strip("|"))
    return [cell.strip().replace("\\|", "|") for cell in cells]
