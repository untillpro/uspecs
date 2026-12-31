"""The migration that the checker runs before it loads a specification: the index of each folder renamed to the name of the index of the hub, `_index.md`
unless `index:` of `.specshub/hub.yml` names `README.md` (BR-11), with the links that name them, the version raised from 0.20 on to the version of the skill, the rules of each file of a rule set put under `## Rules`, the design system of the Library that the shells
of a product name moved into `design/_index.md`, and the design of 0.21 migrated to the classes of 0.22, see migrate_design.py; `name:` added to
`hub.yml` with none, from the folder of the root of the hub; and, of 0.23 to 0.24, the folder of the hub, `.uspecs/`, moved to `.specshub/`, its
`specshub.yml` named `hub.yml`, and the folder of the viewer of the anatomy of each design system, `.specshub/`, renamed to `.anatomy/`. Each step
does nothing to what is migrated already."""

from __future__ import annotations

import os
import re
import subprocess
from pathlib import Path

from .format import ANATOMY_FOLDER, COVERAGE, INDEX_NAMES, LIBRARY_ORIGINS, PROPOSALS_FOLDER, VIEWER_CSS, VIEWER_JS, index_name
from .generated import GITATTRIBUTES, MARK, repository_of
from .library import RULES_SECTION, rule_set_at
from .migrate_design import NOTES, migrate_design, move, remove
from .issues import migrate_issues
from .md import frontmatter, only_version
from .model import version_key
from .questions import migrate_folder
from .hub_file import FIRST_RAISED, HUB_ALONE, HUB_FOLDER, HUB_YML, OLD_HUB_FOLDER, OLD_HUB_YML, VERSION, HubVersion, hub_version_of, is_product, library_of

# A link of Markdown, inline, `[label](target)`, or a definition, `[label]: target`
LINK_TARGET: re.Pattern[str] = re.compile(r"(\]\(|\]: )([^)\s]+)")
# The versions that the migration raises, and the line that names it, in `.specshub/hub.yml` and in the frontmatter of a product
FROM_VERSIONS: tuple[str, ...] = (FIRST_RAISED, "0.21", "0.22", "0.23", "0.24", "0.25", "0.26", "0.27", "0.28", "0.29", "0.30", "0.31", "0.32", "0.33", "0.34", "0.35", "0.36", "0.37")
VERSION_LINE: re.Pattern[str] = re.compile(rf'^(specshub:\s*)"?(?:{"|".join(re.escape(version) for version in FROM_VERSIONS)})"?\s*$', re.MULTILINE)
# A line of `.gitattributes` that marks a copy of the viewer in its folder before 0.24, `<name>/.specshub/anatomy.js`, as generated (BR-31)
OLD_VIEWER_LINE: re.Pattern[str] = re.compile(rf'^("?)(/.*/){re.escape(HUB_FOLDER)}/({re.escape(VIEWER_CSS)}|{re.escape(VIEWER_JS)})("? {re.escape(MARK)})$')
# A line of `.gitignore` that names the folder of a hub before 0.24, `.uspecs`
OLD_HUB_IGNORED: re.Pattern[str] = re.compile(rf"^\s*!?/?(\*\*/)?{re.escape(OLD_HUB_FOLDER)}/?\s*$", re.MULTILINE)
# The field `ds` of a shell, which names a design system of the Library before 0.21
SHELL_DS: re.Pattern[str] = re.compile(r"- ds: ([a-z0-9][a-z0-9-]*)\s*")


def tracked(path: Path) -> bool:
    """Whether git tracks a file, so that it is renamed by `git mv`."""
    try:
        subprocess.run(["git", "-C", str(path.parent), "ls-files", "--error-unmatch", path.name], capture_output=True, check=True)
        return True
    except (OSError, subprocess.CalledProcessError):
        return False


