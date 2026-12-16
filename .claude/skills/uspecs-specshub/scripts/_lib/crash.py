"""What crashed as a specification was checked: kept, so that the other checks go on, and reported as an error, so that it never looks like a
check that passed. A crash is a fault of the checker, but for a file that is no text in UTF-8, and for what the system refused."""

from __future__ import annotations

import os
import traceback
from collections.abc import Callable, Generator
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path
from types import FrameType

from .md import Doc

SCRIPTS: Path = Path(__file__).resolve().parent.parent
# How many more files an error names, of a fault that crashed on many
NAMED: int = 3


@dataclass
class Crash:
    """A check or a load that crashed: the file and the line that it was on, what it raised, where in the checker, and the error of Python,
    whole."""

    path: Path
    line: int
    error: Exception
    where: str
    trace: str
    # It is no fault of the checker, but a file that is no text in UTF-8, or a refusal of the system
    outside: bool

    @property
    def what(self) -> str:
        said: str = " ".join(str(self.error).split())
        return type(self.error).__name__ + (f": {said}" if said else "")


def file_read(error: Exception) -> Path | None:
    """The file that could not be read: the one that the system names, or the one that pathlib was reading."""
    if isinstance(error, OSError):
        named: object = error.filename
        return Path(named) if isinstance(named, str) and Path(named).is_absolute() else None
    readers: list[object] = [frame.f_locals.get("self") for frame, _ in traceback.walk_tb(error.__traceback__)]
    return next((reader for reader in reversed(readers) if isinstance(reader, Path)), None) if isinstance(error, UnicodeDecodeError) else None


def file_in(frame: FrameType) -> Path | None:
    """The file that a function of the checker was on, from its variables `path`, `file`, `doc`, or `config`."""
    for name in ("path", "file", "doc", "config"):
        value: object = frame.f_locals.get(name)
        if isinstance(value, Doc):
            return value.path
        # Unlike `Path.is_file`, it raises nothing when the system refuses to look
        if isinstance(value, Path) and os.path.isfile(value):
            return value
    return None


class Crashes:
    """The crashes of one run. With `keep`, a crash is kept, and the run goes on after the block that it ended; without it, as in a command
    that acts on what it reads, such as `approve`, it goes up, and ends the run."""

    def __init__(self, keep: bool = False) -> None:
        self.keep: bool = keep
        self.found: list[Crash] = []

    @contextmanager
    def at(self, path: Path, line: int | None = None) -> Generator[None]:
        """Guards a block that checks, or loads, a file, at a line of it; with no line, a block that may read other files too, and the crash is
        at the one that the checker was on, when it can tell."""
        try:
            yield
        except Exception as error:
            if not self.keep:
                raise
            # The first two are this function and the one with the block
            frames: list[tuple[FrameType, int]] = [frame for frame in traceback.walk_tb(error.__traceback__) if Path(frame[0].f_code.co_filename).resolve().is_relative_to(SCRIPTS)]
            frame, number = frames[-1]
            read: Path | None = file_read(error)
            if read is not None:
                path, line = read, line if line is not None and read == path else 1
            elif line is None:
                path, line = next(((found, 1) for inner, _ in reversed(frames[2:]) if (found := file_in(inner))), (path, line or 1))
            # A file that the checker took to be there, and is not, is a fault of its own; a program that is not, is none
            outside: bool = read is not None if isinstance(error, UnicodeDecodeError) else isinstance(error, OSError) and not (isinstance(error, FileNotFoundError) and read is not None)
            where: str = f"{Path(frame.f_code.co_filename).name}:{number}, {frame.f_code.co_name}"
            self.found.append(Crash(path, line, error, where, "".join(traceback.format_exception(error)), outside))

    def errors(self, rel: Callable[[Path], str]) -> list[tuple[Path, int, str, str]]:
        """An error per fault, the file and the line that it crashed on first, what it says, with some of the other files, and the error of
        Python; and one per file that is no text in UTF-8, as each is to be saved again."""
        faults: dict[tuple[str, ...], list[Crash]] = {}
        for crash in self.found:
            key: tuple[str, ...] = (crash.path.as_posix(),) if crash.outside and isinstance(crash.error, UnicodeDecodeError) else (crash.where, type(crash.error).__name__)
            faults.setdefault(key, []).append(crash)
        result: list[tuple[Path, int, str, str]] = []
        for crashes in faults.values():
            first: Crash = crashes[0]
            others: list[Path] = [path for path in dict.fromkeys(crash.path for crash in crashes) if path != first.path]
            names: str = ", ".join(rel(path) for path in others[:NAMED]) + (", …" if len(others) > NAMED else "")
            also: str = f"; on {len(others)} more file(s) too: {names}" if others else ""
            unchecked: str = "what it was checking there, and what depends on it, is not checked"
            if first.outside and isinstance(first.error, UnicodeDecodeError):
                text: str = f"it is no text in UTF-8, save it again in UTF-8; {unchecked}: {first.what}"
            elif first.outside:
                text = f"the system refused what uspecs.py asked for here, a file or a program; {unchecked}: {first.what} ({first.where}){also}"
            else:
                text = f"uspecs.py crashed here, a fault of its own, not of the specification; {unchecked}: {first.what} ({first.where}){also}"
            result.append((first.path, first.line, text, first.trace))
        return result
