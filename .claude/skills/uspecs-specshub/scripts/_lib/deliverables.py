"""The deliverables of a hub, and the ProductDeliverables of a product, `deliverables.md`: their files, and the checks of their rules."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path

from .md import Bullet, Doc, Section, first_paragraph, parse_bullets, parse_doc, prose
from .flows import MAX_LABEL_ITEMS, flowchart, label_items
from .format import TODO
from .project import KEBAB, LINK, Reporter

DELIVERABLE_BULLETS: list[str] = ["kind", "delivered", "built_from", "built_by", "builds"]
DELIVERABLE_REQUIRED: frozenset[str] = frozenset({"kind", "delivered", "built_from"})
DELIVERABLES_TITLE: str = "Deliverables"
OVERVIEW: str = "Overview"
LIBRARY: str = "library"
# The classes of the nodes of a flow of a product, the layers of ArchiMate
CLASSES: frozenset[str] = frozenset({"business", "application", "technology", "external"})
FIELD: re.Pattern[str] = re.compile(r"([a-z_]+): ?(.*)")


@dataclass
class ProductFacts:
    """What the checks of a hub need of a product specification: its actors, its external systems, the links of its files, and its channels."""

    folder: Path
    actors: set[str]
    externals: set[str]
    links: list[tuple[Path, int, str]] = field(default_factory=lambda: [])
    channels: set[str] = field(default_factory=lambda: set[str]())


@dataclass
class Deliverable:
    """A file of the deliverables of a hub."""

    file: Path
    id: str
    kind: str
    built_from: list[tuple[str, int]]
    doc: Doc | None = None
    built_by: tuple[str, int] | None = None


def read_deliverable(file: Path, report: Reporter, kinds: frozenset[str]) -> Deliverable:
    doc: Doc = parse_doc(file)
    deliverable = Deliverable(file, file.stem, "", [], doc)
    title: Section | None = doc.sections[0] if doc.sections and doc.sections[0].level == 1 else None
    if not KEBAB.fullmatch(file.stem):
        report.error(file, 1, "Deliverable-BR-1", f"the ID of a deliverable is in kebab-case, e.g. `order-server`: {file.stem}")
    if title is None or title.title != file.stem:
        report.error(file, 1, "Deliverable-BR-1", f"its title is its ID, `# {file.stem}`")
        if title is None:
            return deliverable
    description, index = first_paragraph(doc, title.start, title.end)
    if not description:
        report.error(file, title.line, "Deliverable-BR-1", "its description follows its title: what it is for")
    while index < title.end and not doc.lines[index].strip():
        index += 1
    bullets: dict[str, Bullet] = {}
    after: int = index
    if index < title.end and doc.lines[index].startswith("- "):
        listed, after = parse_bullets(doc.lines, index, title.end)
        for bullet in listed:
            match = FIELD.fullmatch(bullet.text)
            if match is None or match.group(1) not in DELIVERABLE_BULLETS:
                report.error(file, bullet.line, "Deliverable-BR-1", f"a bullet of a deliverable is one of {', '.join(DELIVERABLE_BULLETS)}: {bullet.text}")
            else:
                bullets[match.group(1)] = bullet
    for name in [name for name in DELIVERABLE_BULLETS if name in DELIVERABLE_REQUIRED and name not in bullets]:
        report.error(file, title.line, "Deliverable-BR-1", f"no `- {name}:`")
    if any(line.strip() for line in doc.lines[after:]) or len(doc.sections) > 1:
        report.error(file, after + 1, "Deliverable-BR-1", "a deliverable has its description and its bullets alone")
    if kind := bullets.get("kind"):
        deliverable.kind = kind.text.partition(":")[2].strip()
        if deliverable.kind not in kinds:
            report.error(file, kind.line, "Deliverable-BR-1", f"`kind` is one of {', '.join(sorted(kinds))}: {deliverable.kind}")
    if built := bullets.get("built_from"):
        value: str = built.text.partition(":")[2].strip()
        for part in (part.strip() for part in value.split(",")):
            link = LINK.fullmatch(part)
            if link is None:
                report.error(file, built.line, "Deliverable-BR-1", f"each project of `built_from` is linked to its file: {part}")
            else:
                deliverable.built_from.append((link.group(2), built.line))
    if by := bullets.get("built_by"):
        value = by.text.partition(":")[2].strip()
        link = LINK.fullmatch(value)
        if link is None:
            report.error(file, by.line, "Deliverable-BR-1", f"`built_by` is one project, linked to its file: {value}")
        else:
            deliverable.built_by = (link.group(2), by.line)
    return deliverable


def check_deliverable(deliverable: Deliverable, report: Reporter, projects: set[Path]) -> None:
    """Each project of `built_from` and `built_by` is a project of the hub."""
    named: list[tuple[str, int]] = deliverable.built_from + ([deliverable.built_by] if deliverable.built_by else [])
    for target, line in named:
        if (deliverable.file.parent / target.split("#")[0]).resolve() not in projects:
            report.error(deliverable.file, line, "Deliverable-BR-1", f"{target} names no project of the hub")


def channels_of(line: str) -> list[str]:
    """The channels that a line of `## Deliverables` names, after `; channels:`, separated by commas."""
    found = re.search(r";\s*channels:\s*(.+)$", line)
    return [name.strip().strip("`") for name in found.group(1).split(",") if name.strip()] if found else []


def check_product_deliverables(facts: ProductFacts, report: Reporter, deliverables: dict[Path, Deliverable]) -> None:
    """`deliverables.md` of a product: its sections, its deliverables, and the nodes of its flows."""
    file: Path = facts.folder / "deliverables.md"
    if not file.is_file():
        return
    doc: Doc = parse_doc(file)
    # A `// TODO` mark is an error wherever it is, and `uspecs.py fix` migrates only those of items: what this file leaves open is an open question of
    # the item that it is about, which quotes this file
    for index, line in prose(doc.lines):
        if TODO in line:
            report.error(file, index + 1, "BR-23", f"a `// TODO` mark is an open question since 0.35, in the item that it is about, which may quote this file: {line.strip()[:60]}")
    if not doc.sections or doc.sections[0].level != 1 or doc.sections[0].title != DELIVERABLES_TITLE:
        report.error(file, 1, "ProductDeliverables-BR-1", f"`deliverables.md` is titled `# {DELIVERABLES_TITLE}`")
    sections: list[Section] = [section for section in doc.sections if section.level == 2]
    titles: list[str] = [section.title for section in sections]
    if not titles or titles[0] != OVERVIEW or titles[-1] != DELIVERABLES_TITLE:
        report.error(file, 1, "ProductDeliverables-BR-1", f"its sections are `## {OVERVIEW}`, then a section per concern with its flows, then `## {DELIVERABLES_TITLE}`")
    listed: dict[str, Deliverable] = {}
    provided: set[str] = set()
    if titles and titles[-1] == DELIVERABLES_TITLE:
        section: Section = sections[-1]
        for index, line in prose(doc.lines[section.start : section.end]):
            if not line.startswith("- "):
                continue
            number: int = section.start + index + 1
            link = re.match(r"- \[([^\]]+)\]\(([^)\s]+)\): \S", line)
            target: Deliverable | None = deliverables.get((file.parent / link.group(2)).resolve()) if link else None
            if link is None or target is None:
                report.error(file, number, "ProductDeliverables-BR-1", f"a line of `## {DELIVERABLES_TITLE}` is a deliverable of the hub, its ID linked to its file, then a colon and what it does for the product: {line}")
            else:
                listed[target.id] = target
            # The channels of the product that it provides, after `; channels:`, by their IDs
            for channel in channels_of(line):
                provided.add(channel)
                if channel not in facts.channels:
                    report.error(file, number, "ProductDeliverables-BR-3", f"`{channel}` is no channel of the product")
        for channel in sorted(facts.channels - provided):
            report.error(file, section.line, "ProductDeliverables-BR-3", f"the channel {channel} is provided by no deliverable: name it in `; channels:` of the line of the deliverable that provides it")
    known: set[str] = set(listed) | facts.actors | facts.externals
    named: set[str] = set()
    for section in sections[1:-1]:
        nodes, labels, _ = flowchart(doc.lines, section.start, section.end)
        for line_no, label in labels:
            if label_items(label) > MAX_LABEL_ITEMS:
                report.error(file, line_no, "ProductDeliverables-BR-1", f"a label of an edge names {MAX_LABEL_ITEMS} items at most, then `...`: {label}")
        for node_id, (label, _, cls) in nodes.items():
            if cls is not None and cls not in CLASSES:
                report.error(file, section.line, "ProductDeliverables-BR-1", f"the node {node_id} has the class {cls}; the classes: {', '.join(sorted(CLASSES))}")
            if cls == "technology":
                continue
            named.add(label)
            if label not in known:
                report.error(file, section.line, "ProductDeliverables-BR-1", f"the node {node_id}, `{label}`, is no deliverable of `## {DELIVERABLES_TITLE}`, and no actor or external system of the product; or mark it `:::technology`")
            elif label in listed and listed[label].kind == LIBRARY:
                report.error(file, section.line, "ProductDeliverables-BR-1", f"{label} is a library, which no flow reaches at run time")
    for name, deliverable in sorted(listed.items()):
        if deliverable.kind != LIBRARY and name not in named:
            report.error(file, 1, "ProductDeliverables-BR-1", f"{name} is a deliverable of the product, and a node of no diagram")


def check_prd_links(facts: ProductFacts, report: Reporter, levels: list[Path]) -> None:
    """No file of a product but `deliverables.md` links it, a deliverable, or a project."""
    own: Path = (facts.folder / "deliverables.md").resolve()
    for source, line, target in facts.links:
        if re.match(r"[a-z]+:", target) or target.startswith("#"):
            continue
        resolved: Path = (source.parent / target.split("#")[0]).resolve()
        # The file and its folders built once and looked up, rather than its folders built again for each level
        if resolved == own or not {resolved, *resolved.parents}.isdisjoint(levels):
            report.error(source, line, "ProductDeliverables-BR-2", f"{target}: the PRD links no deliverable, no project, and not `deliverables.md`")