def rename_indexes(folders: list[Path]) -> dict[Path, Path]:
    """Rename the index of each folder under the folders, hidden ones aside, named as the hub does not name it, to the name it does; the renamed
    files, old to new."""
    target: str = index_name()
    others: list[str] = [name for name in INDEX_NAMES if name != target]
    renamed: dict[Path, Path] = {}
    for top in folders:
        if not top.is_dir():
            continue
        for current, dirs, files in os.walk(top):
            dirs[:] = sorted(name for name in dirs if not name.startswith("."))
            folder: Path = Path(current)
            source: str | None = next((name for name in others if name in files), None)
            if source is None or target in files:
                continue
            old: Path = folder / source
            new: Path = folder / target
            if tracked(old):
                subprocess.run(["git", "-C", str(folder), "mv", source, target], capture_output=True, check=True)
            else:
                old.rename(new)
            renamed[old.resolve()] = new.resolve()
    return renamed


def rewrite_links(root: Path, skip: set[Path], renamed: dict[Path, Path]) -> int:
    """Rewrite the links of the Markdown files under a root, but those of the folders skipped, that name a renamed file; the number of files changed."""
    changed: int = 0
    for current, dirs, files in os.walk(root):
        dirs[:] = [name for name in dirs if not name.startswith(".") and (Path(current) / name).resolve() not in skip]
        for name in files:
            if not name.endswith(".md"):
                continue
            path: Path = Path(current) / name

            def replace(match: re.Match[str]) -> str:
                target: str = match.group(2)
                file, _, anchor = target.partition("#")
                if re.match(r"[a-z][a-z0-9+.-]*:", file):
                    return match.group(0)
                new_file: Path | None = renamed.get((path.parent / file).resolve())
                if new_file is None:
                    return match.group(0)
                return match.group(1) + file[: -len(Path(file).name)] + new_file.name + (f"#{anchor}" if anchor else "")

            text: str = path.read_text(encoding="utf-8")
            new: str = LINK_TARGET.sub(replace, text)
            if new != text:
                path.write_text(new, encoding="utf-8", newline="\n")
                changed += 1
    return changed


def add_hub_name(config: Path) -> str | None:
    """Add `name:` to a `hub.yml` with none, before its `specshub:`, the name of the folder of the root of the hub in kebab-case, which names
    the counters of the IDs of its products and its rule sets (SpecificationsHub-BR-1); the name added, or None."""
    if not config.is_file():
        return None
    text: str = config.read_text(encoding="utf-8")
    if re.search(r"^name:", text, re.MULTILINE):
        return None
    name: str = re.sub(r"[^a-z0-9]+", "-", config.parent.parent.resolve().name.lower()).strip("-") or "hub"
    at: re.Match[str] | None = re.search(r"^specshub:", text, re.MULTILINE)
    position: int = at.start() if at else len(text)
    config.write_text(text[:position] + f"name: {name}\n" + text[position:], encoding="utf-8", newline="\n")
    return name


def raise_version(files: list[Path], version: str) -> int:
    """Raise `specshub:` of each version of FROM_VERSIONS to the version of the skill in the files that name it; the number of files changed."""
    changed: int = 0
    for path in files:
        if not path.is_file():
            continue
        text: str = path.read_text(encoding="utf-8")
        new: str = VERSION_LINE.sub(lambda match: f'{match.group(1)}"{version}"', text, count=1)
        if new != text:
            path.write_text(new, encoding="utf-8", newline="\n")
            changed += 1
    return changed


def add_rules_sections(folders: list[Path]) -> int:
    """Put the rules of each file of a rule set under `## Rules`, inserted before its first `###` heading when it has no `##` section, as RuleSet-BR-1
    has them since 0.21; the number of files changed."""
    changed: int = 0
    for top in folders:
        if not top.is_dir():
            continue
        for current, dirs, files in os.walk(top):
            dirs[:] = sorted(name for name in dirs if not name.startswith("."))
            folder: Path = Path(current)
            if rule_set_at(folder) is None:
                continue
            for name in sorted(files):
                if not name.endswith(".md") or name == index_name():
                    continue
                path: Path = folder / name
                lines: list[str] = path.read_text(encoding="utf-8").split("\n")
                fenced: bool = False
                first: int | None = None
                for number, line in enumerate(lines):
                    if line.startswith("```"):
                        fenced = not fenced
                    elif not fenced and line.startswith("## "):
                        first = None
                        break
                    elif not fenced and line.startswith("### ") and first is None:
                        first = number
                if first is None:
                    continue
                lines[first:first] = [f"## {RULES_SECTION}", ""]
                path.write_text("\n".join(lines), encoding="utf-8", newline="\n")
                changed += 1
    return changed


