"""The flows of a project or a subsystem: the nodes and the arrows of the Mermaid flowcharts of `## Flows`, and its foundation parts."""

from __future__ import annotations

import re

from .format import FOUNDATION

NODE: re.Pattern[str] = re.compile(r"(\w+)\s*(\[\(\"[^\"]*\"\)\]|\[\[\"[^\"]*\"\]\]|\(\[\"[^\"]*\"\]\)|\[\"[^\"]*\"\])?(?::::(\w+))?")
EDGE: re.Pattern[str] = re.compile(r"\s*-->(?:\|([^|]*)\|)?\s*")
MAX_LABEL_ITEMS: int = 3


def label_items(label: str) -> int:
    """How many items the label of an edge names, `...` aside."""
    return len([item for item in (part.strip() for part in label.split(",")) if item and item != "..."])


def flowchart(lines: list[str], start: int, end: int) -> tuple[dict[str, tuple[str, str, str | None]], list[tuple[int, str]], set[str]]:
    """The nodes of the Mermaid flowcharts of lines[start:end], each by its ID with its label, its shape, and its class; the labels of the edges, with their lines; and the IDs of the nodes that an edge links."""
    nodes: dict[str, tuple[str, str, str | None]] = {}
    labels: list[tuple[int, str]] = []
    linked: set[str] = set()
    inside: bool = False
    for index in range(start, end):
        line: str = lines[index].strip()
        if line.startswith("```"):
            inside = line.startswith("```mermaid")
            continue
        if not inside or not line or line.startswith(("flowchart", "graph", "classDef", "%%", "class ")):
            continue
        pieces: list[str | None] = EDGE.split(line)
        for position, piece in enumerate(pieces):
            if position % 2:
                labels.append((index + 1, piece or ""))
                continue
            node = NODE.fullmatch((piece or "").strip())
            if node is None:
                continue
            if len(pieces) > 1:
                linked.add(node.group(1))
            shape: str = node.group(2) or ""
            label: str = re.sub(r"^[\[\(]+\"|\"[\]\)]+$", "", shape) if shape else node.group(1)
            if node.group(1) not in nodes or shape:
                nodes[node.group(1)] = (label, shape, node.group(3))
    return nodes, labels, linked


def arrows(lines: list[str], start: int, end: int) -> list[tuple[int, str, str]]:
    """The arrows of the Mermaid flowcharts of lines[start:end], each with its line, its sender, and its receiver, by the IDs of their nodes."""
    found: list[tuple[int, str, str]] = []
    inside: bool = False
    for index in range(start, end):
        line: str = lines[index].strip()
        if line.startswith("```"):
            inside = line.startswith("```mermaid")
            continue
        if not inside or not line or line.startswith(("flowchart", "graph", "classDef", "%%", "class ")):
            continue
        ends: list[str] = [node.group(1) for position, piece in enumerate(EDGE.split(line)) if not position % 2 and (node := NODE.fullmatch((piece or "").strip())) is not None]
        found += [(index + 1, ends[at], ends[at + 1]) for at in range(len(ends) - 1)]
    return found


def foundations(drawn: list[tuple[int, str, str]], parts: set[str]) -> dict[str, set[str]]:
    """The foundation parts of a file, Subsystem-BR-8, by the IDs of their nodes, each with the other parts it has arrows with: those
    with arrows to more than FOUNDATION other parts, and to more than a third of them."""
    linked: dict[str, set[str]] = {node: set() for node in parts}
    for _, sender, receiver in drawn:
        if sender in parts and receiver in parts and sender != receiver:
            linked[sender].add(receiver)
            linked[receiver].add(sender)
    others: int = len(parts) - 1
    return {node: with_ for node, with_ in linked.items() if len(with_) > FOUNDATION and 3 * len(with_) > others}
