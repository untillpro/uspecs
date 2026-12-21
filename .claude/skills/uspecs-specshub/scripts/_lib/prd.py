"""A SpecsHub specification, with all it does: its loading, its fixes, its checks, and its overview."""

from __future__ import annotations

from pathlib import Path

from .format import index_name
from .overview import Overview


class Prd(Overview):
    """A SpecsHub specification loaded from its folder, with its fixes, its checks, and its overview."""

    # Whether all of it was read, as no crash ended its load; what was read before one keeps its errors
    whole: bool = False

    def load(self) -> None:
        super().load()
        self.whole = True

    def read(self) -> None:
        """Load it, a crash kept when its `crashes` keep them."""
        with self.crashes.at(self.root / index_name()):
            self.load()

    def check(self) -> None:
        if not self.check_version():
            return
        root: Path = self.root / index_name()
        for doc in self.docs:
            with self.crashes.at(doc.path, 1):
                self.check_links(doc)
                self.check_identifiers(doc)
        for step in self.of_kind("ActionStep"):
            with self.crashes.at(step.file, step.line):
                self.check_actors(step)
        if self.product is not None:
            with self.crashes.at(root):
                self.check_fields(self.product)
        for item in self.items:
            kind: str = item.kind
            for check_item, holds in (
                (self.check_id, True),
                (self.check_fields, True),
                (self.check_upstreams, True),
                (self.check_approved_todos, True),
                (self.check_questions, True),
                (self.check_deferred, True),
                (self.check_model_element, kind == "ModelElement"),
                (self.check_element_rule, item.element is not None),
                (self.check_role, kind == "Role"),
                (self.check_role_group, kind == "RoleGroup"),
                (self.check_use_case, kind == "UC"),
                (self.check_variation, kind == "Variation"),
            ):
                if holds:
                    with self.crashes.at(item.file, item.line):
                        check_item(item)
        for check in (
            self.check_variations, self.check_settings, self.check_context_scopes, self.check_actor_scopes,
            self.check_cited, self.check_lifecycles, self.check_computed,
            self.check_reached, self.check_grants, self.check_channel_grants, self.check_product_model,
            self.check_exposes, self.check_logic, self.check_design,
            self.check_glossary, self.check_question_ids, self.check_overview, self.check_marked,
        ):
            with self.crashes.at(root):
                check()
        checked: set[int] = set()
        for doc, _ in self.listing:
            if id(doc) not in checked:
                checked.add(id(doc))
                with self.crashes.at(doc.path, 1):
                    self.check_generated(doc)
        with self.crashes.at(root):
            self.check_descriptions()
