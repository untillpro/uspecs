"""`uspecs.py check` and `uspecs.py fix`: a product, or a hub and every specification that it names, fixed, checked, and reported."""

from __future__ import annotations

import posixpath
import sys
from collections.abc import Callable
from pathlib import Path

from .crash import Crashes
from .deliverables import ProductFacts
from .format import OVERVIEW, index_name
from .model import TRACING_RULE, Tracing, load_tracing
from .prd import Prd
from .project import Reporter
from .questions import quote_lines
from .workspace import Workspace


def check_product(prd: Prd, tracing: Tracing, fix: bool, prefix: str) -> Prd:
    """Fix and check a loaded product specification; print what it did, its notes, and its open questions, their paths after a prefix."""
    root: Path = prd.root
    crashes: Crashes = prd.crashes
    if fix and prd.whole:
        before: int = len(crashes.found)
        # A crash ends the fix of the product, which writes nothing more, and the checks then read what is there
        with crashes.at(root / index_name()):
            changed: int = prd.fix()
            print(f"fixed: link definitions and contents in {changed} file(s)" + (f" of {prefix.rstrip('/')}" if prefix else ""))
            prd = Prd(root, tracing, crashes)
            prd.load()
            if pages := prd.write_design():
                print(f"fixed: {pages} file(s) of the design that uspecs.py writes, its tokens.css, its bundles, and its pages")
            if prd.write_overview():
                print(f"fixed: {prefix}{OVERVIEW}")
            if marked := prd.mark_generated():
                print(f"fixed: {marked} line(s) of .gitattributes, the files that uspecs.py writes marked as generated" + (f" of {prefix.rstrip('/')}" if prefix else ""))
        if len(crashes.found) > before:
            prd = Prd(root, tracing, crashes)
            prd.read()
    if prd.whole:
        with crashes.at(root / index_name()):
            prd.check()
    for note in prd.notes:
        print(f"note: {prefix}{note}")
    # The check of a hub notes its version once, for all its products
    if not prefix and (hub_note := prd.hub_note()):
        print(f"note: {hub_note}")
    with crashes.at(root / index_name()):
        for line in prd.report_todos():
            print(line.replace("todo: ", f"todo: {prefix}", 1))
    return prd


def print_crashes(crashes: Crashes, root: Path) -> int:
    """Print each crash as an error, its path from a root, and the error of Python on stderr; the number of them."""
    rel: Callable[[Path], str] = Reporter(root).rel
    found: list[tuple[Path, int, str, str]] = crashes.errors(rel)
    for path, line_no, text, trace in found:
        print(f"error: {rel(path)}:{line_no}: {text}")
        print(trace, end="", file=sys.stderr)
    return len(found)


def check_workspace(root: Path, fix: bool, crashes: Crashes) -> int:
    """Check a hub and every specification it names."""
    workspace = Workspace(root, crashes)
    with crashes.at(workspace.config):
        workspace.load()
    errors: list[tuple[str, int, str, str]] = []
    items: int = 0
    facts: list[ProductFacts] = []
    if workspace.supported:
        tracing: Tracing = load_tracing(TRACING_RULE)
        for folder in workspace.products:
            prefix: str = workspace.rel(folder) + "/"
            prd = Prd(folder, tracing, crashes)
            prd.read()
            prd = check_product(prd, tracing, fix, prefix)
            items += len(prd.items)
            if prd.whole:
                facts.append(ProductFacts(
                    folder,
                    {item.id for item in prd.of_kind("Role", "RoleGroup")},
                    {item.id for item in prd.of_kind("ExternalSystem")},
                    # The quote of an open question may link any item of the hub, as it goes once the question is decided
                    [(doc.path, line, target) for doc in prd.docs for quoting in (quote_lines(doc.lines),) for target, line in doc.links if line not in quoting],
                    {item.id for item in prd.of_kind("Channel")},
                ))
            # A file of the Library is reported from the hub, `specs/library/...`, once, though each product that names it reports it
            errors += [(posixpath.normpath(prefix + path), line_no, rule, message) for path, line_no, rule, message in prd.errors]
    with crashes.at(workspace.config):
        if indexes := workspace.check(facts, fix):
            print(f"fixed: the rules of {indexes} index(es) of rule sets")
    if workspace.defined:
        print(f"fixed: link definitions in {workspace.defined} file(s) of projects")
    for note in workspace.notes:
        print(f"note: {note}")
    errors = sorted({*errors, *workspace.errors})
    for path, line_no, rule, message in errors:
        print(f"error: {path}:{line_no}: uspecs-specshub/{rule}: {message}")
    failed: int = print_crashes(crashes, root) + len(errors)
    print(f"{len(workspace.products)} products, {items} items, {len(workspace.deliverables)} deliverables, {len(workspace.projects)} projects, {failed} errors")
    return 1 if failed else 0
