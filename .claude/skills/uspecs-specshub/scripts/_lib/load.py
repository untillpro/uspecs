"""The loading of a specification from its folder: the product, its glossary, its contexts, and their features and use cases."""

from __future__ import annotations

import re
from collections import Counter
from functools import partial
from pathlib import Path

from .format import (
    index_name, index_missing,
    CHANNEL_LIST, CONTENTS, DESCRIPTIONS, DESIGN_FOLDER, EXTENSION, GLOSSARY,
    OUTCOME, OUTCOMES, OUTCOME_LIST, PREFIXED, REFERENCE_STEP, REQUIREMENTS, ROOT_ENTRIES, STEP, STEP_CHANNELS, SUB_BULLET,
    TYPED,
)
from .items import Field, Item, OutcomeRef, Term, todo_texts
from .questions import questions_in
from .load_design import DesignLoader
from .md import (
    FIELD_LINE, FIELD_TEXT, INLINE_LINK, LABEL, TRAILING_LINKS, Bullet, Doc, Section,
)


class Loader(DesignLoader):
    """A SpecsHub specification loaded from its folder."""

    def load(self) -> None:
        readme: Path = self.root / index_name()
        if not readme.is_file():
            self.error(self.root, 0, "BR-19", "a specification has an index that holds its ProductSpecification")
            return
        self.load_product(root_doc := self.doc(readme))
        self.listing.append((root_doc, self.root))
        self.readmes.append((root_doc, None))
        for entry in self.entries(self.root):
            if entry.name not in ROOT_ENTRIES and entry.name != index_name():
                self.error(entry, 0, "BR-12", "not part of the format of a SpecsHub specification")
        for name in [*PREFIXED, *TYPED]:
            if (self.root / name).is_dir():
                self.load_subfolders(self.root / name, partial(self.load_kinds_folder, name=name))
        if (self.root / "channels").is_dir():
            self.load_subfolders(self.root / "channels", partial(self.load_item_folder, kind="Channel"))
        if (self.root / "variations").is_dir():
            self.load_subfolders(self.root / "variations", partial(self.load_item_folder, kind="Variation"))
        if (self.root / "model").is_dir():
            self.model = Item("Model", "model", self.root / "model" / index_name(), 1, qid="model")
            self.load_subfolders(self.root / "model", partial(self.load_item_folder, kind="ModelElement", container=self.model))
        if (self.root / "journeys").is_dir():
            self.load_subfolders(self.root / "journeys", partial(self.load_use_cases, context=None))
        if (self.root / "contexts").is_dir():
            self.load_contexts(self.root / "contexts")
        if (self.root / DESIGN_FOLDER).is_dir():
            self.load_design(self.root / DESIGN_FOLDER)
        self.load_library_origins()
        if (self.root / GLOSSARY).is_file():
            self.load_glossary(self.root / GLOSSARY)
        self.qualify()
        for index in self.indexes:
            self.resolve_rows(index)

    def load_glossary(self, path: Path) -> None:
        """`glossary.md`: a `###` per term, each under the `##` section it belongs to; its terms are no items (Glossary-BR-1)."""
        self.glossary = self.doc(path)
        # Its text before its first `##`: a line that is the link of a `glossary.md` alone takes that glossary whole (Glossary-BR-3)
        sections: list[Section] = self.glossary.sections
        first: int = sections[0].start if sections and sections[0].level == 1 else 0
        last: int = next((section.line - 1 for section in sections if section.level > 1), len(self.glossary.lines))
        for index, line in enumerate(self.glossary.lines[first:last]):
            found: re.Match[str] | None = INLINE_LINK.fullmatch(line.strip())
            if found is not None and Path(found.group(1).partition("#")[0]).name == GLOSSARY:
                self.glossary_link = (first + index + 1, found.group(1))
                break
        section: str | None = None
        for heading in self.glossary.sections[1:]:
            if heading.level == 2:
                section = heading.title
            elif heading.level == 3:
                body: list[str] = self.glossary.lines[heading.start : heading.end]
                self.terms.append(Term(heading.title, section, heading.line, heading.anchor, body, todo_texts(body), questions_in(body, heading.start + 1)))

    def load_product(self, doc: Doc) -> None:
        title: Section | None = self.check_title(doc)
        if title is None:
            return
        product = Item("ProductSpecification", "", doc.path, title.line, title.title)
        self.read_fields(doc, title, product)
        self.product = product
        for section in doc.sections[1:]:
            if not (section.level == 2 and section.title in (CONTENTS, CONTENTS.lower())):
                self.error(doc.path, section.line, "BR-19", f"the root index holds the ProductSpecification and its `## {CONTENTS}`")

    def load_features(self, folder: Path) -> None:
        """The `verification/` of a context, or one of its subfolders: the `.feature` files of its Scenarios, the items its _index.md indexes."""
        features: list[Path] = []
        for entry in self.entries(folder):
            if entry.is_file() and entry.suffix == ".feature":
                self.load_feature(entry, False)
                features.append(entry)
            elif entry.name != index_name() and not entry.is_dir():
                self.error(entry, 0, "BR-12", "the `verification/` of a context holds its index, the `.feature` files of Scenarios, and its subfolders")
        self.register_index(folder, "Feature", [], grouped=True, features=features)

    def load_use_cases(self, folder: Path, context: str | None) -> None:
        ids: set[str] = set()
        for entry in self.entries(folder):
            if entry.name == index_name() or entry.is_dir():
                continue
            if entry.is_file() and entry.suffix == ".md":
                if (use_case := self.load_use_case(self.doc(entry), context)) is not None:
                    ids.add(use_case.id)
            else:
                self.error(entry, 0, "BR-12", "a folder of use cases holds its index, a file per use case, and its subfolders")
        self.register_index(folder, "UC", [item for item in self.items if item.kind == "UC" and item.id in ids and item.file.parent == folder], grouped=True)

    def load_contexts(self, folder: Path) -> None:
        """`contexts/`: a folder per Context, and an index that indexes them."""
        names: set[str] = set()
        for entry in self.entries(folder):
            if entry.name == index_name():
                continue
            if entry.is_dir():
                names.add(entry.name)
                self.load_context(entry)
            else:
                self.error(entry, 0, "BR-12", f"`{folder.name}/` holds its index and a folder per Context")
        self.check_index(folder, names)

    def load_context(self, folder: Path) -> None:
        """The folder of a Context."""
        if not (folder / index_name()).is_file():
            self.error(folder, 0, "BR-11", index_missing())
            return
        doc: Doc = self.doc(folder / index_name())
        self.listing.append((doc, folder))
        self.readmes.append((doc, None))
        title: Section | None = self.check_title(doc)
        if title is None:
            return
        if title.title != folder.name:
            self.error(doc.path, title.line, "Context-BR-1", "the title of a context is its ID, the name of its folder")
        context = Item("Context", folder.name, doc.path, title.line)
        self.read_fields(doc, title, context)
        context.todos = todo_texts(doc.lines[: title.end])
        context.questions = questions_in(doc.lines[: title.end], 1)
        self.items.append(context)
        for section in doc.sections[1:]:
            if not (section.level == 2 and section.title in (CONTENTS, CONTENTS.lower())):
                self.error(doc.path, section.line, "BR-15", f"the index of a Context holds it and its `## {CONTENTS}`; its ModelElements are files in `model/`")
        for entry in self.entries(folder):
            if entry.name == index_name():
                continue
            if entry.name == "model" and entry.is_dir():
                self.load_subfolders(entry, partial(self.load_item_folder, kind="ModelElement", container=context))
            elif entry.name == "uc" and entry.is_dir():
                self.load_subfolders(entry, partial(self.load_use_cases, context=folder.name))
            elif entry.name == "verification" and entry.is_dir():
                self.load_subfolders(entry, self.load_features)
            else:
                self.error(entry, 0, "BR-12", "a context folder holds its index, `model/`, `uc/`, and `verification/`")

    def load_use_case(self, doc: Doc, context: str | None) -> Item | None:
        title: Section | None = self.check_title(doc)
        if title is None:
            return None
        uc_id, name = self.split_title(doc, title)
        use_case = Item("UC", uc_id, doc.path, title.line, name)
        use_case.home_context = context
        use_case.journey = context is None
        self.read_fields(doc, title, use_case)
        use_case.todos = todo_texts(doc.lines[: title.end])
        use_case.questions = questions_in(doc.lines[: title.end], 1)
        self.items.append(use_case)
        if doc.path.stem != uc_id:
            self.error(doc.path, title.line, "BR-13", "a use case file is named by the ID of its use case")
        in_requirements: bool = False
        for section in doc.sections[1:]:
            if section.level == 2 and section.title == REQUIREMENTS:
                in_requirements = True
            elif section.level == 2:
                in_requirements = False
                self.load_path(doc, section, use_case)
            elif section.level == 3 and in_requirements:
                requirement: Item = self.make_item(doc, section, "UCRequirement")
                requirement.uc = use_case
            else:
                self.error(doc.path, section.line, "UseCase-BR-8", f"a use case has `##` paths and `## {REQUIREMENTS}` with `###` UCRequirements")
        return use_case

    def load_path(self, doc: Doc, section: Section, use_case: Item) -> None:
        core: str = section.title
        labels: list[str] = []
        if trailing := TRAILING_LINKS.fullmatch(section.title):
            core = trailing.group(1)
            labels = LABEL.findall(trailing.group(2))
        if core == "main":
            label, condition = "main", None
        elif extension := EXTENSION.fullmatch(core):
            label, condition = extension.group(1), extension.group(2)
        else:
            self.error(doc.path, section.line, "Path-BR-1", "a path heading is `main`, or `<label>. <condition>`")
            return
        path = Item("Path", f"{use_case.id}-{label}", doc.path, section.line, condition, section.anchor)
        path.uc = use_case
        path.label = label
        path.upstreams = [self.upstream(doc, item_label, section.line) for item_label in labels]
        path.todos = todo_texts(doc.lines[section.start - 1 : section.end])
        path.questions = questions_in(doc.lines[section.start - 1 : section.end], section.start)
        use_case.paths.append(path)
        self.items.append(path)
        expected: int = 1
        current: Item | None = None
        for index in range(section.start, section.end):
            line: str = doc.lines[index]
            if step := STEP.fullmatch(line):
                number: int = int(step.group(1))
                if number != expected:
                    self.error(doc.path, index + 1, "Path-BR-3", f"the steps of a path are numbered from 1; expected {expected}")
                expected = number + 1
                current = self.load_step(doc, index + 1, step.group(2), path, str(number) if label == "main" else f"{label}{number}")
            elif current is not None and (sub := SUB_BULLET.fullmatch(line)):
                if channels := STEP_CHANNELS.fullmatch(sub.group(1)):
                    self.read_channels(doc, index + 1, (channels.group(1) or "").strip(), current)
                else:
                    self.read_outcomes(doc, index + 1, sub.group(1), current)
            elif field_match := FIELD_LINE.fullmatch(line):
                text_match = FIELD_TEXT.fullmatch(field_match.group(0)[2:])
                if text_match is not None:
                    path.fields[text_match.group(1)] = Field((text_match.group(2) or "").strip(), index + 1, Bullet(line[2:], index + 1))

    def read_channels(self, doc: Doc, line: int, value: str, step: Item) -> None:
        """The `- channels:` sub-bullet of an ActionStep: links to the channels it happens on, some of those of its use case."""
        if step.kind != "ActionStep":
            self.error(doc.path, line, "ActionStep-BR-12", "`- channels:` is a sub-bullet of an ActionStep; a use case that a step names has channels of its own")
        elif step.channels:
            self.error(doc.path, line, "ActionStep-BR-12", "a step has one `- channels:`")
        elif not CHANNEL_LIST.fullmatch(value):
            self.error(doc.path, line, "ActionStep-BR-12", "`- channels:` of a step is links to channels of its use case separated by commas, e.g. [`Kiosk`]")
        else:
            step.channels = LABEL.findall(value)
            step.channels_line = line

    def read_outcomes(self, doc: Doc, line: int, text: str, step: Item) -> None:
        """The `- outcomes:` sub-bullet of an ActionStep: links to Entities, each with `new` or `deleted`, its fields, and its state in backticks, if any."""
        match = OUTCOMES.fullmatch(text)
        if match is None or step.kind != "ActionStep":
            self.error(doc.path, line, "Outcome-BR-1", "the sub-bullets of a step are `- outcomes:` and `- channels:`, under an ActionStep")
            return
        if step.outcomes:
            self.error(doc.path, line, "Outcome-BR-1", "a step has one `- outcomes:`")
            return
        value: str = (match.group(1) or "").strip()
        if not OUTCOME_LIST.fullmatch(value):
            self.error(doc.path, line, "Outcome-BR-1", "`- outcomes:` is links to Entities separated by commas, each with `new` or `deleted` before it when it creates or deletes, its field after a dot, or two or more in parentheses after a dot, and its state in backticks, if any")
            return
        step.outcomes = [
            OutcomeRef(
                f"`{outcome.group(2)}`", outcome.group(5), line, [outcome.group(3)] if outcome.group(3) else (outcome.group(4) or "").split(", ") if outcome.group(4) else [],
                outcome.group(1),
            )
            for outcome in OUTCOME.finditer(value)
        ]

    def load_step(self, doc: Doc, line: int, text: str, path: Item, label: str) -> Item:
        use_case: Item | None = path.uc
        assert use_case is not None
        step_id: str = f"{use_case.id}-{label}"
        if reference := REFERENCE_STEP.fullmatch(text):
            step = Item("ReferenceStep", step_id, doc.path, line, reference.group(2))
            step.target = reference.group(1)
            if trailing_links := TRAILING_LINKS.fullmatch(text):
                step.cites = LABEL.findall(trailing_links.group(2))
        else:
            body: str = text
            if trailing := TRAILING_LINKS.fullmatch(text):
                body = trailing.group(1)
            step = Item("ActionStep", step_id, doc.path, line, body)
            if trailing is not None:
                step.upstreams = [self.upstream(doc, item_label, line) for item_label in LABEL.findall(trailing.group(2))]
            if actor := re.match(r"\[`([^`]+)`\] ", body):
                step.actor = actor.group(1)
            elif body.startswith("System "):
                step.actor = "System"
            else:
                self.error(doc.path, line, "ActionStep-BR-2", "an ActionStep starts with its actor: a linked Actor, or `System`")
        step.uc = use_case
        step.path = path
        step.label = label
        path.steps.append(step)
        self.items.append(step)
        return step

    def check_index(self, folder: Path, expected: set[str]) -> None:
        """The _index.md of `contexts/`: a bullet per context, which links it."""
        readme: Path = folder / index_name()
        if not readme.is_file():
            self.error(folder, 0, "BR-11", index_missing())
            return
        doc: Doc = self.doc(readme)
        self.check_title(doc)
        self.readmes.append((doc, DESCRIPTIONS["contexts"]))
        listed: list[str] = [label.strip("`") for label, _ in doc.labels if label.startswith("`")]
        for name in sorted(expected - set(listed)):
            self.error(readme, 1, "BR-17", f"the index does not list {name}")
        for name in sorted(set(listed) - expected):
            self.error(readme, 1, "BR-17", f"the index lists {name}, which is not in its folder")
        for name, count in Counter(listed).items():
            if count > 1:
                self.error(readme, 1, "BR-17", f"the index lists {name} more than once")