def move_design_systems(folders: list[Path]) -> int:
    """Move the `- ds: <name>` of the shells of a product into the body of its `design/_index.md`, after the sentence of what it holds, as Design-BR-2
    has it since 0.21; a shell keeps its `ds` when the shells name different ones, or the index already names one, which the checker reports; the
    number of products changed."""
    changed: int = 0
    for top in folders:
        if not top.is_dir():
            continue
        for current, dirs, _ in os.walk(top):
            dirs[:] = sorted(name for name in dirs if not name.startswith("."))
            design: Path = Path(current) / "design"
            readme: Path = design / index_name()
            channels: Path = design / "channels"
            if not (readme.is_file() and channels.is_dir()):
                continue
            named: list[tuple[Path, list[str], int, str]] = []
            for shell in sorted(channels.glob("*/Shell.md")):
                lines: list[str] = shell.read_text(encoding="utf-8").split("\n")
                for number, line in enumerate(lines):
                    if (match := SHELL_DS.fullmatch(line)) is not None:
                        named.append((shell, lines, number, match.group(1)))
                        break
            if not named or len({name for *_, name in named}) > 1:
                continue
            index: list[str] = readme.read_text(encoding="utf-8").split("\n")
            if any(SHELL_DS.fullmatch(line) for line in index):
                continue
            # After the title, and the sentence of what it holds, with a blank line before
            title: int = next((number for number, line in enumerate(index) if line.startswith("# ")), 0)
            sentence: int = next((number for number in range(title + 1, len(index)) if index[number].strip()), title)
            end: int = next((number for number in range(sentence, len(index)) if not index[number].strip()), len(index))
            index[end:end] = ["", f"- ds: {named[0][3]}"]
            readme.write_text("\n".join(index), encoding="utf-8", newline="\n")
            for shell, lines, number, _ in named:
                del lines[number]
                shell.write_text("\n".join(lines), encoding="utf-8", newline="\n")
            changed += 1
    return changed


def move_hub_folder(root: Path) -> list[str]:
    """Move the folder of a hub of 0.23 or before, `.uspecs/`, to `.specshub/`, its `specshub.yml` named `hub.yml`, a file at a time, by `git mv`
    where git tracks it, and remove `.uspecs/` when it is left empty; the files moved, by their paths from the root. Nothing when the root has
    `.specshub/hub.yml` already, or no `.uspecs/specshub.yml`; a file whose new path is taken is left, with a note, and so is a `.uspecs/` beside
    `.specshub/hub.yml`, which nothing reads."""
    old: Path = root / OLD_HUB_FOLDER
    new: Path = root / HUB_FOLDER
    if (old / OLD_HUB_YML).is_file() and (new / HUB_YML).is_file():
        NOTES.append(f"{OLD_HUB_FOLDER}/ is beside {HUB_FOLDER}/{HUB_YML}, and nothing reads it: merge what it holds into {HUB_FOLDER}/ by hand, and remove {OLD_HUB_FOLDER}/")
    if not (old / OLD_HUB_YML).is_file() or (new / HUB_YML).is_file():
        return []
    new.mkdir(exist_ok=True)
    moved: list[str] = []
    for path in sorted(old.iterdir()):
        target: Path = new / (HUB_YML if path.name == OLD_HUB_YML else path.name)
        if target.exists():
            NOTES.append(f"{OLD_HUB_FOLDER}/{path.name} is left, as {HUB_FOLDER}/{target.name} is there already; merge them by hand, and remove {OLD_HUB_FOLDER}/")
            continue
        move(path, target)
        moved.append(f"{HUB_FOLDER}/{target.name}")
    if old.is_dir() and not any(old.iterdir()):
        old.rmdir()
    return moved


