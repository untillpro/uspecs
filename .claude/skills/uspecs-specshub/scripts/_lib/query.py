"""What the agent reads of a specification, in one call: its index, its folders of items and their groups, and their rows a part at a time, the
items that a search matches, and items with what they link and what links them."""

from __future__ import annotations

import re
from dataclasses import dataclass
from pathlib import Path

from .fix import Fixer
from .format import COMPONENT_KINDS, GENERATED, index_name, LEGACY, STATUS, TYPE_WORDS, WHEN
from .items import Group, Index, Item, field_value, group_path
from .md import Doc, feature_title, natural

# The rows of an index that `uspecs.py index <path>` prints at a time; `--page` turns the pages
PAGE_ROWS: int = 100
# The path of the items of a folder in no group, for `uspecs.py index <folder>/ungrouped`
UNGROUPED_PATH: str = "ungrouped"
# A label in the text of an item, e.g. [`POSUser`] or [BR-1], printed as its ID in a name
LINKED: re.Pattern[str] = re.compile(r"\[`?([^`\]]+)`?\]")
# The longest name that a line of uspecs.py find or uspecs.py show prints, the text of a step being its name
NAME_WIDTH: int = 80


# --- the items of a specification, for uspecs.py find and uspecs.py show


@dataclass
class Span:
    """The lines of a file that an item is written in, from its heading or its line, both 1-based and inclusive."""

    item: Item
    start: int
    end: int


