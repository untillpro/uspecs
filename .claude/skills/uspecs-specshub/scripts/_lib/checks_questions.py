"""The checks of the open questions and the decisions of a specification (BR-23, SpecificationItem-BR-12), and of a `// TODO` mark of before 0.35,
which `uspecs.py fix` migrates."""

from __future__ import annotations

from collections import Counter
from functools import cached_property
from pathlib import Path

from .checks_glossary import GlossaryChecks
from .format import ORIGINS
from .items import Item
from .model import MODEL
from .questions import (
    AGENT, ALERT_OF, DATE, DECIDED, DECISION_FIELDS, DECISION_REQUIRED, EVIDENCE, EVIDENCE_REQUIRED, OPEN_REQUIRED, QUESTION_ID,
    Question, is_linked, nested_questions, outside_alerts, plain, quote_file, quote_parts, readings, source_faults,
)

# The rule of the form of an open question
FORM: str = "BR-23"
LEGACY: str = (
    "since 0.35 an open question is a GitHub alert in its item, `> [!WARNING]`, then `> **Q-<n>**: question?` and its fields, an ID from "
    "`uspecs.py reserve <path> Q`; `uspecs.py fix` migrates the marks of a specification of before 0.35"
)


class QuestionChecks(GlossaryChecks):
    """The checks of the open questions and the decisions of the items and the terms of a specification."""

    @cached_property
    def plain_texts(self) -> dict[Path, str]:
        """The text of each file of the specification as it reads, its open questions and decisions aside, to find a quote in."""
        return {doc.path: plain("\n".join(outside_alerts(doc.lines))) for doc in self.docs}

    def plain_text_of(self, path: Path) -> str | None:
        """The text of a file as it reads, its open questions and decisions aside, that of the specification or another of the hub, such as a
        deliverable; None when there is no such file."""
        resolved: Path = path.resolve()
        known: str | None = self.plain_texts.get(resolved, self.plain_texts.get(path))
        if known is not None:
            return known
        if not resolved.is_file():
            return None
        return plain("\n".join(outside_alerts(resolved.read_text(encoding="utf-8").splitlines())))

    def owner_fault(self, label: str | None) -> bool:
        """Whether the owner of a question or who decided it is no Stakeholder of the specification."""
        answers: Item | None = self.resolve(label) if label is not None else None
        return answers is None or answers.kind != "Stakeholder"

    def check_question(self, file: Path, question: Question, where: str) -> None:
        """An open question has its ID, its question, its owner, a Stakeholder, its kind, its severity, and the alert of its severity, then its
        evidence: a quote that is in the item it names, or in its own file, two for a contradiction, and its problem, the readings of an
        ambiguity at least two; a decision has who decided it, when, and what (BR-23)."""
        line: int = question.line
        said: str = f"{question.id} of {where}"
        if not QUESTION_ID.fullmatch(question.id):
            self.error(file, line, FORM, f"an open question is named by its ID, `**Q-<n>**`, reserved by `uspecs.py reserve <path> Q`; {where} has `**{question.id}**`")
        if not question.text.strip():
            self.error(file, line, FORM, f"{said} has its question after its ID")
        for name in question.unknown:
            allowed: str = ", ".join(f"`{field}`" for field in (DECISION_FIELDS if question.decided else (*OPEN_REQUIRED, *EVIDENCE, "proposed")))
            self.error(file, line, FORM, f"{said} has `{name}` twice, or a field that it has none of; its fields are {allowed}")
        if question.decided:
            for name in DECISION_REQUIRED:
                if not question.fields.get(name):
                    self.error(file, line, FORM, f"the decision {said} has no `{name}`")
            if question.fields.get("decided_by") and not question.by_agent and self.owner_fault(question.owner):
                self.error(file, line, FORM, f"the decision {said} names the Stakeholder who took it, as `- decided_by: [Stakeholder]`, or `{AGENT}` when an agent took it from the sources")
            for fault in source_faults(question, lambda label: self.resolve(label) is not None):
                self.error(file, line, "BR-3", f"the decision {said} {fault}")
            if question.fields.get("decided_on") and not DATE.fullmatch(question.fields["decided_on"]):
                self.error(file, line, FORM, f"the decision {said} has its date as `YYYY-MM-DD`, not `{question.fields['decided_on']}`")
            return
        for name in OPEN_REQUIRED:
            if not question.fields.get(name):
                self.error(file, line, FORM, f"{said} has no `{name}`")
        if question.fields.get("owner") and self.owner_fault(question.owner):
            self.error(file, line, FORM, f"{said} names the Stakeholder who answers it, as `- owner: [Stakeholder]`, and `{question.fields['owner']}` is none")
        kind: str = question.fields.get("kind", "")
        if kind and kind not in MODEL.enums["ProblemKind"]:
            self.error(file, line, FORM, f"{said} has a kind of semantic problem, one of {', '.join(sorted(MODEL.enums['ProblemKind']))}, and `{kind}` is none")
        severity: str = question.fields.get("severity", "")
        if severity and severity not in MODEL.enums["Severity"]:
            self.error(file, line, FORM, f"{said} has a severity, `high`, `medium`, or `low`, and `{severity}` is none")
        elif severity and ALERT_OF[severity] != question.alert:
            self.error(file, line, FORM, f"{said}, of severity `{severity}`, is a `[!{ALERT_OF[severity]}]`, not a `[!{question.alert}]`")
        self.check_evidence(file, question, said, kind)

    def check_evidence(self, file: Path, question: Question, said: str, kind: str) -> None:
        """The quote and the problem of an open question; what is missing is an error once EVIDENCE_REQUIRED is on, a `todo:` until then."""
        faults: list[str] = [f"{said} has no `{name}`" for name in EVIDENCE if not question.entries(name)]
        quotes: list[str] = question.entries("quote")
        if kind == "ambiguity" and question.entries("problem") and len(readings(question)) < 2:
            faults.append(f"{said}, an ambiguity, lists its readings under `problem`, at least two, and `…` last when more are possible")
        # What a quote that is written gets wrong is an error, as it is no question migrated that lacks it
        wrong: list[str] = []
        if kind == "contradiction" and quotes and (len(quotes) != 2 or not all(is_linked(entry) for entry in quotes)):
            wrong.append(f"{said}, a contradiction, quotes its two statements, a sub-list, each after the link of its item, `[BR-4]: \"…\"`")
        for entry in quotes:
            parts: tuple[str | None, str] | None = quote_parts(entry)
            if parts is None:
                faults.append(f"{said} quotes in double quotes what the specification says: {entry[:60]}")
                continue
            where: str = "its file"
            text: str | None
            linked: str | None = quote_file(entry)
            if linked is not None:
                where = f"the file {linked}"
                text = self.plain_text_of(file.parent / linked)
                if text is None:
                    wrong.append(f"{said} quotes the file {linked}, which is not there")
                    continue
            elif parts[0] is not None:
                named: Item | None = self.resolve(parts[0])
                if named is None:
                    wrong.append(f"{said} quotes [{parts[0]}], which names no item of the specification")
                    continue
                if named.kind in ORIGINS:
                    wrong.append(f"{said} quotes the origin [{parts[0]}], a source; it quotes what the specification says, and names the part of the source in its problem")
                    continue
                where = f"the file of [{parts[0]}]"
                text = self.plain_texts.get(named.file, "")
            else:
                text = self.plain_texts.get(file, "")
            if plain(parts[1]) not in text:
                faults.append(f"{said} quotes \"{parts[1][:60]}\", which {where} does not say, word for word")
        for fault in wrong:
            self.error(file, question.line, FORM, fault)
        for fault in faults:
            if EVIDENCE_REQUIRED:
                self.error(file, question.line, FORM, fault)
            else:
                self.pending.append((self.rel(file), question.line, FORM, f"{fault}; accepted for now, as a question migrated from a `// TODO` may lack it"))

    def check_questions(self, item: Item) -> None:
        """The open questions and decisions of an item, and no `// TODO` mark of before 0.35 in it."""
        for question in item.questions:
            self.check_question(item.file, question, item.qid)
        for text in item.todos:
            self.item_error(item, FORM, f"{LEGACY}; {item.qid} has `// TODO{text[:50]}`")

    def check_question_ids(self) -> None:
        """Each open question and decision of the product has an ID of its own, and stands at the top level, where GitHub draws its alert;
        those of the glossary checked as an item's are."""
        found: list[Question] = [question for item in self.items for question in item.questions]
        for term in self.terms:
            for question in term.questions:
                self.check_question(self.root / "glossary.md", question, f"the term {term.name}")
                found.append(question)
            for text in term.todos:
                self.error(self.root / "glossary.md", term.line, FORM, f"{LEGACY}; the term {term.name} has `// TODO{text[:50]}`")
        for name, count in Counter(question.id for question in found).items():
            if count > 1:
                first: Question = next(question for question in found if question.id == name)
                self.pending_error(first, f"{name} names {count} open questions or decisions; each has an ID of its own")
        for doc in self.docs:
            for line in nested_questions(doc.lines, 1):
                self.error(doc.path, line, FORM, "an open question stands at the top level, out of any list, as GitHub draws no alert in one; after the steps of its path, its quote naming the step")

    def pending_error(self, question: Question, message: str) -> None:
        holder: Item | None = next((item for item in self.items if question in item.questions), None)
        self.error(holder.file if holder is not None else self.root, question.line, FORM, message)

    def open_questions_of(self, item: Item) -> list[Question]:
        """The open questions of an item, and of its paths, not the decisions."""
        return [question for holder in (item, *item.paths) for question in holder.questions if question.alert != DECIDED]
