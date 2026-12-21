"""The issues of a project, each a file `issues/I-<n>.md`: its title, `# I-<n>: <what is wrong>`, then a GitHub alert with its fields, coloured by
its severity (Issue-BR-1); and the migration of an issue of before 0.35, whose body started with a `// TODO(<who>):` mark."""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path

from .md import Bullet, parse_doc, prose
from .questions import ALERT_OF

ISSUE_SERIES: str = "I"
ISSUE_ID: re.Pattern[str] = re.compile(r"I-[1-9][0-9]*")
ISSUE_FILE: re.Pattern[str] = re.compile(r"I-[1-9][0-9]*\.md")
ISSUE_TITLE: re.Pattern[str] = re.compile(r"#\s+(I-[1-9][0-9]*):\s+(\S.*)")
ISSUE_ALERT: re.Pattern[str] = re.compile(r"> \[!(CAUTION|WARNING|NOTE|TIP|IMPORTANT)\]\s*")
ISSUE_FIELD: re.Pattern[str] = re.compile(r">\s?- ([a-z_]+):\s*(.*)")
ISSUE_FIELDS: tuple[str, ...] = ("owner", "severity", "path", "subsystem", "consequence", "fix")
ISSUE_REQUIRED: frozenset[str] = frozenset({"owner", "severity", "path", "consequence", "fix"})
# The first line of the body of an issue of before 0.35, who fixes it and how
LEGACY_MARK: re.Pattern[str] = re.compile(r"// TODO\(([^)]*)\):?\s*(.*)")
BULLET: re.Pattern[str] = re.compile(r"- ([a-z_]+):\s*(.*)")
LINK: re.Pattern[str] = re.compile(r"\[([^\]]+)\]\(([^)\s]+)\)")
RULE: str = "Issue-BR-1"


@dataclass
class IssueHead:
    """The alert of an issue: its kind, its fields by name, each with its line, and what is wrong with them."""

    alert: str | None = None
    fields: dict[str, Bullet] = field(default_factory=lambda: {})
    faults: list[tuple[int, str]] = field(default_factory=lambda: [])


def read_head(lines: list[str], start: int, end: int) -> IssueHead:
    """The alert after the title of an issue, from the line `start`, counted from 0, up to `end`."""
    head = IssueHead()
    index: int = start
    while index < end and not lines[index].strip():
        index += 1
    alert: re.Match[str] | None = ISSUE_ALERT.fullmatch(lines[index]) if index < end else None
    if alert is None:
        if index < end and LEGACY_MARK.fullmatch(lines[index].strip()):
            head.faults.append((index + 1, f"since 0.35 an issue has its fields in an alert, `> [!WARNING]`, then `> - owner: …`, in place of `// TODO(<who>):`; `uspecs.py fix` migrates it"))
        else:
            head.faults.append((min(index, end - 1) + 1 if end > start else start + 1, f"an issue has its fields in an alert under its title, `> [!CAUTION]` or `> [!WARNING]`, then `> - owner: …`, one per line"))
        return head
    head.alert = alert.group(1)
    alert_line: int = index + 1
    index += 1
    while index < end and lines[index].startswith(">"):
        entry: re.Match[str] | None = ISSUE_FIELD.fullmatch(lines[index])
        if entry is None or entry.group(1) not in ISSUE_FIELDS or entry.group(1) in head.fields:
            head.faults.append((index + 1, f"a line of the alert of an issue is a field, once, one of {', '.join(ISSUE_FIELDS)}: {lines[index]}"))
        else:
            name: str = entry.group(1)
            head.fields[name] = Bullet(f"{name}: {entry.group(2).strip()}", index + 1)
        index += 1
    for name in ISSUE_FIELDS:
        if name in ISSUE_REQUIRED and name not in head.fields:
            head.faults.append((alert_line, f"no `> - {name}:` in the alert"))
    severity: str = value(head.fields.get("severity"))
    if severity and severity not in ALERT_OF:
        head.faults.append((alert_line, f"the severity of an issue is `high`, `medium`, or `low`, and `{severity}` is none"))
    elif severity and ALERT_OF[severity] != head.alert:
        head.faults.append((alert_line, f"an issue of severity `{severity}` is a `[!{ALERT_OF[severity]}]`, not a `[!{head.alert}]`"))
    return head


def value(bullet: Bullet | None) -> str:
    """The value of a field of an issue, after its name."""
    return bullet.text.partition(":")[2].strip() if bullet is not None else ""


def highest_issue(folder: Path) -> int:
    """The highest number of the issues of a project, by the names of their files."""
    issues: Path = folder / "issues"
    numbers: list[int] = [int(path.stem[2:]) for path in issues.glob("I-*.md") if ISSUE_FILE.fullmatch(path.name)] if issues.is_dir() else []
    return max(numbers, default=0)


