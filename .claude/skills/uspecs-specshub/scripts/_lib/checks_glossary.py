"""The checks of the glossary of a specification, of its terms, and of the glossaries of the ExternalSpecs that it links or takes whole."""

from __future__ import annotations

import re
from functools import cached_property
from pathlib import Path

from .checks_scopes import ScopeChecks
from .format import GLOSSARY, GLOSSARY_PRODUCT, GLOSSARY_TITLE, LANGUAGE, WHO
from .items import Item, field_value, kind_fault
from .md import Doc, parse_doc


# The entry of a term that is a link alone, `[Deliverable](../skill/glossary.md#deliverable)`
EXTERNAL_ENTRY: re.Pattern[str] = re.compile(r"\[[^\]]+\]\(([^)\s]+)\)")


def glossary_key(name: str) -> str:
    """A term or the name of an item as the glossary compares them: lowercase, with no spaces, hyphens, or underscores."""
    return re.sub(r"[\s_-]", "", name).lower()


class GlossaryChecks(ScopeChecks):
    """The checks of the glossary and of its terms."""

    @cached_property
    def glossary_anchors(self) -> set[str]:
        """The anchors of the headings that a link to the glossary may name: of its own, or, when it takes the glossary of an ExternalSpec
        whole by a relative link, of that one (Glossary-BR-2, Glossary-BR-3)."""
        if self.glossary is None:
            return set()
        anchors: set[str] = {section.anchor for section in self.glossary.sections}
        if self.glossary_link is not None and not re.match(r"[a-z]+:", self.glossary_link[1]):
            taken: Path = self.glossary.path.parent / self.glossary_link[1].partition("#")[0]
            if taken.is_file():
                anchors |= {section.anchor for section in parse_doc(taken).sections}
        return anchors

    def check_glossary(self) -> None:
        """The glossary: its title, `# Glossary`; a `##` per section, `Product` first, then contexts by their IDs, each once; a `###` per term within
        a section (Glossary-BR-1); each term once in its section, with an entry (Term-BR-1), and none the name of a LanguageItem, which the model
        defines (Term-BR-2); and who answers each of its `// TODO` marks, and its kind (BR-23)."""
        doc = self.glossary
        if doc is None:
            return
        if not doc.sections or doc.sections[0].level != 1 or doc.sections[0].title != GLOSSARY_TITLE:
            self.error(doc.path, 1, "Glossary-BR-1", f"the glossary starts with its title, `# {GLOSSARY_TITLE}`")
        if self.glossary_link is not None:
            self.check_taken_glossary(doc, *self.glossary_link)
        contexts: set[str] = {item.id for item in self.of_kind("Context")}
        sections: list[str] = []
        for heading in doc.sections[1:]:
            if heading.level == 2:
                if heading.title != GLOSSARY_PRODUCT and heading.title not in contexts:
                    self.error(doc.path, heading.line, "Glossary-BR-1", f"a section of the glossary is `## {GLOSSARY_PRODUCT}`, or the ID of a context; `{heading.title}` is neither")
                elif heading.title in sections:
                    self.error(doc.path, heading.line, "Glossary-BR-1", f"the section `{heading.title}` is in the glossary twice")
                elif heading.title == GLOSSARY_PRODUCT and sections:
                    self.error(doc.path, heading.line, "Glossary-BR-1", f"`## {GLOSSARY_PRODUCT}` is the first section of the glossary")
                sections.append(heading.title)
            elif heading.level > 3 or (heading.level == 3 and not sections):
                self.error(doc.path, heading.line, "Glossary-BR-1", "a term of the glossary is a `###` under the `##` of its section, and its entry has no heading of its own")
        defined: dict[str, Item] = {}
        for item in self.items:
            if item.kind in LANGUAGE:
                for name in (item.id, item.name or ""):
                    if name:
                        defined.setdefault(glossary_key(name), item)
        seen: set[tuple[str | None, str]] = set()
        for term in self.terms:
            key: str = glossary_key(term.name)
            if (term.section, key) in seen:
                self.error(doc.path, term.line, "Term-BR-1", f"the term {term.name} is in the section `{term.section}` twice")
            seen.add((term.section, key))
            if not any(line.strip() for line in term.body):
                self.error(doc.path, term.line, "Term-BR-1", f"the term {term.name} has an entry: its definition, the link of the item it names otherwise, the link of its heading in an external glossary, or a `// TODO`")
            self.check_external_term(doc, term.name, term.line, term.body)
            item: Item | None = defined.get(key) or defined.get(key.removesuffix("s"))
            if item is not None:
                self.error(doc.path, term.line, "Term-BR-2", f"the term {term.name} names [`{item.qid}`], which the model defines; the glossary holds the terms that the model does not define")
            for text in term.todos:
                who: re.Match[str] | None = WHO.match(text)
                answers: Item | None = self.resolve(who.group(1)) if who is not None else None
                if answers is None or answers.kind != "Stakeholder":
                    self.error(doc.path, term.line, "BR-23", f"a `// TODO` names the Stakeholder who answers it, as `// TODO([Stakeholder]): <kind>: question?`; the term {term.name} has `// TODO: {text[:50]}`")
                if (fault := kind_fault(text)) is not None:
                    self.error(doc.path, term.line, "BR-23", f"a `// TODO` has the kind of its semantic problem, `// TODO([Stakeholder]): <kind>: question?`, and {fault}; the term {term.name} has `// TODO: {text[:50]}`")

    def check_taken_glossary(self, doc: Doc, line: int, target: str) -> None:
        """A glossary that takes the glossary of an ExternalSpec whole: its title, its description, and the link of that `glossary.md` alone,
        with no anchor, under the `url` of the ExternalSpec, a relative path to a file that exists or a URL at its commit; and no section or term
        of its own (Glossary-BR-3)."""
        for heading in doc.sections[1:]:
            self.error(doc.path, heading.line, "Glossary-BR-3", f"a glossary that takes {target} whole has no section or term of its own; `{heading.title}` is one")
        fault: str | None = self.external_glossary_fault(doc, target, whole=True)
        if fault == "owner":
            self.error(doc.path, line, "Glossary-BR-3", f"the glossary takes {target}, which is in no ExternalSpec of the specification; its `url` is the folder or the URL at a commit that holds the glossary")
        elif fault == "form":
            self.error(doc.path, line, "Glossary-BR-3", f"the glossary takes a glossary whole by the link of its file, `{GLOSSARY}`, with no anchor; {target} is not one")
        elif fault == "missing":
            self.error(doc.path, line, "Glossary-BR-3", f"the glossary takes {target}, which names no file")

    def external_glossary_fault(self, doc: Doc, target: str, whole: bool) -> str | None:
        """What is wrong with a link to a glossary of an ExternalSpec of the specification, whole or at the heading of a term: `owner`, when it is
        under the `url` of none, a folder of the same repository or a URL at a commit; `form`, when it is no `glossary.md`, or has an anchor for a
        glossary taken whole, or none for a term; `missing`, when its relative file does not exist; `heading`, when that file has no heading by
        its anchor; None when it is right. A URL is checked by its prefix alone (Term-BR-4, Glossary-BR-3)."""
        url: bool = re.match(r"[a-z]+:", target) is not None
        file, _, anchor = target.partition("#")
        resolved: Path | None = None if url else (doc.path.parent / file).resolve()
        specs: list[str] = [value for spec in self.of_kind("ExternalSpec") if (value := field_value(spec, "url")) is not None]
        if url:
            owner: str | None = next((value for value in specs if target.startswith(value.rstrip("/") + "/")), None)
        else:
            owner = next((value for value in specs if not re.match(r"[a-z]+:", value) and resolved is not None
                          and resolved.is_relative_to((self.root / value).resolve())), None)
        if owner is None:
            return "owner"
        if Path(file).name != GLOSSARY or bool(anchor) == whole:
            return "form"
        if resolved is not None and not resolved.is_file():
            return "missing"
        if resolved is not None and not whole and anchor not in {section.anchor for section in parse_doc(resolved).sections}:
            return "heading"
        return None

    def check_external_term(self, doc: Doc, name: str, line: int, body: list[str]) -> None:
        """A term whose entry is a link alone to a file outside the specification, or a URL, links the heading of the term in a glossary of an
        ExternalSpec of the specification: under its `url`, a folder of the same repository, the file `glossary.md` there and its heading, or
        a URL at its commit (Term-BR-4)."""
        entry: list[str] = [text.strip() for text in body if text.strip()]
        found: re.Match[str] | None = EXTERNAL_ENTRY.fullmatch(entry[0]) if len(entry) == 1 else None
        if found is None:
            return
        target: str = found.group(1)
        if not re.match(r"[a-z]+:", target) and (doc.path.parent / target.partition("#")[0]).resolve().is_relative_to(self.root.resolve()):
            return
        fault: str | None = self.external_glossary_fault(doc, target, whole=False)
        if fault == "owner":
            self.error(doc.path, line, "Term-BR-4", f"the term {name} links {target}, which is in no ExternalSpec of the specification; its `url` is the folder or the URL at a commit that holds the glossary")
        elif fault == "form":
            self.error(doc.path, line, "Term-BR-4", f"the term {name} links a heading of a glossary, `{GLOSSARY}#<term>`; {target} is not one")
        elif fault is not None:
            self.error(doc.path, line, "Term-BR-4", f"the term {name} links {target}, which names no heading of that glossary")