def rename_viewer_folders(folders: list[Path], root: Path) -> int:
    """Rename the folder of the viewer of the anatomy in each design system under the folders, `.specshub/` before 0.24, to `.anatomy/`: a folder
    `.specshub/` with `anatomy.css` or `anatomy.js`, and with no `hub.yml`, so that the folder of a hub is never taken for one; its copies of the
    viewer moved by `git mv` where git tracks them, or removed when `.anatomy/` has them already, as `uspecs.py fix` writes them again, and the
    folder removed when it is left empty. The lines of `.gitattributes` of the repository that mark the old copies are moved with them. The number
    of folders renamed. The design systems of the Library of the hub are taken too, when `fix` runs on a product alone, as its pages are written
    with the viewer of the design system of the Library that they draw with."""
    renamed: int = 0
    hub: Path = (root / HUB_FOLDER).resolve()
    library: Path | None = library_of(root.resolve())
    tops: list[Path] = [*folders, *([library] if library is not None and all(library.resolve() != top.resolve() for top in folders) else [])]
    for top in tops:
        if not top.is_dir():
            continue
        for current, dirs, _ in os.walk(top):
            dirs[:] = sorted(name for name in dirs if not name.startswith(".") or name == HUB_FOLDER)
            folder: Path = Path(current)
            if folder.name != HUB_FOLDER:
                continue
            dirs[:] = []
            viewer: list[Path] = [folder / name for name in (VIEWER_CSS, VIEWER_JS) if (folder / name).is_file()]
            if folder.resolve() == hub or (folder / HUB_YML).exists() or not viewer:
                continue
            target: Path = folder.parent / ANATOMY_FOLDER
            target.mkdir(exist_ok=True)
            for path in viewer:
                if (target / path.name).exists():
                    remove(path)
                else:
                    move(path, target / path.name)
            if not any(folder.iterdir()):
                folder.rmdir()
            renamed += 1
    move_viewer_attributes(root)
    return renamed


def move_viewer_attributes(root: Path) -> int:
    """Mark the copies of the viewer in `.anatomy/` as generated in `.gitattributes` at the root of the repository of a hub, in place of the lines
    that marked them in `.specshub/` before 0.24, when the old copy is gone and the new one is there (BR-31); the number of lines changed."""
    repository: Path | None = repository_of(root)
    if repository is None or not (repository / GITATTRIBUTES).is_file():
        return 0
    file: Path = repository / GITATTRIBUTES
    with file.open(encoding="utf-8", newline="") as handle:
        text: str = handle.read()
    changed: int = 0

    def replace(match: re.Match[str]) -> str:
        nonlocal changed
        # A quoted pattern escapes `\\` and `\"`, as git reads it
        folder: str = re.sub(r'\\(["\\])', r"\1", match.group(2)) if match.group(1) else match.group(2)
        if (repository / folder[1:] / HUB_FOLDER / match.group(3)).exists() or not (repository / folder[1:] / ANATOMY_FOLDER / match.group(3)).exists():
            return match.group(0)
        changed += 1
        return f"{match.group(1)}{folder}{ANATOMY_FOLDER}/{match.group(3)}{match.group(4)}"

    lines: list[str] = text.split("\n")
    new: str = "\n".join(OLD_VIEWER_LINE.sub(replace, line.rstrip("\r")) + ("\r" if line.endswith("\r") else "") for line in lines)
    if changed:
        file.write_text(new, encoding="utf-8", newline="")
    return changed


def ignored(root: Path, path: str) -> bool:
    """Whether git ignores a path under the root of a hub, by every `.gitignore` of its repository, the path there or not; False with no git."""
    try:
        return subprocess.run(["git", "-C", str(root), "check-ignore", "-q", "--no-index", path], capture_output=True).returncode == 0
    except OSError:
        return False


def proposal_folders(root: Path, folders: list[Path]) -> list[str]:
    """The folder of the proposals beside each `.coverage.md` under the folders of the specifications, at any depth but in no folder whose name
    starts with a dot, relative to the root, so that git reads every `.gitignore` on the way to it; the checker reads nothing of a coverage."""
    found: list[str] = []
    base: Path = root.resolve()
    for folder in folders:
        for current, dirs, files in os.walk(folder):
            dirs[:] = sorted(name for name in dirs if not name.startswith("."))
            here: Path = Path(current).resolve()
            if COVERAGE in files and here.is_relative_to(base):
                found.append((here / PROPOSALS_FOLDER).relative_to(base).as_posix())
    return found