def owner_link(who: str, people: set[str]) -> str:
    """The owner of an issue of before 0.35, from who its mark named: their link as it was, or the Stakeholder of the Library whose ID is the
    name with its spaces and case aside, e.g. `Payments team` for `PaymentsTeam`; the name as it was when none is."""
    who = who.strip()
    if who.startswith("["):
        return who
    key: str = re.sub(r"[^a-z0-9]", "", who.lower())
    found: str | None = next((person for person in sorted(people) if re.sub(r"[^a-z0-9]", "", person.lower()) == key), None)
    return f"[library/{found}]" if found is not None else who


def migrate_issue(text: str, number: int, people: set[str]) -> str | None:
    """An issue of before 0.35 written in the form of 0.35, as `I-<n>`: its title with its ID, its mark and its bullets made the alert, of
    severity `medium`, its details after; None when it has no title, or its body starts with no `// TODO(<who>):`."""
    lines: list[str] = text.splitlines()
    if not lines or not lines[0].startswith("# "):
        return None
    title: str = lines[0][2:].strip()
    index: int = 1
    while index < len(lines) and not lines[index].strip():
        index += 1
    who, fix = "", ""
    mark: re.Match[str] | None = LEGACY_MARK.fullmatch(lines[index].strip()) if index < len(lines) else None
    if mark is None:
        # Only an issue of before 0.35 is migrated, by the mark that starts its body
        return None
    who, fix = mark.group(1), mark.group(2).strip()
    index += 1
    while index < len(lines) and not lines[index].strip():
        index += 1
    bullets: dict[str, str] = {}
    while index < len(lines) and (bullet := BULLET.fullmatch(lines[index])) is not None:
        bullets[bullet.group(1)] = bullet.group(2).strip()
        index += 1
    fields: list[tuple[str, str]] = [("owner", owner_link(who, people) if who else ""), ("severity", "medium")]
    fields += [(name, bullets[name]) for name in ("path", "subsystem", "consequence") if name in bullets]
    fields += [(name, text) for name, text in bullets.items() if name not in ISSUE_FIELDS]
    fields.append(("fix", fix))
    rest: list[str] = lines[index:]
    while rest and not rest[0].strip():
        rest = rest[1:]
    out: list[str] = [f"# I-{number}: {title}", "", f"> [!{ALERT_OF['medium']}]", *[f"> - {name}: {text}".rstrip() for name, text in fields]]
    if rest:
        out += ["", *rest]
    return "\n".join(out) + "\n"


def listed_issues(main: Path) -> list[Path]:
    """The files of `issues/` that `## Issues` of the main file of a project links, in its order."""
    if not main.is_file():
        return []
    doc = parse_doc(main)
    section = next((section for section in doc.sections if section.title == "Issues"), None)
    if section is None:
        return []
    found: list[Path] = []
    for _, line in prose(doc.lines[section.start : section.end]):
        link: re.Match[str] | None = LINK.match(line[2:]) if line.startswith("- ") else None
        if link is not None:
            found.append((main.parent / link.group(2)).resolve())
    return found


def migrate_issues(folder: Path, people: set[str]) -> dict[Path, Path]:
    """The issues of a project of before 0.35, written in the form of 0.35, numbered after the highest `I-<n>` of the project, in the order of
    `## Issues`, then of their names; each renamed `I-<n>.md`, and its line of `## Issues` titled by it; the files renamed, by their old paths."""
    issues: Path = folder / "issues"
    if not issues.is_dir():
        return {}
    main: Path = folder / f"{folder.name}.md"
    listed: list[Path] = listed_issues(main)
    old: list[Path] = sorted((path.resolve() for path in issues.glob("*.md") if not ISSUE_FILE.fullmatch(path.name)), key=lambda path: (path not in listed, listed.index(path) if path in listed else 0, path.name))
    renamed: dict[Path, Path] = {}
    number: int = highest_issue(folder)
    titles: dict[str, str] = {}
    for path in old:
        raw: bytes = path.read_bytes()
        text: str = raw.decode("utf-8")
        written: str | None = migrate_issue(text.replace("\r\n", "\n"), number + 1, people)
        if written is None:
            continue
        number += 1
        target: Path = path.with_name(f"I-{number}.md")
        target.write_text(written, encoding="utf-8", newline="\r\n" if b"\r\n" in raw else "\n")
        path.unlink()
        renamed[path] = target.resolve()
        titles[path.name] = f"I-{number}: {written.splitlines()[0].partition(': ')[2]}"
    if renamed and main.is_file():
        # The line of `## Issues` that links each is titled by its ID as well; its link is rewritten with the others of the hub
        raw = main.read_bytes()
        text = raw.decode("utf-8")
        for name, title in titles.items():
            text = re.sub(rf"^(- )\[[^\]]*\](\((?:\./)?issues/{re.escape(name)}\))", lambda match, title=title: f"{match.group(1)}[{title}]{match.group(2)}", text, flags=re.MULTILINE)
        main.write_text(text.replace("\r\n", "\n"), encoding="utf-8", newline="\r\n" if b"\r\n" in raw else "\n")
    return renamed
