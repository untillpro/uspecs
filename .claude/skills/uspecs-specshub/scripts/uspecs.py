# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""The command of the uspecs-specshub skill: check a SpecsHub specification, or a hub, against the MetaModel and the format of the skill,
fix it, query it, and run the checks of its projects; a command each, `check` by default, so that `uspecs.py <path>` checks.

- check <path>: check a specification, or the root of a hub, the folder with .specshub/hub.yml, and every specification it names;
  every error names the rule of the skill it breaks
- fix <path>: first rewrite the link definitions and the sections that the checker writes in every Markdown file, then check
- approve <path> [id...]: first approve every proposed item under the path, a hub, a product, a folder of one, a project, the Library, or a rule
  set, or those of the IDs alone, but one with an open question or that references an item that stays less decided, print those it kept and why,
  then fix the hub or the product that holds the path
- skill [--fix]: check the rules of the skill against its checks, the links of its Markdown files, and run Pyright on scripts/; with --fix, write
  the index of the rules across the elements and _suppl/metamodel.md
- metamodel <kind or rule ID>...: print what the MetaModel and the format say of kinds of item, compact, a rule that the tool checks as its ID
  and its title; and rules of the skill in full, each with its Datalog, the facts it reads, and the predicates it calls
- index <path> [folder]: the folders of items of a specification and their groups, or the rows of one, a page at a time
- find <path> <words>, show <path> <id>...: the items that a search matches, or items with what they link and what links them
- reserve <path> <series>...: reserve the next numbers of series of numbered items, unique across every branch and every person, in the ref
  refs/uspecs/ids of the remote, and print the IDs
- rules <path> [id...]: the rules that hold for a product or a project of a hub, or those named in full
- repos <hub> [name]: the repositories of a hub, or the folders of one that no project covers
- check-code <hub> [project...]: a test of each Scenario flagged since the default branch, then the `## Checks` of the projects that the files changed since it touch; or those of the projects named
- drift <hub> [project...]: the parts of each project, or of those named, whose code changed since `read_at`, the commit it was read at; transitional
- stale <path>: the Scenarios flagged `@implemented` or `@verified` that changed since, or whose path, requirement, or use case did, and the items
  that changed since they wrote their `progress`, by the history of git, to check again
- mount <hub> [name...]: the repositories of repos.yml in the profile, a bare clone each and the checkout of its default branch, and `.repos/<name>`
  a link to it; with --pull, each checkout of a default branch moved forward, when nothing in it is changed
- branch <hub> <name> [repo...]: a worktree of the repository of the hub on the branch, in the profile, with its repositories mounted; with
  repositories, a worktree of each on the branch, and its link pointed to it

