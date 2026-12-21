"""The identifiers in the text of a specification (BR-8): each says whose it is. An item is its link, `[UC-4]`; a part of a source names the
link of its source, `[PAY-SPEC], AUTH-03` or `AUTH-03 of [PAY-SPEC]`, in its line; an identifier of the form of an ID of an item names one."""

from __future__ import annotations

import re
from collections.abc import Iterator
from functools import cached_property

from .checks_questions import QuestionChecks
from .format import ORIGINS, PREFIXES
from .items import Item
from .md import LABEL, Doc, prose

# A word of the form of the ID of an item: of a series, `UC-4`, `R-UX-1`, `AR-1-1`, `UC-4-R4`, and of a rule or a grant, `Order-BR-2`, `Web-CG-1`
ITEM_ID: re.Pattern[str] = re.compile(
    rf"(?<![\w/.#-])(?:[A-Z][A-Za-z0-9]*-)?(?:{'|'.join(PREFIXES.values())}|CG)(?:-[A-Z][A-Z0-9]*)*-[0-9]+(?:-R?[0-9]+)?(?![\w-])"
)
# A word of the form of a part of a source that an upstream names, e.g. `AUTH-03`
PART: re.Pattern[str] = re.compile(r"(?<![\w/.#-])[A-Z][A-Z0-9]*-[0-9]+(?![\w-])")
# What a mention is not read in: code, the targets and the labels of links, which keep their places, as a word is found by its place
HIDDEN: re.Pattern[str] = re.compile(r"`[^`]*`|\[[^\]]*\](?:\([^)]*\))?")
UPSTREAM_PART: re.Pattern[str] = re.compile(r"\s*- part:")
HEADING: re.Pattern[str] = re.compile(r"#{1,6} ")


class IdentifierChecks(QuestionChecks):
    """The identifiers in the text of a specification, each a link, or after the link of its source."""

    @cached_property
    def source_parts(self) -> dict[str, set[str]]:
        """The parts that the upstreams name, each word of the form of a part, by the IDs of the sources that have it."""
        found: dict[str, set[str]] = {}
        for item in self.items:
            for upstream in item.upstreams:
                for word in PART.findall(upstream.part or "") + ITEM_ID.findall(upstream.part or ""):
                    found.setdefault(word, set()).add(upstream.id)
        return found

    def origins_in(self, line: str) -> set[str]:
        """The IDs of the origins that a line links."""
        named: list[Item | None] = [self.resolve(label) for label in LABEL.findall(line)]
        return {item.id for item in named if item is not None and item.kind in ORIGINS}

    def words(self, doc: Doc) -> Iterator[tuple[int, str, str]]:
        """Each word of the form of an ID or of a part in the prose of a file: its line, the text of its line, and the word; code, links,
        headings, and the parts of the upstreams aside."""
        for index, line in prose(doc.lines):
            if HEADING.match(line) or UPSTREAM_PART.match(line):
                continue
            plain: str = HIDDEN.sub(lambda found: " " * len(found.group(0)), line)
            seen: set[int] = set()
            for pattern in (ITEM_ID, PART):
                for found in pattern.finditer(plain):
                    if found.start() not in seen:
                        seen.add(found.start())
                        yield index + 1, line, found.group(0)

    def check_identifiers(self, doc: Doc) -> None:
        """A known item written bare, a part of a source whose line does not link its source, and a word of the form of the ID of an item that
        names none, in a line that links no origin; the file of an origin, which names itself and lists its own parts, and the files that the
        checker writes, aside."""
        if doc.path.name.startswith(".") or self.root not in doc.path.parents:
            return
        own: set[str] = {item.id for item in self.items if item.file == doc.path and item.kind in ORIGINS}
        for number, line, word in self.words(doc):
            sources: set[str] = self.source_parts.get(word, set())
            if word in own or sources & own:
                continue
            linked: set[str] = self.origins_in(line)
            if sources & linked:
                continue
            if self.resolve(word) is not None:
                self.error(doc.path, number, "BR-8", f"{word} is an item, and a mention of it is its link, `[{word}]`")
            elif sources:
                source: str = sorted(sources)[0]
                self.error(doc.path, number, "BR-8", f"{word} is a part of [{source}], and names it by its link, `[{source}], {word}` or `{word} of [{source}]`")
            elif ITEM_ID.fullmatch(word) and not linked:
                self.error(
                    doc.path, number, "BR-8",
                    f"{word} has the form of the ID of an item, and names none: link the item it means, name its source by its link, "
                    f"`[<source>], {word}`, or write it in backticks as an example",
                )
