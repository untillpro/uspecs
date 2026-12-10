# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Check a SpecsHub specification against the MetaModel and the format of the uspecs-specshub skill.

With --fix, it first rewrites the link definitions at the end of every Markdown file of the specification. With --approve, it first approves every
proposed item with no `// TODO`, but those that reference an item that stays less decided, prints those it kept and why, then fixes as --fix does.
Every error names the rule of the skill it breaks. With --skill, it checks the rules of the skill against
its checks instead, and the links of its Markdown files, runs Pyright on scripts/, and with --fix writes the index of the rules across the elements and _suppl/metamodel.md.
With --metamodel, it prints what the MetaModel and the format say of kinds of item, compact; with --index, the folders of items of a specification and
their groups, or the rows of one, a page at a time; with --find or --show, the items of a specification that a search matches, or items with what
they link and what links them; these change nothing. With --reserve, it reserves the next numbers of series of
numbered items in a specification, unique across every branch and every person, on the branch _uspecs-ids of its remote, and prints the IDs.
Given the root of a uspecs workspace, the folder with .uspecs/specshub.yml, it checks the workspace and every specification it names, products
and projects; with --repos, it lists the repositories of the workspace, or the folders of one that no project covers; with --run, it runs the
`## Checks` of the projects that the files changed since the default branch touch.
"""

from __future__ import annotations

import argparse
import io
import posixpath
import sys
from pathlib import Path

from _lib.format import MODEL_MAP, OVERVIEW, index_name, set_index
from _lib.migrate import migrate
from _lib.model import SKILL_DIR, SPECSHUB, TRACING_RULE, Tracing, load_tracing
from _lib.prd import Prd
from _lib.query import Query, model_text
from _lib.reserve import BRANCH, REMOTE, ReserveError, parse_requests, reserve
from _lib.skill import check_skill
from _lib.deliverables import ProductFacts
from _lib.library import KINDS, check_takers, rule_set_at, fetch, overview, parse_series, read_rule_set
from _lib.project import Reporter
from _lib.run import BASE_ENV, run_checks
from _lib.workspace import DEFAULT_REPOS, SPECSHUB_YML, USPECS, Workspace, YamlError, YamlValue, index_of, parse_yaml


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        if isinstance(stream, io.TextIOWrapper):
            stream.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description="Check a SpecsHub specification against the MetaModel and the format of the uspecs-specshub skill.")
    parser.add_argument("prd", nargs="?", help="the folder of the specification, the one with the index of its ProductSpecification, or the root of a uspecs workspace, the one with .uspecs/")
    parser.add_argument("--repos", nargs="?", const="", metavar="NAME", help="with the root of a workspace, list its repositories, its own first, `.`; with a name, or `.`, the folders of that repository that no project covers")
    parser.add_argument("--fix", action="store_true", help="first rewrite the link definitions at the end of every Markdown file; with --skill, write the index of the rules across the elements and _suppl/model.md")
    parser.add_argument("--approve", action="store_true", help="first set every proposed item with no // TODO to approved, keeping proposed those that reference an item that stays less decided, and say why; then fix as --fix does")
    parser.add_argument("--skill", action="store_true", help="check the rules of the skill against check.py, and the links of its Markdown files, and run Pyright on scripts/, instead of a specification")
    parser.add_argument("--metamodel", "--model", dest="metamodel", nargs="+", metavar="KIND", help="print what the MetaModel and the format say of the kinds of item to write, compact, e.g. UseCase")
    parser.add_argument("--show", nargs="+", metavar="ID", help="print the items of the specification, each with what it links and what links it")
    parser.add_argument("--find", metavar="WORDS", help="print the items of the specification whose text has the words, case aside, one line each")
    parser.add_argument("--index", nargs="?", const="", metavar="PATH", help="print every folder of items with its groups and counts; with a path, e.g. normative/pos, the rows of that folder or group, one line per item")
    parser.add_argument("--page", type=int, default=1, metavar="N", help="with --index and a path, the page of its rows, 100 a page")
    parser.add_argument("--reserve", nargs="+", metavar="SERIES", help=f"reserve the next numbers of the series of numbered items, each followed by a count, 1 when omitted, e.g. G UC 4, on the branch {BRANCH} of the remote, and print the IDs")
    parser.add_argument("--rules", nargs="*", metavar="ID", help="with the folder of a product or a project of a workspace, the overview of the approved rules that hold for it, a line each; with IDs, e.g. security/CR-1, those rules in full")
    parser.add_argument("--remote", help=f"with --reserve, the remote whose branch {BRANCH} holds the counters, {REMOTE} by default")
    parser.add_argument("--run", nargs="*", metavar="PROJECT", help="with the root of a workspace, run the checks of the projects that the files changed since the default branch touch, in order, stopping at the first that fails; with projects, all their checks")
    parser.add_argument("--base", metavar="REF", help=f"with --run, the reference of git to diff against, in place of the default branch of each repository, e.g. HEAD for the uncommitted changes alone; or {BASE_ENV}")
    args = parser.parse_args()
    fix: bool = bool(args.fix)
    if args.metamodel:
        text, unknown = model_text([str(kind) for kind in args.metamodel])
        if unknown:
            print(f"error: no kind {', '.join(unknown)}; the kinds: {', '.join(MODEL_MAP)}", file=sys.stderr)
            return 1
        print(text, end="")
        return 0
    if args.skill:
        rules, problems, written = check_skill(SKILL_DIR, fix)
        if fix:
            print(f"fixed: the generated files of the skill, {written} written")
        for path, line_no, message in sorted(problems):
            print(f"error: {path}:{line_no}: {message}")
        print(f"{len(rules)} rules, {len(problems)} errors")
        return 1 if problems else 0
    if args.prd is None:
        parser.error("the folder of a specification, or --skill")
    # --reserve, read before the specification is loaded, so that a wrong series or count fails at once
    requests: list[tuple[str, int]] = []
    root: Path = Path(str(args.prd)).resolve()
    # The name of the index of every folder, from `index:` of the hub that holds the folder, before anything is read
    set_index(index_of(root) or index_name())
    rule_set = rule_set_at(root) if root.is_dir() else None
    if args.reserve:
        try:
            tokens: list[str] = [str(token) for token in args.reserve]
            requests = parse_series(tokens, KINDS[rule_set[0]][0]) if rule_set else parse_requests(tokens)
        except ValueError as error:
            parser.error(str(error))
    elif args.remote is not None:
        parser.error("--remote goes with --reserve")
    if not root.is_dir():
        print(f"error: {root} is not a folder", file=sys.stderr)
        return 2
    if rule_set and requests:
        return reserve_rules(root, rule_set, str(args.remote or REMOTE), requests)
    if args.rules is not None:
        return print_rules(root, [str(rule) for rule in args.rules])
    if args.base is not None and args.run is None:
        parser.error("--base goes with --run")
    if args.run is not None:
        if not Workspace.holds(root):
            parser.error("--run takes the root of a workspace, the folder with .uspecs/")
        return run_workspace(root, [str(name) for name in args.run], args.base)
    if (fix or args.approve) and args.repos is None and not (requests or args.index is not None or args.find or args.show):
        migrate_indexes(root)
    if Workspace.holds(root):
        if requests or args.index is not None or args.find or args.show:
            parser.error("--reserve, --index, --find, and --show take the folder of one product of the workspace")
        return check_workspace(root, fix, bool(args.approve), args.repos)
    if args.repos is not None:
        parser.error("--repos takes the root of a workspace, the folder with .uspecs/")
    if requests and not (root / index_name()).is_file():
        print(f"error: {root} has no {index_name()}, the one that holds the ProductSpecification of a specification", file=sys.stderr)
        return 2
    tracing: Tracing = load_tracing(TRACING_RULE)
    prd = Prd(root, tracing)
    prd.load()
    # The items loaded give the highest number of each series that the checkout holds already; it reserves, and checks nothing
    if requests:
        try:
            ids: list[str] = reserve(root, prd.items, str(args.remote or REMOTE), requests)
        except ReserveError as error:
            print(f"error: no ID reserved: {error}", file=sys.stderr)
            return 1
        print("\n".join(ids))
        return 0
    if args.index is not None:
        listing: Query = Query(prd)
        if not args.index:
            print(listing.index_tree(), end="")
            return 0
        rows: str | None = listing.index_rows(str(args.index), max(1, int(args.page)))
        if rows is None:
            print(f"error: {args.index} names no folder of items or group; --index alone lists them", file=sys.stderr)
            return 1
        print(rows, end="")
        return 0
    if args.find or args.show:
        query = Query(prd)
        if args.find:
            print(query.find(str(args.find)), end="")
        missing: list[str] = []
        if args.show:
            text, missing = query.show([str(name) for name in args.show])
            print(text, end="")
        for name in missing:
            print(f"error: {name} names no item", file=sys.stderr)
        return 1 if missing else 0
    prd = check_product(prd, tracing, fix, bool(args.approve), "")
    for path, line_no, rule, message in sorted(prd.errors):
        print(f"error: {path}:{line_no}: uspecs-specshub/{rule}: {message}")
    print(f"{len(prd.items)} items, {len(prd.errors)} errors")
    return 1 if prd.errors else 0


def check_product(prd: Prd, tracing: Tracing, fix: bool, approve: bool, prefix: str) -> Prd:
    """Approve, fix, and check a loaded product specification; print what it did, its notes, and its open questions, their paths after a prefix."""
    root: Path = prd.root
    if approve:
        approved, kept = prd.approve()
        print(f"approved: {approved} item(s)" + (f" of {prefix.rstrip('/')}" if prefix else ""))
        for qid, why in sorted(kept.items()):
            print(f"kept proposed: {qid}: {why}")
        prd = Prd(root, tracing)
        prd.load()
        fix = True
    if fix:
        changed: int = prd.fix()
        print(f"fixed: link definitions and contents in {changed} file(s)" + (f" of {prefix.rstrip('/')}" if prefix else ""))
        prd = Prd(root, tracing)
        prd.load()
        if pages := prd.write_design():
            print(f"fixed: {pages} file(s) of the design that check.py writes, its tokens.css and its pages")
        if prd.write_overview():
            print(f"fixed: {prefix}{OVERVIEW}")
    prd.check()
    for note in prd.notes:
        print(f"note: {prefix}{note}")
    for line in prd.report_todos():
        print(line.replace("todo: ", f"todo: {prefix}", 1))
    return prd


def workspace_of(folder: Path) -> Path | None:
    """The root of the workspace that holds a folder: the nearest folder up with `.uspecs/specshub.yml`."""
    for candidate in [folder, *folder.parents]:
        if Workspace.holds(candidate):
            return candidate
    return None


def print_rules(folder: Path, ids: list[str]) -> int:
    """The overview of the rules that hold for a product or a project, or, with IDs, those rules in full."""
    root: Path | None = workspace_of(folder)
    if root is None:
        print(f"error: {folder} is in no uspecs workspace; --rules takes the folder of a product or a project of one", file=sys.stderr)
        return 2
    workspace = Workspace(root)
    workspace.load()
    taker = workspace.taker(folder)
    if taker is None:
        print(f"error: {folder} is no product or project of the workspace at {root}", file=sys.stderr)
        return 2
    check_takers(workspace.library, [taker], workspace)
    for path, line_no, rule, message in sorted(workspace.errors):
        print(f"error: {path}:{line_no}: uspecs-specshub/{rule}: {message}", file=sys.stderr)
    if not ids:
        print(overview(taker), end="")
        return 1 if workspace.errors else 0
    text, problems = fetch(taker, ids, workspace)
    print(text, end="")
    for problem in problems:
        print(f"error: {problem}", file=sys.stderr)
    return 1 if problems or workspace.errors else 0


def reserve_rules(folder: Path, rule_set: tuple[str, str, bool], remote: str, requests: list[tuple[str, int]]) -> int:
    """Reserve the next numbers of the series of a rule set, after the highest that its files hold."""
    kind, name, own = rule_set
    loaded = read_rule_set(folder, kind, name, own, Reporter(folder))
    try:
        ids: list[str] = reserve(folder, loaded.rules, remote, requests)
    except ReserveError as error:
        print(f"error: no ID reserved: {error}", file=sys.stderr)
        return 1
    print("\n".join(ids))
    return 0


def migrate_indexes(root: Path) -> None:
    """Rename the index of each folder of the specifications of a workspace, or of one product specification, to the name of the index of the hub,
    `_index.md` unless `index:` names `README.md`, with the links that name them, and raise the version from 0.20; before anything is loaded."""
    folders: list[Path] = [root]
    skip: set[Path] = set()
    config: Path | None = None
    if Workspace.holds(root):
        config = root / USPECS / SPECSHUB_YML
        try:
            keys: dict[str, tuple[YamlValue, int]] = parse_yaml(config.read_text(encoding="utf-8"))
        except YamlError:
            return
        folders = []
        for key in ("products", "projects", "library"):
            value: YamlValue = keys[key][0] if key in keys else []
            for path in [value] if isinstance(value, str) else value:
                if isinstance(path, str) and path and not path.startswith(("/", "..")):
                    folders.append(root / path.strip("/"))
        repos: YamlValue = keys["repos"][0] if "repos" in keys else DEFAULT_REPOS
        skip = {(root / (repos if isinstance(repos, str) else DEFAULT_REPOS).strip("/")).resolve()}
    indexes, links, versions = migrate(root, folders, skip, config, SPECSHUB)
    if indexes or versions:
        print(f"fixed: {indexes} index(es) renamed to {index_name()}, the links in {links} file(s), the version raised to {SPECSHUB} in {versions} file(s)")


def run_workspace(root: Path, names: list[str], base: str | None) -> int:
    """Run the checks of the projects of a workspace that the changes touch, or of those named; a project that does not load runs nothing."""
    workspace = Workspace(root)
    workspace.load()
    code: int = 1 if workspace.errors else run_checks(workspace, names, base)
    for path, line_no, rule, message in sorted(workspace.errors):
        print(f"error: {path}:{line_no}: uspecs-specshub/{rule}: {message}")
    return code


def check_workspace(root: Path, fix: bool, approve: bool, repos: str | None) -> int:
    """Check a uspecs workspace and every specification it names; or, with --repos, list its repositories."""
    workspace = Workspace(root)
    workspace.load()
    if repos is not None:
        text, found = workspace.repos_text(repos or None)
        if not found:
            print(f"error: {repos} is no repository of the workspace; --repos alone lists them", file=sys.stderr)
            return 1
        print(text, end="")
        return 0
    errors: list[tuple[str, int, str, str]] = []
    items: int = 0
    facts: list[ProductFacts] = []
    if workspace.supported:
        tracing: Tracing = load_tracing(TRACING_RULE)
        for folder in workspace.products:
            prefix: str = workspace.rel(folder) + "/"
            prd = Prd(folder, tracing)
            prd.load()
            prd = check_product(prd, tracing, fix, approve, prefix)
            items += len(prd.items)
            facts.append(ProductFacts(
                folder,
                {item.id for item in prd.of_kind("Role", "RoleGroup")},
                {item.id for item in prd.of_kind("ExternalSystem")},
                [(doc.path, line, target) for doc in prd.docs for target, line in doc.links],
            ))
            # A file of the Library is reported from the workspace, `specs/library/...`, once, though each product that names it reports it
            errors += [(posixpath.normpath(prefix + path), line_no, rule, message) for path, line_no, rule, message in prd.errors]
    if indexes := workspace.check(facts, fix):
        print(f"fixed: the rules of {indexes} index(es) of rule sets")
    for note in workspace.notes:
        print(f"note: {note}")
    errors = sorted({*errors, *workspace.errors})
    for path, line_no, rule, message in errors:
        print(f"error: {path}:{line_no}: uspecs-specshub/{rule}: {message}")
    print(f"{len(workspace.products)} products, {items} items, {len(workspace.deliverables)} deliverables, {len(workspace.projects)} projects, {len(errors)} errors")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