The queries change nothing.
"""

from __future__ import annotations

import argparse
import io
import sys
from pathlib import Path

from _lib.check_specs import check_product, check_workspace, print_crashes
from _lib.crash import Crashes
from _lib.drift import drift
from _lib.format import MODEL_MAP, index_name, set_index
from _lib.migrate import add_hub_name, ignored_hub_note, ignored_proposals_note, migrate, move_hub_folder, rename_viewer_folders
from _lib.migrate_design import NOTES as MIGRATION_NOTES
from _lib.mount import Outcome, branch_hub, branch_repositories, data_dir, mount
from _lib.model import SKILL_DIR, SPECSHUB, TRACING_RULE, Tracing, load_tracing
from _lib.prd import Prd
from _lib.query import Query
from _lib.query_model import model_text
from _lib.issues import ISSUE_SERIES, ISSUE_TITLE
from _lib.md import parse_doc
from _lib.questions import QUESTION_SERIES, Question, questions_in
from _lib.reserve import COUNTERS, REMOTE, ReserveError, parse_requests, reserve
from _lib.skill import check_skill
from _lib.checks import under
from _lib.check_code import BASE_ENV, run_checks
from _lib.hub_file import DEFAULT_REPOS, YamlError, YamlValue, config_of, hub_of, index_of, is_product, parse_yaml
from _lib.library import KINDS, RuleSet, approve_rules, check_takers, rule_set_at, fetch, overview, parse_series, read_rule_set
from _lib.project import Reporter
from _lib.scenario_tests import check_scenario_tests
from _lib.stale import stale
from _lib.workspace import Workspace

PATH_HELP: str = "the folder of a specification, the one with the index of its ProductSpecification, or the root of a hub, the one with .specshub/"
HUB_HELP: str = "the root of a hub, the folder with .specshub/"
# The commands, each with what it does; the first is the one taken when none is named
COMMANDS: dict[str, str] = {
    "check": "check a specification, or a hub and every specification it names",
    "fix": "rewrite the link definitions and the sections that the checker writes, then check",
    "approve": "approve every proposed item under the path, or those of the IDs alone, keeping proposed one with an open question or that references an item that stays less decided, and say why; then fix the hub or the product that holds the path",
    "skill": "check the rules of the skill against its checks, and the links of its Markdown files, and run Pyright on scripts/",
    "metamodel": "print what the MetaModel and the format say of the kinds of item to write, compact, e.g. UseCase, and rules of the skill in full, e.g. TraceableItem-BR-4",
    "index": "print every folder of items with its groups and counts; with a folder, e.g. normative/pos, the rows of that folder or group, one line per item",
    "find": "print the items of the specification whose text has the words, case aside, one line each",
    "show": "print the items of the specification, each with what it links and what links it",
    "reserve": f"reserve the next numbers of the series of numbered items, each followed by a count, 1 when omitted, e.g. G UC 4, in the ref {COUNTERS} of the remote, and print the IDs",
    "rules": "the overview of the approved rules that hold for a product or a project of a hub, a line each; with IDs, e.g. security/CR-1, those rules in full",
    "repos": "list the repositories of a hub, its own first, `.`; with a name, or `.`, the folders of that repository that no project covers",
    "check-code": "look for a test that names each Scenario flagged since the default branch, `test:<product>:SC-<n>`, then run the checks of the projects, those of `## Checks`, such as linters and tests: of the projects that the files changed since the default branch touch, in order, stopping at the first that fails; with projects, all their checks, and nothing else",
    "drift": "list the parts of each project, or of those named, whose code changed since `read_at`, the commit its specification was read at, to read again",
    "stale": "list the Scenarios flagged @implemented or @verified that changed since they were flagged, or whose path, requirement, or use case did, and the items that changed since they wrote their progress, by the history of git, to check again",
    "mount": "clone the repositories of repos.yml into the profile, a bare clone each with the checkout of its default branch, and link .repos/<name> to it",
    "branch": "make a worktree of the repository of the hub on a branch, in the profile, with its repositories mounted; with repositories, a worktree of each on the branch, linked",
}
# The former names of commands, each with the name it has now, still taken
RENAMED: dict[str, str] = {"run": "check-code"}
# The commands that take the folder of one product specification, not the root of a hub
PRODUCT_ONLY: tuple[str, ...] = ("index", "find", "show", "reserve")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="uspecs.py", description="The command of the uspecs-specshub skill; `uspecs.py <path>` checks, as `uspecs.py check <path>` does.")
    commands = parser.add_subparsers(dest="command", metavar="COMMAND", required=True)

    def command(name: str) -> argparse.ArgumentParser:
        return commands.add_parser(name, help=COMMANDS[name], description=COMMANDS[name])

    for name in ("check", "fix"):
        command(name).add_argument("path", help=PATH_HELP)
    approve_command = command("approve")
    approve_command.add_argument("path", help=f"{PATH_HELP}; or a folder of a product, a project, the Library, or a rule set of a hub, whose items alone are approved")
    approve_command.add_argument("ids", nargs="*", metavar="ID", help="an item or a rule under the path, by its ID, e.g. UC-3, or security/CR-1; those alone are approved")
    command("skill").add_argument("--fix", action="store_true", help="write the index of the rules across the elements and _suppl/metamodel.md first")
    command("metamodel").add_argument("kinds", nargs="+", metavar="KIND", help="a kind of item, e.g. UseCase, or the ID of a rule of the skill, e.g. TraceableItem-BR-4")
    index = command("index")
    index.add_argument("path", help=PATH_HELP)
    index.add_argument("folder", nargs="?", default="", help="a folder of items or a group, e.g. normative/pos")
    index.add_argument("--page", type=int, default=1, metavar="N", help="with a folder, the page of its rows, 100 a page")
    find = command("find")
    find.add_argument("path", help=PATH_HELP)
    find.add_argument("words", help="the words to find")
    show = command("show")
    show.add_argument("path", help=PATH_HELP)
    show.add_argument("ids", nargs="+", metavar="ID", help="an item, by its qualified ID")
    reserve_command = command("reserve")
    reserve_command.add_argument("path", help=f"{PATH_HELP}; or the folder of a rule set")
    reserve_command.add_argument("series", nargs="+", metavar="SERIES", help="a series, e.g. UC, then a count, 1 when omitted")
    reserve_command.add_argument("--remote", default=REMOTE, help=f"the remote whose ref {COUNTERS} holds the counters, {REMOTE} by default")
    rules = command("rules")
    rules.add_argument("path", help="the folder of a product or a project of a hub")
    rules.add_argument("ids", nargs="*", metavar="ID", help="a rule, e.g. security/CR-1")
    repos = command("repos")
    repos.add_argument("path", metavar="hub", help=HUB_HELP)
    repos.add_argument("name", nargs="?", help="a repository of repos.yml, or `.`, the repository of the hub")
    check_code = command("check-code")
    check_code.add_argument("path", metavar="hub", help=HUB_HELP)
    check_code.add_argument("projects", nargs="*", metavar="PROJECT", help="a project, all of whose checks run")
    check_code.add_argument("--base", metavar="REF", help=f"the reference of git to diff against, in place of the default branch of each repository, e.g. HEAD for the uncommitted changes alone; or {BASE_ENV}")
    drift_command = command("drift")
    drift_command.add_argument("path", metavar="hub", help=HUB_HELP)
    drift_command.add_argument("projects", nargs="*", metavar="PROJECT", help="a project; all of them when none is named")
    command("stale").add_argument("path", help=PATH_HELP)
    mount_command = command("mount")
    mount_command.add_argument("path", metavar="hub", help=HUB_HELP)
    mount_command.add_argument("names", nargs="*", metavar="NAME", help="a repository of repos.yml; all of them when none is named")
    mount_command.add_argument("--pull", action="store_true", help="move each checkout of a default branch forward to origin, when nothing in it is changed")
    branch = command("branch")
    branch.add_argument("path", metavar="hub", help=HUB_HELP)
    branch.add_argument("branch", metavar="BRANCH", help="the name of the branch, as it is given; never chosen")
    branch.add_argument("names", nargs="*", metavar="REPO", help="a repository of repos.yml to branch; the hub itself when none is named")
    return parser


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        if isinstance(stream, io.TextIOWrapper):
            # The name of a file that is no text in UTF-8 is printed escaped
            stream.reconfigure(encoding="utf-8", errors="backslashreplace")
    parser = build_parser()
    argv: list[str] = sys.argv[1:]
    if argv and argv[0] in RENAMED:
        print(f"note: `uspecs.py {argv[0]}` is `uspecs.py {RENAMED[argv[0]]}` now", file=sys.stderr)
        argv = [RENAMED[argv[0]], *argv[1:]]
    # `check` when no command is named, so that `uspecs.py <path>` checks
    if argv and argv[0] not in COMMANDS and argv[0] not in ("-h", "--help"):
        argv = ["check", *argv]
    args = parser.parse_args(argv)
    command: str = str(args.command)
    if command == "metamodel":
        text, unknown = model_text([str(kind) for kind in args.kinds])
        if unknown:
            print(f"error: no kind and no rule of the skill {', '.join(unknown)}; the kinds: {', '.join(MODEL_MAP)}", file=sys.stderr)
            return 1
        print(text, end="")
        return 0
    if command == "skill":
        rules, problems, written = check_skill(SKILL_DIR, bool(args.fix))
        if args.fix:
            print(f"fixed: the generated files of the skill, {written} written")
        for path, line_no, message in sorted(problems):
            print(f"error: {path}:{line_no}: {message}")
        print(f"{len(rules)} rules, {len(problems)} errors")
        return 1 if problems else 0
    root: Path = Path(str(args.path)).resolve()
    # A crash is kept by `check` and `fix` alone; any other command acts on what it reads, and ends with it
    crashes = Crashes(keep=command in ("check", "fix"))
    rule_set: tuple[str, str, bool] | None = None
    with crashes.at(root):
        # The name of the index of every folder, from `index:` of the hub that holds the folder, before anything is read
        set_index(index_of(root) or index_name())
    if crashes.found:
        # With the name of the index unknown, every folder would look as if it had none
        print(f"0 items, {print_crashes(crashes, root)} errors")
        return 1
    with crashes.at(root):
        rule_set = rule_set_at(root) if root.is_dir() else None
    # The series to reserve, read before the specification is loaded, so that a wrong series or count fails at once
    requests: list[tuple[str, int]] = []
    if command == "reserve":
        try:
            tokens: list[str] = [str(token) for token in args.series]
            requests = parse_series(tokens, KINDS[rule_set[0]][0]) if rule_set else parse_requests(tokens)
        except ValueError as error:
            parser.error(str(error))
    if not root.is_dir():
        print(f"error: {root} is not a folder", file=sys.stderr)
        return 2
    if rule_set and requests:
        return reserve_rules(root, rule_set, str(args.remote), requests)
    if command == "rules":
        return print_rules(root, [str(rule) for rule in args.ids])
    if command in ("repos", "check-code", "drift", "mount", "branch"):
        if not Workspace.holds(root):
            parser.error(f"{command} takes {HUB_HELP}")
        if command == "repos":
            return list_repos(root, args.name)
        if command in ("mount", "branch"):
            return mount_workspace(root, command, args)
        if command == "drift":
            return drift_workspace(root, [str(name) for name in args.projects])
        return run_workspace(root, [str(name) for name in args.projects], args.base)
    if command == "approve":
        # The items approved, then the hub or the product that holds them fixed and checked
        approved_in: Path | None = approve_items(root, [str(name) for name in args.ids])
        if approved_in is None:
            return 2
        root, command = approved_in, "fix"
        crashes = Crashes(keep=True)
    if command == "stale":
        return stale_flags(root)
    if command == "fix":
        # A migration that crashed leaves the rest as it is, to check, and nothing more is written
        command = "check"
        with crashes.at(root):
            migrate_indexes(root)
            command = "fix"
    if Workspace.holds(root):
        if command in PRODUCT_ONLY:
            parser.error(f"{command} takes the folder of one product of the hub")
        return check_workspace(root, command == "fix", crashes)
    if requests and is_project_folder(root):
        return reserve_project(root, str(args.remote), requests)
    if requests and any(series == ISSUE_SERIES for series, _ in requests):
        parser.error(f"the series {ISSUE_SERIES} is of the issues of a project; reserve it in the folder of the project")
    if requests and not (root / index_name()).is_file():
        print(f"error: {root} has no {index_name()}, the one that holds the ProductSpecification of a specification", file=sys.stderr)
        return 2
    tracing: Tracing = load_tracing(TRACING_RULE)
    prd = Prd(root, tracing, crashes)
    prd.read()
    # The items loaded give the highest number of each series that the checkout holds already; it reserves, and checks nothing
    if requests:
        try:
            # The open questions and decisions count for the series Q, as the items for theirs
            asked: list[Question] = [question for holder in [*prd.items, *prd.terms] for question in holder.questions]
            ids: list[str] = reserve(root, [*prd.items, *asked], str(args.remote), requests, counter_key(root, None))
        except ReserveError as error:
            print(f"error: no ID reserved: {error}", file=sys.stderr)
            return 1
        print("\n".join(ids))
        return 0
    if command == "index":
        listing: Query = Query(prd)
        if not args.folder:
            print(listing.index_tree(), end="")
            return 0
        rows: str | None = listing.index_rows(str(args.folder), max(1, int(args.page)))
        if rows is None:
            print(f"error: {args.folder} names no folder of items or group; `uspecs.py index <path>` alone lists them", file=sys.stderr)
            return 1
        print(rows, end="")
        return 0
    if command == "find":
        print(Query(prd).find(str(args.words)), end="")
        return 0
    if command == "show":
        text, missing = Query(prd).show([str(name) for name in args.ids])
        print(text, end="")
        for name in missing:
            print(f"error: {name} names no item", file=sys.stderr)
        return 1 if missing else 0
    prd = check_product(prd, tracing, command == "fix", "")
    for path, line_no, rule, message in sorted(prd.errors):
        print(f"error: {path}:{line_no}: uspecs-specshub/{rule}: {message}")
    failed: int = print_crashes(crashes, root) + len(prd.errors)
    print(f"{len(prd.items)} items, {failed} errors")
    return 1 if failed else 0


def approve_items(folder: Path, ids: list[str]) -> Path | None:
    """Approve the proposed items under a folder, of the products and of the rule sets of its hub, or of one product specification outside a hub,
    those of the IDs alone when some are given, an ID that names nothing under the folder an error that approves nothing; print how many, and each
    kept with why. Return the root of the hub, or of the product, to fix and check, or None on an error."""
    wanted: frozenset[str] | None = frozenset(ids) if ids else None
    tracing: Tracing = load_tracing(TRACING_RULE)
    hub: Path | None = workspace_of(folder)
    # The root to fix and check after the approval: the hub, or the product
    root: Path = hub if hub is not None else folder
    within: Path | None = None if root == folder else folder
    products: list[tuple[str, Prd]] = []
    rule_sets: list[RuleSet] = []
    if hub is not None:
        migrate_indexes(hub)
        workspace = Workspace(hub)
        workspace.load()
        for product in workspace.products:
            if within is None or under(product, within) or under(within, product):
                prd = Prd(product, tracing)
                prd.load()
                products.append((workspace.rel(product) + "/", prd))
        rule_sets = [*(workspace.library.rule_sets.values() if workspace.library else []), *(own for taker in workspace.takers for own in taker.own)]
        rule_sets = [rule_set for rule_set in rule_sets if within is None or under(rule_set.folder, within) or under(within, rule_set.folder)]
    if not products and not rule_sets:
        # One product specification, outside a hub, or in a folder of a hub that names it in no `products:`
        product: Path | None = next((candidate for candidate in [folder, *folder.parents] if is_product(candidate)), None)
        if product is None:
            print(f"error: {folder} is in no product specification, and no product, project, or rule set of a hub holds it; `uspecs.py approve` takes {PATH_HELP}, or a folder of a product, a project, the Library, or a rule set of a hub", file=sys.stderr)
            return None
        migrate_indexes(product)
        prd = Prd(product, tracing)
        prd.load()
        products = [("", prd)]
        root, within = product, None if product == folder else folder
    # What each ID under the path names, so that an ID approves one item or rule, never every item that carries it
    holders: dict[str, list[str]] = {}
    for prefix, prd in products:
        for item in prd.items:
            if under(item.file, within):
                for name in {item.id, item.qid}:
                    holders.setdefault(name, []).append(prefix + item.qid)
    for rule_set in rule_sets:
        for rule in rule_set.rules:
            if under(rule.file, within):
                for name in (rule.id, rule_set.qualified(rule)):
                    holders.setdefault(name, []).append(rule_set.qualified(rule))
    if wanted:
        if missing := sorted(name for name in wanted if name not in holders):
            print(f"error: {', '.join(missing)} names no item and no rule under {folder}; nothing is approved", file=sys.stderr)
            return None
        for name in sorted(wanted):
            if len(holders[name]) > 1:
                print(f"error: {name} names more than one under {folder}: {', '.join(holders[name])}; narrow the path, or name a rule by its rule set; nothing is approved", file=sys.stderr)
                return None
    total: int = 0
    kept_all: dict[str, str] = {}
    for prefix, prd in products:
        approved, kept = prd.approve(within if within is not None and under(within, prd.root) else None, wanted)
        total += approved
        kept_all.update({prefix + qid: why for qid, why in kept.items()})
    approved, kept = approve_rules(rule_sets, within, wanted)
    total += approved
    kept_all.update(kept)
    print(f"approved: {total} item(s)" + (f" under {folder.relative_to(root).as_posix()}" if within is not None else ""))
    for qid, why in sorted(kept_all.items()):
        print(f"kept proposed: {qid}: {why}")
    return root


def workspace_of(folder: Path) -> Path | None:
    """The root of the hub that holds a folder: the nearest folder up with `.specshub/hub.yml`, or `.uspecs/specshub.yml` before 0.24."""
    for candidate in [folder, *folder.parents]:
        if Workspace.holds(candidate):
            return candidate
    return None


def print_rules(folder: Path, ids: list[str]) -> int:
    """The overview of the rules that hold for a product or a project, or, with IDs, those rules in full."""
    root: Path | None = workspace_of(folder)
    if root is None:
        print(f"error: {folder} is in no hub; `uspecs.py rules` takes the folder of a product or a project of one", file=sys.stderr)
        return 2
    workspace = Workspace(root)
    workspace.load()
    taker = workspace.taker(folder)
    if taker is None:
        print(f"error: {folder} is no product or project of the hub at {root}", file=sys.stderr)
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


def counter_key(folder: Path, rule_set: tuple[str, str, bool] | None) -> str | None:
    """The key of the counters of the IDs of a product specification or of a rule set, by the name of its hub, so that a folder moved keeps them:
    `<hub>/<product>`, `<hub>/library/<kind>/<name>`, `<hub>/<product>/<folder>` for the own rules of a product, or `<hub>/project/<id>/<folder>`
    for those of a project; None in no hub, or a hub with no name, whose counters stay named by their paths."""
    hub: tuple[Path, str] | None = hub_of(folder)
    if hub is None or not hub[1]:
        return None
    name: str = hub[1]
    if rule_set is None:
        return f"{name}/{folder.name}"
    kind, owner, own = rule_set
    if not own:
        return f"{name}/library/{kind}/{folder.name}"
    return f"{name}/{owner}/{folder.name}" if is_product(folder.parent) else f"{name}/project/{owner}/{folder.name}"


def is_project_folder(folder: Path) -> bool:
    """Whether a folder is that of a project specification, `<ID>/<ID>.md`, and no product."""
    return (folder / f"{folder.name}.md").is_file() and not (folder / index_name()).is_file()


class Named:
    """An issue, by its ID, among the IDs that the counters of a project start after."""

    def __init__(self, name: str) -> None:
        self.name: str = name

    @property
    def id(self) -> str:
        return self.name


def reserve_project(folder: Path, remote: str, requests: list[tuple[str, int]]) -> int:
    """Reserve the next numbers of the open questions, `Q`, and of the issues, `I`, of a project, after the highest that its files hold; its
    counters keyed `<hub>/project/<ID>`."""
    wrong: list[str] = [series for series, _ in requests if series not in (QUESTION_SERIES, ISSUE_SERIES)]
    if wrong:
        print(f"error: a project numbers its open questions, {QUESTION_SERIES}, and its issues, {ISSUE_SERIES}, and no {', '.join(wrong)}", file=sys.stderr)
        return 2
    taken: list[Question | Named] = []
    for path in sorted(folder.rglob("*.md")):
        if any(part.startswith(".") for part in path.relative_to(folder).parts):
            continue
        doc = parse_doc(path)
        taken += questions_in(doc.lines, 1)
        heading = ISSUE_TITLE.fullmatch(doc.lines[0].strip()) if path.parent.name == "issues" and doc.lines else None
        if heading is not None:
            taken.append(Named(heading.group(1)))
    hub: tuple[Path, str] | None = hub_of(folder)
    key: str | None = f"{hub[1]}/project/{folder.name}" if hub is not None and hub[1] else None
    try:
        ids: list[str] = reserve(folder, taken, remote, requests, key)
    except ReserveError as error:
        print(f"error: no ID reserved: {error}", file=sys.stderr)
        return 1
    print("\n".join(ids))
    return 0


def reserve_rules(folder: Path, rule_set: tuple[str, str, bool], remote: str, requests: list[tuple[str, int]]) -> int:
    """Reserve the next numbers of the series of a rule set, after the highest that its files hold."""
    kind, name, own = rule_set
    loaded = read_rule_set(folder, kind, name, own, Reporter(folder))
    try:
        ids: list[str] = reserve(folder, loaded.rules, remote, requests, counter_key(folder, rule_set))
    except ReserveError as error:
        print(f"error: no ID reserved: {error}", file=sys.stderr)
        return 1
    print("\n".join(ids))
    return 0


def migrate_indexes(root: Path) -> None:
    """Rename the index of each folder of the specifications of a hub, or of one product specification, to the name of the index of the hub,
    `_index.md` unless `index:` names `README.md`, with the links that name them, and raise the version from 0.20; of a hub, move `.uspecs/` to
    `.specshub/` first, and rename the folder of the viewer of each design system to `.anatomy/`; before anything is loaded."""
    MIGRATION_NOTES.clear()
    folders: list[Path] = [root]
    skip: set[Path] = set()
    config: Path | None = config_of(root)
    if config is not None:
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
    # The folders of the viewer first, then the folder of the hub, so that neither is taken for the other
    if viewers := rename_viewer_folders(folders, root):
        print(f"fixed: the folder of the viewer of the anatomy of {viewers} design system(s) renamed from .specshub/ to .anatomy/")
    if config is not None:
        if moved := move_hub_folder(root):
            print(f"fixed: .uspecs/ moved to .specshub/, the folder of the hub: {', '.join(moved)}")
        ignored_hub_note(root)
        config = config_of(root)
    ignored_proposals_note(root, folders)
    indexes, links, versions, rules, systems, channels, designs = migrate(root, folders, skip, config, SPECSHUB)
    named: str | None = add_hub_name(config) if config else None
    if named and config:
        print(f"fixed: `name: {named}` added to {config.name}, the name of the hub, which names the counters of its IDs")
    if indexes or versions:
        print(f"fixed: {indexes} index(es) renamed to {index_name()}, the links in {links} file(s), the version raised to {SPECSHUB} in {versions} file(s)")
    if rules:
        print(f"fixed: the rules of {rules} file(s) of rule sets put under `## Rules`")
    if systems:
        print(f"fixed: the `ds` of the shells of {systems} product(s) moved into `design/{index_name()}`")
    if channels:
        print(f"fixed: `kind` dropped from {channels} channel(s), as a channel has a design of its own class since 0.22")
    if designs:
        print(f"fixed: the design of {designs} product(s) or design system(s) of the Library migrated: `- type:` and `- ds:` written, `Shell.md` moved into the indexes, the design system of a product in `design/ds/<name>/`, and `- layout:` of a channel design written as the first of its `- layouts:`")
    for note in MIGRATION_NOTES:
        print(f"note: {note}")


def run_workspace(root: Path, names: list[str], base: str | None) -> int:
    """Look for the tests of the Scenarios newly implemented, then run the checks of the projects of a hub that the changes touch; or run those of
    the projects named alone; a project that does not load runs nothing, nor does a Scenario with no test."""
    workspace = Workspace(root)
    workspace.load()
    code: int = 1 if workspace.errors else 0
    if not code and not names:
        code = check_scenario_tests(workspace, base)
    if not code:
        code = run_checks(workspace, names, base)
    for path, line_no, rule, message in sorted(workspace.errors):
        print(f"error: {path}:{line_no}: uspecs-specshub/{rule}: {message}")
    return code


def drift_workspace(root: Path, names: list[str]) -> int:
    """The parts of the projects of a hub whose code changed since each was read; 1 when a name is no project, the hub does not load, or the
    drift of a project could not be found, as its code or its commit is not there."""
    workspace = Workspace(root)
    workspace.load()
    lines, unknown, failed = drift(workspace, names)
    print("\n".join(lines))
    for name in unknown:
        print(f"error: {name} is no project of the hub", file=sys.stderr)
    for path, line_no, rule, message in sorted(workspace.errors):
        print(f"error: {path}:{line_no}: uspecs-specshub/{rule}: {message}")
    return 1 if unknown or failed or workspace.errors else 0


def stale_flags(root: Path) -> int:
    """The flagged Scenarios of a product, or of every product of a hub, and the items that write their `progress`, to check again; 1 when its
    history could not be read."""
    tracing: Tracing = load_tracing(TRACING_RULE)
    folders: list[tuple[str, Path]] = [("", root)]
    if Workspace.holds(root):
        workspace = Workspace(root)
        workspace.load()
        folders = [(workspace.rel(folder) + "/", folder) for folder in workspace.products]
    elif not is_product(root):
        print(f"error: {root} is no product specification, and no hub; `uspecs.py stale` takes {PATH_HELP}", file=sys.stderr)
        return 2
    again: int = 0
    flagged: int = 0
    written: int = 0
    for prefix, folder in folders:
        prd = Prd(folder, tracing)
        prd.load()
        found = stale(prd)
        if found is None:
            print(f"error: {folder} is in no repository of git, or git is not there", file=sys.stderr)
            return 1
        print("".join(f"{prefix}{line}\n" for line in found[0]), end="")
        again += len(found[0])
        flagged += found[1]
        written += found[2]
    print(f"{flagged} flagged Scenario{'' if flagged == 1 else 's'}, {written} item{'' if written == 1 else 's'} that write{'s' if written == 1 else ''} {'its' if written == 1 else 'their'} progress, {again} to check again")
    return 0


def mount_workspace(root: Path, command: str, args: argparse.Namespace) -> int:
    """Mount the repositories of a hub, or branch it or some of them; a line per repository, and 1 when one failed."""
    workspace = Workspace(root)
    workspace.load()
    names: list[str] = [str(name) for name in args.names]
    hub: Path | None = None
    if command == "mount":
        outcomes: list[Outcome] = mount(workspace, names, bool(args.pull))
    elif names:
        outcomes = branch_repositories(workspace, str(args.branch), names)
    else:
        hub, outcomes = branch_hub(workspace, str(args.branch))
    print(f"# The repositories in {data_dir()}")
    for outcome in outcomes:
        print(f"{'error: ' if outcome.failed else ''}{outcome.name}: {outcome.text}")
    if hub is not None:
        print(f"the hub on {args.branch}: {hub}")
    return 1 if any(outcome.failed for outcome in outcomes) else 0


def list_repos(root: Path, name: str | None) -> int:
    """The repositories of a hub, or the folders of one that no project covers."""
    workspace = Workspace(root)
    workspace.load()
    text, found = workspace.repos_text(name or None)
    if not found:
        print(f"error: {name} is no repository of the hub; `uspecs.py repos <hub>` alone lists them", file=sys.stderr)
        return 1
    print(text, end="")
    return 0


if __name__ == "__main__":
    sys.exit(main())
