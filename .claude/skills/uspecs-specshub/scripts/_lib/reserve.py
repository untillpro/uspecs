"""The reservation of the next numbers of series of numbered items in a product specification, unique across every branch and every person.

A numbered item is one whose ID is the prefix of its type, any segments, and a number, e.g. `UC-12` or `R-POS-1`; a series is the numbered items
whose IDs differ only in their number, named by the rest of the ID, e.g. `UC` or `R-POS`, see the glossary of the skill. The counters are files in
the commits of the ref `refs/uspecs/ids` of the remote, no branch, so that GitHub neither lists it nor offers a pull request for it, one per
product specification or rule set and series, named by its key and the series, e.g. `shop/ordering/UC`, the name of its hub and the ID of the product, so that a folder moved keeps its counters; a specification in no hub is keyed
by its path in the repository, e.g. `products/ordering/UC`, as every specification was before. Each file holds the last number reserved; a
missing file counts as 0. The first number is the highest of the counter, of the counter under the path of the specification, which a keyed
counter takes over, and of the numbers of the series in the checkout, plus one. A reservation is a commit on that ref, pushed only while the ref is where it was
fetched; a push that another reservation beat is retried. It touches neither the working tree, nor the index, nor the current branch.

It is optimistic locking, with no lock: read the tip of the ref, build on it a commit with the new numbers, push it with a lease, the
compare-and-swap of git, which succeeds only while the ref is still at that tip, and on a lost race read again and repeat. The read cannot be
skipped: git builds a commit only on a parent it has, the commit keeps the other counters of the tree of the tip, and the new numbers follow those
in it.

The counters were on the branch `_uspecs-ids` before. The first reservation on a remote with no such ref takes over the tip of that branch, with its
history, and closes the branch in the same push: each of its counters then holds a text in place of its number, at which an older copy of the skill
stops, rather than give a number twice. A series with no counter there has no such text, and an older copy would still start it on the branch.
A remote that has the closed branch and not the ref, e.g. a fork, which gets the branches alone, starts from the branch as it was before it closed.
"""

from __future__ import annotations

import os
import random
import re
import subprocess
import tempfile
import time
import uuid
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Protocol

from .format import PREFIXES

# The ref of the counters on the remote
COUNTERS: str = "refs/uspecs/ids"
# The branch that held them before, and what each of its counters holds once they moved
OLD_COUNTERS: str = "refs/heads/_uspecs-ids"
MOVED: str = f"moved to {COUNTERS}, update the skill uspecs-specshub"
# The message of the commit that closes the branch, by which it is known as closed
CLOSED: str = f"The counters moved to {COUNTERS}"
REMOTE: str = "origin"
# The lost races a reservation retries before it gives up; each costs a fetch and a push
ATTEMPTS: int = 20
# The failures in the repository itself that a reservation retries before it gives up, see LocalRace
LOCAL_ATTEMPTS: int = 5
# A series: a prefix of the MetaModel, then segments in uppercase kebab-case that start with a letter, e.g. `UC`, `R-POS`; a segment of digits would
# read as the number of an ID
# The series of the items, and `Q`, of the open questions, which are no items
SERIES: re.Pattern[str] = re.compile(rf"(?:{'|'.join(PREFIXES.values())}|Q|I)(?:-[A-Z][A-Z0-9]*)*")
# A count of numbers to reserve, 1 or more
COUNT: re.Pattern[str] = re.compile(r"[1-9][0-9]*")
# The number of an ID, and the content of a counter
NUMBER: re.Pattern[str] = re.compile(r"[0-9]+")
# The identity of a reservation where git has none, e.g. in a fresh sandbox or in CI, where `commit-tree` would fail
IDENTITY: dict[str, str] = {
    "GIT_AUTHOR_NAME": "uspecs-specshub",
    "GIT_AUTHOR_EMAIL": "uspecs-specshub@localhost",
    "GIT_COMMITTER_NAME": "uspecs-specshub",
    "GIT_COMMITTER_EMAIL": "uspecs-specshub@localhost",
}


class Identified(Protocol):
    """An item or a rule of a rule set, by its ID."""

    @property
    def id(self) -> str: ...


class ReserveError(Exception):
    """A reservation that cannot be made, with what git said."""