class Query:
    """The items of a loaded specification, with the lines they are written in, and their links out and in."""

    def __init__(self, prd: Fixer) -> None:
        self.prd: Fixer = prd
        self.docs: dict[Path, Doc] = {doc.path: doc for doc in prd.docs}
        self.lines: dict[Path, list[str]] = {path: doc.lines for path, doc in self.docs.items()}
        self.spans: dict[Path, list[Span]] = {}
        self.generated: dict[Path, list[tuple[int, int]]] = {}
        items: list[Item] = [*([prd.product] if prd.product is not None else []), *prd.items]
        for item in items:
            if item.file not in self.lines:
                self.lines[item.file] = item.file.read_text(encoding="utf-8").splitlines() if item.file.is_file() else []
        # The sections that the checker writes are in the indexes only; a use case has its own `## Requirements`, and an element its `## Rules`
        for path, doc in self.docs.items():
            self.generated[path] = [
                (section.line, self.section_end(doc, section.line, section.level))
                for section in doc.sections
                if path.name == index_name() and section.level == 2 and section.title in GENERATED | LEGACY
            ]
        for item in items:
            self.spans.setdefault(item.file, []).append(Span(item, self.start_of(item), self.end_of(item)))
        self.linked_by: dict[int, list[Item]] = {}
        for path, doc in self.docs.items():
            for label, line in doc.labels:
                source: Item | None = self.innermost(path, line)
                if source is not None and self.authored(path, line):
                    self.link(source, self.prd.resolve(label))
        # The upstreams of a Scenario are its tags, not labels
        for item in self.prd.items:
            for upstream in item.upstreams:
                self.link(item, self.prd.by_qid.get(upstream.id))

    def link(self, source: Item, target: Item | None) -> None:
        if target is None or target is source:
            return
        sources: list[Item] = self.linked_by.setdefault(id(target), [])
        if source not in sources:
            sources.append(source)

    def start_of(self, item: Item) -> int:
        """The first line of an item: its heading or its line, or, in a .feature file, the tags above it."""
        lines: list[str] = self.lines[item.file]
        start: int = item.line
        while item.file.suffix == ".feature" and start > 1 and lines[start - 2].strip().startswith("@"):
            start -= 1
        return start

    def section_end(self, doc: Doc, line: int, level: int) -> int:
        """The last line of the section whose heading is at a line: before the next heading of its level or above, or the last line of the file."""
        return next((section.line - 1 for section in doc.sections if section.line > line and section.level <= level), len(doc.lines))

    def end_of(self, item: Item) -> int:
        lines: list[str] = self.lines[item.file]
        doc: Doc | None = self.docs.get(item.file)
        heading = next((section for section in doc.sections if section.line == item.line), None) if doc is not None else None
        if doc is not None and heading is not None:
            return self.section_end(doc, item.line, heading.level)
        if item.kind in ("ActionStep", "ReferenceStep"):
            end: int = item.line
            while end < len(lines) and lines[end].strip() and lines[end][:1].isspace():
                end += 1
            return end
        later: list[int] = [other.line for other in self.prd.items if other.file == item.file and other.line > item.line]
        end = min(later) - 1 if later else len(lines)
        # In a .feature file, the tags before the next Scenario are its own
        while end > item.line and (not lines[end - 1].strip() or lines[end - 1].strip().startswith("@")):
            end -= 1
        return end

    def authored(self, path: Path, line: int) -> bool:
        """Whether a line is written by the author, not in a section that the checker writes."""
        return not any(start <= line <= end for start, end in self.generated.get(path, []))

    def innermost(self, path: Path, line: int) -> Item | None:
        """The item that a line of a file is in, the innermost one, such as a step in a path in a use case."""
        best: Span | None = None
        for span in self.spans.get(path, []):
            if span.start <= line <= span.end and (best is None or span.start >= best.start):
                best = span
        return best.item if best is not None else None

    def describe(self, item: Item) -> str:
        """An item on one line: its qualified ID, its name, its links as their text and cut to a width, and its file."""
        name: str = LINKED.sub(r"\1", item.name or "")
        if len(name) > NAME_WIDTH:
            name = name[: NAME_WIDTH - 3] + "..."
        qid: str = item.qid or item.kind
        return f"{qid}{', ' + name if name else ''}, {self.prd.rel(item.file)}"

    def find_item(self, wanted: str) -> Item | None:
        if self.prd.product is not None and wanted in (self.prd.product.id, self.prd.product.qid):
            return self.prd.product
        found: Item | None = self.prd.by_qid.get(wanted) or self.prd.qualified.get(wanted)
        if found is not None:
            return found
        matches: list[Item] = [item for item in self.prd.items if item.id == wanted]
        return matches[0] if len(matches) == 1 else None

    def links_out(self, span: Span) -> list[Item]:
        doc: Doc | None = self.docs.get(span.item.file)
        result: list[Item] = []
        for label, line in doc.labels if doc is not None else []:
            if span.start <= line <= span.end and self.authored(span.item.file, line):
                target: Item | None = self.prd.resolve(label)
                if target is not None and target is not span.item and target not in result:
                    result.append(target)
        for upstream in span.item.upstreams:
            found: Item | None = self.prd.by_qid.get(upstream.id)
            if found is not None and found is not span.item and found not in result:
                result.append(found)
        return result

    def show(self, wanted: list[str]) -> tuple[str, list[str]]:
        """Each item as written, with what it links and what links it, and the IDs that name no item."""
        out: list[str] = []
        missing: list[str] = []
        for name in wanted:
            item: Item | None = self.find_item(name)
            span: Span | None = next((span for span in self.spans.get(item.file, []) if span.item is item), None) if item is not None else None
            if item is None or span is None:
                missing.append(name)
                continue
            owner: Item | None = item.path if item.kind in ("ActionStep", "ReferenceStep") else item.uc or item.element
            where: str = f"{self.prd.rel(item.file)}:{span.start}-{span.end}" + (f", in {self.describe(owner).rsplit(', ', 1)[0]}" if owner is not None else "")
            body: list[str] = [
                text for number, text in enumerate(self.lines[item.file][span.start - 1 : span.end], span.start) if self.authored(item.file, number)
            ]
            while body and not body[-1].strip():
                body.pop()
            links: list[Item] = self.links_out(span)
            sources: list[Item] = self.linked_by.get(id(item), [])
            out += [f"--- {item.qid}: {where}", "", *body, ""]
            out.append("Links: " + ("; ".join(self.describe(target) for target in links) or "none"))
            out += ["Linked by: " + ("; ".join(self.describe(source) for source in sources) or "none"), ""]
        return "\n".join(out).rstrip() + "\n" if out else "", missing

    def find(self, words: str) -> str:
        """The items whose text has the words, case aside, one line each, with the first line that matches."""
        phrase: str = words.lower()
        out: list[str] = []
        seen: set[int] = set()
        for path in sorted(self.lines, key=lambda path: self.prd.rel(path)):
            for number, text in enumerate(self.lines[path], 1):
                if phrase not in text.lower() or not self.authored(path, number):
                    continue
                item: Item | None = self.innermost(path, number)
                key: int = id(item) if item is not None else hash((path, number))
                if key in seen:
                    continue
                seen.add(key)
                head: str = f"{self.describe(item).rsplit(', ', 1)[0]} -- " if item is not None else ""
                out.append(f"{head}{self.prd.rel(path)}:{number}: {text.strip()}")
        out.append(f"{len(out)} items")
        return "\n".join(out) + "\n"

    # --- the index: the folders of items and their groups, and their rows a part at a time, so that an agent reads an index of any size

    def grouped(self) -> list[tuple[str, Index]]:
        """The indexes of the folders of items, each by the path of its folder in the specification, e.g. `normative`, `contexts/payment/uc`."""
        found: list[tuple[str, Index]] = [(self.prd.rel(index.doc.path.parent), index) for index in self.prd.indexes if index.grouped]
        return sorted(found, key=lambda pair: natural(pair[0]))

    def index_tree(self) -> str:
        """Every folder of items, with how many items it holds, and its groups, each by the path that `uspecs.py index` takes, its header, and its count."""

        def count(group: Group) -> int:
            return len(group.keys) + sum(count(inner) for inner in group.groups)

        out: list[str] = []

        def walk(groups: list[Group], parent: str, depth: int) -> None:
            for group in groups:
                path: str = f"{parent}/{group_path(group.heading)}"
                out.append(f"{'  ' * depth}{path}  {group.heading.lstrip('#').strip()}  {count(group)}")
                walk(group.groups, path, depth + 1)

        folders: list[tuple[str, Index]] = self.grouped()
        for path, index in folders:
            total: int = len(index.items) + len(index.features)
            placed: int = sum(count(group) for group in index.groups)
            out.append(f"{path}/  {total} items" + (f", {total - placed} in no group, {path}/{UNGROUPED_PATH}" if index.groups else ""))
            walk(index.groups, path, 1)
        out.append(f"{len(folders)} folders of items; uspecs.py index <path> lists the rows of one, or of a group")
        return "\n".join(out) + "\n"

    def index_rows(self, wanted: str, page: int) -> str | None:
        """The rows of a folder of items, of one of its groups, or of its items in no group, `<folder>/ungrouped`, one line per item: its ID, its
        type, its status, its file, and its name, and of a component when to choose it; a page of PAGE_ROWS rows at a time. None when the path names no folder of items or group."""
        folders: list[tuple[str, Index]] = self.grouped()
        wanted = wanted.strip("/")
        match: tuple[str, Index] | None = max(
            ((path, index) for path, index in folders if wanted == path or wanted.startswith(f"{path}/")), key=lambda pair: len(pair[0]), default=None
        )
        if match is None:
            return None
        folder, index = match
        rest: list[str] = [part for part in wanted[len(folder) :].split("/") if part]
        sections: list[tuple[str, list[str]]] = []

        def collect(group: Group, path: str) -> None:
            sections.append((f"{path}  {group.heading.lstrip('#').strip()}", group.keys))
            for inner in group.groups:
                collect(inner, f"{path}/{group_path(inner.heading)}")

        placed: set[str] = set()

        def gather(groups: list[Group]) -> None:
            for group in groups:
                placed.update(group.keys)
                gather(group.groups)

        gather(index.groups)
        everything: list[str] = [*(item.qid or item.id for item in index.items), *(path.name for path in index.features)]
        if not rest or rest == [UNGROUPED_PATH]:
            sections.append((f"{folder}/{UNGROUPED_PATH}" if index.groups else folder, [key for key in everything if key not in placed]))
        if not rest:
            for group in index.groups:
                collect(group, f"{folder}/{group_path(group.heading)}")
        elif rest != [UNGROUPED_PATH]:
            groups: list[Group] = index.groups
            found: Group | None = None
            path: str = folder
            for part in rest:
                found = next((group for group in groups if group_path(group.heading) == part), None)
                if found is None:
                    return None
                path, groups = f"{path}/{part}", found.groups
            if found is not None:
                collect(found, path)
        return self.rows_page(index, sections, page)

    def rows_page(self, index: Index, sections: list[tuple[str, list[str]]], page: int) -> str:
        """The rows of the sections of an index on one page, each section by its path and header where its rows start, then the count and the pages."""
        items: dict[str, Item] = {item.qid or item.id: item for item in index.items}
        features: dict[str, Path] = {path.name: path for path in index.features}
        rows: list[tuple[str, list[str]]] = []
        for title, keys in sections:
            for key in sorted(keys, key=natural):
                if (item := items.get(key)) is not None:
                    kind: str = (
                        (field_value(item, "type") or "") if item.kind == "ModelElement" else "Use case" if item.kind == "UC" else TYPE_WORDS.get(item.kind, item.kind)
                    )
                    name: str = item.name or item.description[:80]
                    if item.kind in COMPONENT_KINDS and (when := field_value(item, WHEN)):
                        name = f"{name}  {WHEN}: {when}"
                    rows.append((title, [item.qid or item.id, kind, field_value(item, STATUS) or "", self.prd.rel(item.file), name]))
                elif (feature := features.get(key)) is not None:
                    rows.append((title, [key, TYPE_WORDS["Feature"], "", self.prd.rel(feature), feature_title(feature)]))
        pages: int = max(1, -(-len(rows) // PAGE_ROWS))
        page = min(page, pages)
        shown: list[tuple[str, list[str]]] = rows[(page - 1) * PAGE_ROWS : page * PAGE_ROWS]
        widths: list[int] = [max((len(cells[column]) for _, cells in shown), default=0) for column in range(4)]
        out: list[str] = []
        current: str | None = None
        for title, cells in shown:
            if len(sections) > 1 and title != current:
                out.append(f"-- {title}")
                current = title
            out.append("  ".join(cell.ljust(widths[column]) for column, cell in enumerate(cells[:4])) + "  " + cells[4])
        more: str = f"; page {page} of {pages}" + (f", --page {page + 1} for more" if page < pages else "") if pages > 1 else ""
        out.append(f"{len(rows)} items{more}")
        return "\n".join(out) + "\n"