def ignored_proposals_note(root: Path, folders: list[Path]) -> None:
    """A note when the repository ignores `.proposals/`, the folder of 0.27, beside a coverage under the folders of the specifications, or, when
    none has a coverage yet, under the root; the migration edits no `.gitignore`."""
    if repository_of(root) is None:
        return
    found: list[str] = proposal_folders(root, folders)
    hidden: list[str] = [folder for folder in found if ignored(root, f"{folder}/P-1-x.md")] if found else [PROPOSALS_FOLDER] if ignored(root, f"x/{PROPOSALS_FOLDER}/P-1-x.md") else []
    if hidden:
        NOTES.append(f".gitignore of the repository ignores {', '.join(f'{folder}/' for folder in hidden)}, the folder of 0.27 beside .coverage.md that holds the proposals to improve the model: name {PROPOSALS_FOLDER}/, as {ANATOMY_FOLDER}/ is, so that git keeps them")


def ignored_hub_note(root: Path) -> None:
    """A note when the repository of a hub ignores `.specshub/` or `.anatomy/`, the folders of 0.24, as git reads every `.gitignore` of it, or,
    with no git, when `.gitignore` at the root of the hub names `.uspecs/`, the folder of a hub before 0.24; the migration edits none of them."""
    file: Path = root / ".gitignore"
    if repository_of(root) is not None:
        hidden: list[str] = [name for name, path in ((HUB_FOLDER, f"{HUB_FOLDER}/{HUB_YML}"), (ANATOMY_FOLDER, f"x/{ANATOMY_FOLDER}/{VIEWER_JS}")) if ignored(root, path)]
        if hidden:
            NOTES.append(f".gitignore of the repository ignores {' and '.join(f'{name}/' for name in hidden)}, the folder{'s' if len(hidden) > 1 else ''} of 0.24: name {HUB_FOLDER}/ in place of {OLD_HUB_FOLDER}/, and {ANATOMY_FOLDER}/, the folder of the viewer of the anatomy, where it names {HUB_FOLDER}/ for it")
    elif file.is_file() and OLD_HUB_IGNORED.search(file.read_text(encoding="utf-8")):
        NOTES.append(f".gitignore names {OLD_HUB_FOLDER}/, the folder of a hub before 0.24: name {HUB_FOLDER}/ in its place, and {ANATOMY_FOLDER}/, the folder of the viewer of the anatomy, where it names {HUB_FOLDER}/ for it")


def before_questions(file: Path) -> bool:
    """Whether a file names a version of before 0.35 in its `specshub:` line, whose `// TODO` marks are not migrated yet."""
    found: re.Match[str] | None = re.search(r'^specshub:\s*"?0\.(\d+)"?\s*$', file.read_text(encoding="utf-8"), re.MULTILINE) if file.is_file() else None
    return found is not None and int(found.group(1)) < 35


def before_version(index: Path) -> bool:
    """Whether an index has a line that names a version that the migration raises."""
    return index.is_file() and VERSION_LINE.search(index.read_text(encoding="utf-8")) is not None


def migrate_marks(root: Path, folders: list[Path], indexes: list[Path], config: Path | None) -> int:
    """The `// TODO` marks of each product of before 0.35, by the frontmatter of its root index, and of each project of a hub of before 0.35,
    written as open questions, numbered in each; the marks of an issue, which are no open questions, stay; how many marks."""
    marks: int = 0
    for index in indexes:
        if before_questions(index):
            marks += migrate_folder(index.parent, {"issues"})[1]
    if config is not None and before_questions(config):
        for top in folders:
            for spec in sorted(top.glob("*/*.md")):
                if spec.stem == spec.parent.name and not is_product(spec.parent):
                    marks += migrate_folder(spec.parent, {"issues"})[1]
    return marks


