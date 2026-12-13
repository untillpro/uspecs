"""A SpecsHub specification, with all it does: its loading, its fixes, its checks, and its overview."""

from __future__ import annotations

from .overview import Overview


class Prd(Overview):
    """A SpecsHub specification loaded from its folder, with its fixes, its checks, and its overview."""

    def check(self) -> None:
        if not self.check_version():
            return
        for doc in self.docs:
            self.check_links(doc)
        for step in self.of_kind("ActionStep"):
            self.check_actors(step)
        if self.product is not None:
            self.check_fields(self.product)
        for item in self.items:
            self.check_id(item)
            self.check_fields(item)
            self.check_upstreams(item)
            self.check_approved_todos(item)
            self.check_todo_who(item)
            self.check_deferred(item)
            if item.kind == "ModelElement":
                self.check_model_element(item)
            if item.element is not None:
                self.check_element_rule(item)
            if item.kind == "Role":
                self.check_role(item)
            if item.kind == "RoleGroup":
                self.check_role_group(item)
            if item.kind == "UC":
                self.check_use_case(item)
            if item.kind == "Variation":
                self.check_variation(item)
        self.check_variations()
        self.check_settings()
        self.check_context_scopes()
        self.check_actor_scopes()
        self.check_coverage()
        self.check_cited()
        self.check_lifecycles()
        self.check_computed()
        self.check_reached()
        self.check_grants()
        self.check_channel_grants()
        self.check_product_model()
        self.check_exposes()
        self.check_references()
        self.check_cycles()
        self.check_design()
        self.check_glossary()
        self.check_overview()
        self.check_marked()
        checked: set[int] = set()
        for doc, _ in self.listing:
            if id(doc) not in checked:
                checked.add(id(doc))
                self.check_generated(doc)
        self.check_descriptions()