class LocalRace(ReserveError):
    """A git command that failed in the repository itself, where reservations side by side write the same objects: on Windows, the second
    writer of an object gets "Permission denied" while the first one writes it. The reservation tries again, and finds the object written."""


class Git:
    """Git in the repository of a folder."""

    def __init__(self, folder: Path) -> None:
        self.folder: Path = folder
        # What git says in English, as `push` reads one message of it
        self.env: dict[str, str] = {**os.environ, "LC_ALL": "C", "LANGUAGE": ""}
        # `git var` fails where `commit-tree` would, for want of a name or an email; the person's identity is kept wherever git has one
        if self.run("var", "GIT_COMMITTER_IDENT").returncode != 0:
            self.env.update(IDENTITY)

    def run(self, *args: str, stdin: str | None = None, index: Path | None = None) -> subprocess.CompletedProcess[str]:
        """Run git in the folder; with an index, git reads and writes that file in place of the index of the repository."""
        env: dict[str, str] = self.env if index is None else {**self.env, "GIT_INDEX_FILE": str(index)}
        return subprocess.run(
            ["git", "-C", str(self.folder), *args], input=stdin, capture_output=True, encoding="utf-8", errors="replace", env=env, check=False
        )

    def out(self, *args: str, stdin: str | None = None, index: Path | None = None) -> str:
        """The output of git, or a ReserveError with what it said when it fails."""
        done: subprocess.CompletedProcess[str] = self.run(*args, stdin=stdin, index=index)
        if done.returncode != 0:
            raise ReserveError(f"git {args[0]}: {said(done)}")
        return done.stdout.strip()


def said(done: subprocess.CompletedProcess[str]) -> str:
    return (done.stderr.strip() + "\n" + done.stdout.strip()).strip()


def parse_requests(tokens: list[str]) -> list[tuple[str, int]]:
    """The series, each with the count of numbers to reserve, 1 when omitted: `G UC 4` is one G and four UCs."""
    pending: list[tuple[str, int | None]] = []
    for token in tokens:
        if COUNT.fullmatch(token):
            # A count belongs to the series right before it, which has none yet
            if not pending or pending[-1][1] is not None:
                raise ValueError(f"the count {token} follows no series")
            pending[-1] = (pending[-1][0], int(token))
        elif SERIES.fullmatch(token):
            if any(series == token for series, _ in pending):
                raise ValueError(f"the series {token} is given twice")
            pending.append((token, None))
        else:
            raise ValueError(
                f"{token}: expected a series of numbered items, such as UC, G, or R-POS, whose prefix is one of {', '.join(PREFIXES.values())},"
                " or a count after one, such as 4"
            )
    return [(series, count or 1) for series, count in pending]


def highest(items: Sequence[Identified], series: list[str]) -> dict[str, int]:
    """The highest number of each series among the IDs of the items, 0 for none."""
    numbers: dict[str, int] = dict.fromkeys(series, 0)
    for item in items:
        # `R-POS-22` is of the series `R-POS`, apart from `R-37` of `R`; `UC-12-R1`, `AR-1-1`, and `Order-BR-2` are of no series asked for
        name, _, number = item.id.rpartition("-")
        if name in numbers and NUMBER.fullmatch(number):
            numbers[name] = max(numbers[name], int(number))
    return numbers