def migrate_project_issues(root: Path, folders: list[Path], skip: set[Path]) -> int:
    """The issues of before 0.35 of every project, whose body starts with `// TODO(<who>):`, written in the form of 0.35 and renamed
    `I-<n>.md`, with the links of the hub that name them; how many issues."""
    people: set[str] = {path.stem for top in folders for path in (top / LIBRARY_ORIGINS).glob("*.md") if not path.name.startswith("_")}
    renamed: dict[Path, Path] = {}
    for top in folders:
        for spec in sorted(top.glob("*/*.md")):
            if spec.stem == spec.parent.name and not is_product(spec.parent):
                renamed |= migrate_issues(spec.parent, people)
    if renamed:
        rewrite_links(root, skip, renamed)
        NOTES.append(f"{len(renamed)} issue(s) written as `I-<n>.md` of each project, the fields in an alert of severity `medium`, which their owners set, and the owner a Stakeholder of the Library where the mark named one; the links of the hub to them rewritten, those from outside it are not")
    return len(renamed)


def drop_versions(indexes: list[Path], version: str) -> int:
    """Take the version out of the root index of each product that a hub at 0.38 or later names, as `hub.yml` names it for all of them, with the
    frontmatter that it is alone in; left are a version newer than the skill, or too old for the migration, a frontmatter with anything else, and the
    products of a hub newer than the skill, all of which the checks report; the number of files changed."""
    changed: int = 0
    for index in indexes:
        text: str = index.read_text(encoding="utf-8") if index.is_file() else ""
        lines: list[str] = text.split("\n")
        named: str = (frontmatter(lines) or {}).get("specshub", "")
        if not only_version(lines) or (VERSION.fullmatch(named) and not version_key(FIRST_RAISED) <= version_key(named) <= version_key(version)):
            continue
        hub: HubVersion | None = hub_version_of(index.parent)
        if hub is None or not hub.version or not version_key(HUB_ALONE) <= version_key(hub.version) <= version_key(version):
            continue
        end: int = next(at for at, line in enumerate(lines) if at and line.strip() == "---")
        index.write_text("\n".join(lines[end + 1:]).lstrip("\n"), encoding="utf-8", newline="\n")
        changed += 1
    return changed


def migrate(root: Path, folders: list[Path], skip: set[Path], config: Path | None, version: str) -> tuple[int, int, int, int, int, int, int]:
    """Rename the indexes of the folders of the specifications, rewrite the links under the root that name them, raise the version in the
    indexes renamed and in `hub.yml`, put the rules of the files of rule sets under `## Rules`, move the `ds` of the shells into `design/_index.md`,
    and migrate the design to the classes of 0.22; how many indexes, files of links, versions, files of rules, products with shells, channels, and
    designs it changed."""
    renamed: dict[Path, Path] = rename_indexes(folders)
    links: int = rewrite_links(root, skip, renamed) if renamed else 0
    # The frontmatter of the root index of a product names the version, wherever under the folders the product is
    # Hidden folders under each are skipped, not those above it, such as a hub in `.repos/`
    indexes: list[Path] = [
        Path(current) / index_name() for top in folders if top.is_dir() for current, _, files in os.walk(top)
        if index_name() in files and not any(part.startswith(".") for part in Path(current).relative_to(top).parts)
    ]
    # The marks of before 0.35, read while the versions are not raised yet
    questions: int = migrate_marks(root, folders, indexes, config)
    if questions:
        NOTES.append(f"{questions} `// TODO` mark(s) written as open questions, `Q-<n>` of each product and project, of severity `medium`, which their owners set; a quote and a problem where the mark gave them, a `todo:` for each missing")
    migrate_project_issues(root, folders, skip)
    versions: int = raise_version([config] if config else [], version)
    # Once the hub names the new version, its products name none; those in no hub have theirs raised
    if dropped := drop_versions(indexes, version):
        NOTES.append(f"the version taken out of {dropped} product(s), as `{HUB_YML}` names it for all the specifications of the hub")
    # A hub newer than the skill is left to a newer one, which has to know what its products were written in
    hubs: dict[Path, HubVersion | None] = {index: hub_version_of(index.parent) for index in indexes if before_version(index)}
    versions += raise_version([index for index, hub in hubs.items() if hub is None or not hub.version or version_key(hub.version) <= version_key(version)], version)
    rules: int = add_rules_sections(folders)
    systems: int = move_design_systems(folders)
    channels, designs = migrate_design(folders)
    return len(renamed), links, versions, rules, systems, channels, designs