def fetch(git: Git, remote: str, source: str = COUNTERS) -> str | None:
    """The tip of a ref of the remote, or None when it has no such ref yet. It is fetched into a ref of its own, deleted at once, with no
    FETCH_HEAD and no remote-tracking branch, so that reservations side by side in one repository, or in its worktrees, lock no ref of another."""
    # Every process writes a ref of its own name, so that no two update one ref: a shared one failed under
    # reservations at once with "cannot lock ref"; `--refmap=` keeps git from updating a
    # remote-tracking branch on its own, `refs/remotes/<remote>/_uspecs-ids` for the old branch, and
    # `--no-write-fetch-head` from writing FETCH_HEAD, which the processes of a worktree share
    ref: str = f"{COUNTERS}-{uuid.uuid4().hex}"
    done: subprocess.CompletedProcess[str] = git.run("fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "--refmap=", remote, f"+{source}:{ref}")
    if done.returncode == 0:
        try:
            return git.out("rev-parse", "--verify", f"{ref}^{{commit}}")
        finally:
            # The objects of the tip stay in the repository, which is all the commit needs; only the name goes
            git.run("update-ref", "-d", ref)
    # A fetch fails alike when the remote has no such ref, when it cannot be reached, and when the repository cannot write what it got;
    # `ls-remote --exit-code` tells them apart: 2, a remote that answered with no such ref, the first reservation, which creates it; 0, a
    # remote that has it, so the fetch failed in the repository
    listed: int = git.run("ls-remote", "--exit-code", remote, source).returncode
    if listed == 2:
        return None
    if listed == 0:
        raise LocalRace(f"cannot fetch {source} from {remote}: {said(done)}")
    raise ReserveError(f"cannot fetch {source} from {remote}: {said(done)}")


def counter(git: Git, tip: str | None, path: str) -> int:
    """The last number reserved in a file of the counters, 0 when it has no such file."""
    # `--full-tree`: git runs in the specification, and `ls-tree` would read the path relative to it otherwise
    if tip is None or not (entry := git.out("ls-tree", "--full-tree", tip, "--", path)):
        return 0
    # An entry is `<mode> <type> <object>\t<path>`
    text: str = git.out("cat-file", "blob", entry.split()[2])
    if not NUMBER.fullmatch(text):
        raise ReserveError(f"{path} of the counters at {tip} holds {text!r}, not a number")
    return int(text)


def commit(git: Git, tip: str | None, files: Mapping[str, int | str], message: str) -> str:
    """A commit on the tip that writes the files, each holding its number, or a text, built in an index of its own; a random ID in its message makes it
    unlike the commit of any other reservation, even one of the same numbers in the same second, so that only its own push can put it there."""
    try:
        # A temporary index, so that the index and the working tree of the checkout stay as they are
        with tempfile.TemporaryDirectory() as temp:
            index: Path = Path(temp) / "index"
            # The tree of the tip first, so that the commit keeps the counters it does not change
            if tip is not None:
                git.out("read-tree", tip, index=index)
            for path, content in files.items():
                blob: str = git.out("hash-object", "-w", "--stdin", stdin=f"{content}\n")
                # A path with folders, e.g. `products/ordering/UC`, gets its trees from `write-tree`
                git.out("update-index", "--add", "--cacheinfo", f"100644,{blob},{path}", index=index)
            tree: str = git.out("write-tree", index=index)
        # Two reservations of the same numbers, by one person, in the same second, would build the same commit, and the push of the second would
        # find the ref at its commit already, as if it were its own: the random ID makes every commit one reservation's alone
        return git.out("commit-tree", tree, *(["-p", tip] if tip is not None else []), "-m", message, "-m", f"Reservation: {uuid.uuid4().hex}")
    except ReserveError as error:
        # It only reads and writes the repository: two reservations on one tip write the same blobs and trees at once
        raise LocalRace(str(error)) from error


def close(git: Git, old: str) -> str:
    """A commit on the tip of the old branch that writes in each counter where they moved, at which an older copy of the skill stops."""
    paths: list[str] = [path for path in git.out("ls-tree", "-r", "-z", "--name-only", "--full-tree", old).split("\0") if path]
    return commit(git, old, dict.fromkeys(paths, MOVED), CLOSED)


def is_closed(git: Git, old: str) -> bool:
    """Whether the tip of the old branch is the commit that closed it."""
    return git.out("log", "-1", "--format=%s", old) == CLOSED


def push(git: Git, remote: str, tip: str | None, new: str, old: str | None = None) -> bool:
    """Push the commit only while the ref is at the tip, or missing when there is none, and, with the tip of the old branch, close that branch in
    the same push, both or neither; False when another push moved one of them first. A failed push is judged by where the ref is after it, not by what git says, which differs between a lease that fails, a race on the server, and versions."""
    # The lease is the compare-and-swap: the remote takes the commit only while the ref is at the tip; an empty value, only while it is missing
    lease: str = f"--force-with-lease={COUNTERS}:{tip or ''}"
    update: str = f"{new}:{COUNTERS}"
    done: subprocess.CompletedProcess[str]
    if old is None:
        done = git.run("push", lease, remote, update)
    else:
        closing: tuple[str, str] = (f"--force-with-lease={OLD_COUNTERS}:{old}", f"{close(git, old)}:{OLD_COUNTERS}")
        done = git.run("push", "--atomic", lease, closing[0], remote, update, closing[1])
        if "not support --atomic" in done.stderr:
            # One after the other then, the branch closed first, so that no older copy reserves in between; were the second push to fail, the next
            # reservation finds the branch closed, and starts from what it held
            done = git.run("push", closing[0], remote, closing[1])
            if done.returncode == 0:
                done = git.run("push", lease, remote, update)
    if done.returncode == 0:
        return True
    now: str | None = fetch(git, remote)
    # At its own commit: the push went through, though git failed after it, e.g. on the local remote-tracking branch
    if now == new:
        return True
    # Elsewhere: another reservation came first, and this one is built on an old tip
    if now != tip:
        return False
    # An older copy of the skill reserved on the old branch meanwhile, or another reservation closed it
    if old is not None and fetch(git, remote, OLD_COUNTERS) not in (old, None):
        return False
    # Still at the tip: no one moved it, and the remote refused the push itself, e.g. for want of rights
    raise ReserveError(f"cannot push {COUNTERS} to {remote}: {said(done)}")


def span(series: str, first: int, count: int) -> str:
    return f"{series}-{first}" if count == 1 else f"{series}-{first}..{series}-{first + count - 1}"


def reserve(root: Path, items: Sequence[Identified], remote: str, requests: list[tuple[str, int]], key: str | None = None) -> list[str]:
    """Reserve the next numbers of the series in the product specification or the rule set at the root, whose items are given, all in one push, or
    none; the IDs, in the order of the requests. Its counters are named by the key, e.g. `shop/ordering`, or, with none, by its path."""
    git = Git(root)
    # The path of the specification in its repository, e.g. `products/ordering`, which named its counters before they were keyed by the hub, and
    # names them still with no key, wherever the repository is checked out
    path_base: str = git.out("rev-parse", "--show-prefix").rstrip("/")
    base: str = key or path_base
    # The IDs written already, by hand too, or on this branch and not merged yet, which the counters may not know
    numbers: dict[str, int] = highest(items, [series for series, _ in requests])
    local_failures: int = 0
    for attempt in range(ATTEMPTS):
        try:
            # Read: the tip of the ref, as it is now, or of the branch that held the counters before, which it takes over
            tip: str | None = fetch(git, remote)
            old: str | None = fetch(git, remote, OLD_COUNTERS) if tip is None else None
            parent: str | None = tip or old
            if old is not None and is_closed(git, old):
                # Closed, and no ref: another reservation pushed both between the two fetches, and the push of this one then fails and is
                # repeated; or the remote never had the ref, and what the branch held before it closed is the last that is known
                parent, old = git.out("rev-parse", "--verify", f"{old}^"), None
            # Update: after the higher of the counter and the numbers of the checkout, the numbers of each series, its counter set to the last
            files: dict[str, int] = {}
            firsts: list[int] = []
            for series, count in requests:
                path: str = f"{base}/{series}" if base else series
                # A keyed counter not written yet takes over the one under the path, so that no number reserved before is given again
                by_path: int = counter(git, parent, f"{path_base}/{series}" if path_base else series) if key and path != f"{path_base}/{series}" else 0
                first: int = max(counter(git, parent, path) or by_path, numbers[series]) + 1
                files[path] = first + count - 1
                firsts.append(first)
            spans: str = ", ".join(span(series, first, count) for (series, count), first in zip(requests, firsts))
            # Push: all the counters in one commit, so that the numbers are reserved all, or none
            if push(git, remote, tip, commit(git, parent, files, f"Reserve {base or '.'} {spans}"), old):
                return [f"{series}-{first + n}" for (series, count), first in zip(requests, firsts) for n in range(count)]
        except LocalRace:
            # A failure in the repository is retried too, but fewer times: one that persists, e.g. a full disk, is no race
            local_failures += 1
            if local_failures == LOCAL_ATTEMPTS:
                raise
        # Repeat: after a pause that grows, and is random, so that the reservations that lost do not race again in step
        time.sleep(random.uniform(0.1, 0.3) * (attempt + 1))
    raise ReserveError(f"another reservation moved {COUNTERS} first, {ATTEMPTS} times")
