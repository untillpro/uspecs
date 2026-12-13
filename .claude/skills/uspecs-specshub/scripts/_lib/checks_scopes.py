"""The checks of the variations of a specification, and of the scopes in which its items apply and its paths run."""

from __future__ import annotations

import re

from .checks_steps import StepChecks
from .format import APPLIES_IN, APPLIES_WHEN, GROUP, SCOPE, SCOPE_VALUE, VARIANT
from .items import Field, Item, field_value, groups_of, variants_of
from .md import LABEL, Bullet


class ScopeChecks(StepChecks):
    """The checks of the variations and the scopes."""

    def scopes(self, item: Item) -> dict[str, tuple[Item, list[str]]]:
        """The variations that the `applies_in` of an item names, by their qualified IDs, each with the values it names of it."""
        found: dict[str, tuple[Item, list[str]]] = {}
        for part in (field_value(item, APPLIES_IN) or "").split("; "):
            scope: re.Match[str] | None = SCOPE.fullmatch(part)
            variation: Item | None = self.resolve(f"`{scope.group(1)}`") if scope is not None else None
            if scope is not None and variation is not None and variation.kind == "Variation":
                found.setdefault(variation.qid, (variation, SCOPE_VALUE.findall(scope.group(2))))
        return found

    def holds_in(self, variation: Item, values: list[str]) -> set[str]:
        """The variants where values of a variation hold: the variants named, those of the groups named, and the regions within them."""
        variants: dict[str, str | None] = variants_of(variation)
        groups: dict[str, list[str]] = groups_of(variation)
        named: set[str] = {member for value in values for member in groups.get(value, [value])}
        result: set[str] = set()
        for name in variants:
            current: str | None = name
            seen: set[str] = set()
            while current is not None and current not in seen:
                if current in named:
                    result.add(name)
                    break
                seen.add(current)
                current = variants.get(current)
        return result

    def context_of(self, use_case: Item | None) -> Item | None:
        """The home context of a use case, if any."""
        if use_case is None or use_case.home_context is None:
            return None
        return next((context for context in self.of_kind("Context") if context.id == use_case.home_context), None)

    def runs_in(self, item: Item) -> dict[str, tuple[Item, list[str]]]:
        """Where a use case, a path, or a step runs: the `applies_in` of the context of its use case, that of its use case, and that of its path,
        each winning for a variation it names."""
        use_case: Item | None = self.owner(item)
        found: dict[str, tuple[Item, list[str]]] = {}
        if (context := self.context_of(use_case)) is not None:
            found.update(self.scopes(context))
        if use_case is not None:
            found.update(self.scopes(use_case))
        path: Item | None = item if item.kind == "Path" else item.path
        if path is not None:
            found.update(self.scopes(path))
        return found

    def runs_outside(self, runs: dict[str, tuple[Item, list[str]]], variation: Item, values: list[str]) -> str | None:
        """Where a site runs outside the variants where values of a variation hold: everywhere, or also in some variants; None when it runs within them."""
        holds: set[str] = self.holds_in(variation, values)
        if not holds:
            # Values that name no variant are reported by Variation-BR-2
            return None
        where: tuple[Item, list[str]] | None = runs.get(variation.qid)
        if where is None:
            return "everywhere"
        outside: set[str] = self.holds_in(variation, where[1]) - holds
        return "also in " + ", ".join(f"`{name}`" for name in sorted(outside)) if outside else None

    def check_scope(self, item: Item, value: Field) -> None:
        """An `applies_in`: a linked Variation, then its variants or groups in backticks, with `; ` before another variation."""
        if not value.value:
            self.error(item.file, value.line, "SpecificationItem-BR-7", f"`{APPLIES_IN}` has no value")
            return
        seen: set[str] = set()
        for part in value.value.split("; "):
            scope: re.Match[str] | None = SCOPE.fullmatch(part)
            if scope is None:
                self.error(item.file, value.line, "Variation-BR-7", f"`{APPLIES_IN}` is a linked Variation, then its values in backticks, separated by commas, with `; ` before another variation, e.g. [`Market`] `Austria`")
                continue
            variation: Item | None = self.resolve(f"`{scope.group(1)}`")
            if variation is None:
                # BR-9 reports a link that names no item
                continue
            if variation.kind != "Variation":
                self.error(item.file, value.line, "Variation-BR-7", f"`{APPLIES_IN}` names a Variation first; [`{scope.group(1)}`] is a {variation.kind}")
                continue
            if variation.qid in seen:
                self.error(item.file, value.line, "Variation-BR-7", f"`{APPLIES_IN}` names {variation.qid} more than once")
            seen.add(variation.qid)
            known: set[str] = set(variants_of(variation)) | set(groups_of(variation))
            for name in SCOPE_VALUE.findall(scope.group(2)):
                if name not in known:
                    self.error(item.file, value.line, "Variation-BR-2", f"`{name}` is no variant or group of {variation.qid}")

    def check_variation(self, variation: Item) -> None:
        """The form of the variants and the groups of a Variation, each name once in it, and each group of two or more of its variants."""
        lines: dict[str, list[int]] = {}

        def walk(bullets: list[Bullet]) -> None:
            for bullet in bullets:
                if (entry := VARIANT.fullmatch(bullet.text)) is None:
                    self.error(variation.file, bullet.line, "Variation-BR-7", "a variant is a PascalCase name, then `: ` and words if any; a region is nested under its variant")
                    continue
                lines.setdefault(entry.group(1), []).append(bullet.line)
                walk(bullet.children)

        variants: Field | None = variation.fields.get("variants")
        walk(variants.bullet.children if variants is not None else [])
        known: set[str] = set(lines)
        groups: Field | None = variation.fields.get("groups")
        listed: list[tuple[list[str], int]] = []
        for bullet in groups.bullet.children if groups is not None else []:
            if (entry := GROUP.fullmatch(bullet.text)) is None or bullet.children:
                self.error(variation.file, bullet.line, "Variation-BR-7", "a group is a PascalCase name, `: `, then the variants it lists, separated by commas")
                continue
            lines.setdefault(entry.group(1), []).append(bullet.line)
            listed.append(([name.strip() for name in entry.group(2).split(",")], bullet.line))
        for name, found in lines.items():
            if len(found) > 1:
                self.error(variation.file, found[1], "Variation-BR-7", f"`{name}` is named {len(found)} times in {variation.qid}")
        group_names: set[str] = set(lines) - known
        for members, line in listed:
            if len(set(members)) < 2:
                self.error(variation.file, line, "Variation-BR-6", "a group lists two or more variants")
            for member in members:
                if member in group_names:
                    self.error(variation.file, line, "Variation-BR-6", f"a group lists variants, not the group `{member}`")
                elif member not in known:
                    self.error(variation.file, line, "Variation-BR-6", f"`{member}` is no variant of {variation.qid}")

    def check_variations(self) -> None:
        """Every variant and every group is named in an `applies_in`, and an item scoped to variants is cited only where its path runs in them."""
        named: dict[str, set[str]] = {}
        for item in self.items:
            for qid, (variation, values) in self.scopes(item).items():
                groups: dict[str, list[str]] = groups_of(variation)
                named.setdefault(qid, set()).update(values, *(groups.get(value, []) for value in values))
        for variation in self.of_kind("Variation"):
            used: set[str] = named.get(variation.qid, set())
            for name in [*variants_of(variation), *groups_of(variation)]:
                if name not in used:
                    self.item_error(variation, "Variation-BR-4", f"no item names `{name}` of {variation.qid} in its `{APPLIES_IN}`, directly or through a group")
        for site in self.of_kind("UC", "Path", "ActionStep"):
            runs: dict[str, tuple[Item, list[str]]] = self.runs_in(site)
            for upstream in site.upstreams:
                source: Item | None = self.by_qid.get(upstream.id)
                if source is None:
                    continue
                for qid, (variation, values) in self.scopes(source).items():
                    if (runs_where := self.runs_outside(runs, variation, values)) is not None:
                        scope: str = ", ".join(f"`{value}`" for value in values)
                        self.error(site.file, upstream.line, "BR-27", f"{site.qid} cites {upstream.id}, which holds only in {scope} of {qid}, and runs {runs_where}; cite it where the path runs in them")

    def check_settings(self) -> None:
        """A use case, an extension, or a step that cites an item scoped to a setting, with no `applies_when` of its own or of its use case: a
        note for the author to confirm, not an error, as the tool checks the form of a condition only (SpecificationItem-BR-14)."""
        for site in self.of_kind("UC", "Path", "ActionStep"):
            use_case: Item | None = self.owner(site)
            path: Item | None = site if site.kind == "Path" else site.path
            if any(self.conditions_of(part) for part in (use_case, path) if part is not None):
                continue
            for upstream in site.upstreams:
                source: Item | None = self.by_qid.get(upstream.id)
                if source is not None and (conditions := self.conditions_of(source)):
                    self.notes.append(f"{self.rel(site.file)}:{upstream.line}: {site.qid} cites {upstream.id}, which holds only when {'; '.join(conditions)}, and has no `{APPLIES_WHEN}`; confirm that it runs only then")

    def check_context_scopes(self) -> None:
        """A use case of a scoped context, its extensions, and its requirements name only variants within the scope of the context."""
        for site in self.of_kind("UC", "Path", "UCRequirement"):
            context: Item | None = self.context_of(self.owner(site))
            bounds: dict[str, tuple[Item, list[str]]] = self.scopes(context) if context is not None else {}
            for qid, (variation, values) in self.scopes(site).items():
                if context is None or qid not in bounds:
                    continue
                beyond: set[str] = self.holds_in(variation, values) - self.holds_in(variation, bounds[qid][1])
                if beyond:
                    within: str = ", ".join(f"`{value}`" for value in bounds[qid][1])
                    names: str = ", ".join(f"`{name}`" for name in sorted(beyond))
                    self.error(site.file, site.fields[APPLIES_IN].line, "Context-BR-11", f"{site.qid} holds in {names} of {qid}, outside {within}, where its context {context.qid} holds")

    def check_actor_scopes(self) -> None:
        """A scoped actor is the primary actor of a use case, the actor of a step, or named in a step, only where its path runs in its variants."""
        for site in self.of_kind("UC", "ActionStep"):
            if site.kind == "UC":
                primary: Field | None = site.fields.get("primary_actor")
                labels: list[str] = LABEL.findall(primary.value) if primary is not None else []
                line: int = primary.line if primary is not None else site.line
                how: str = "has the primary actor"
            else:
                labels = LABEL.findall(site.name or "")
                line = site.line
                how = "names"
            runs: dict[str, tuple[Item, list[str]]] = self.runs_in(site)
            actors: list[Item] = [actor for label in dict.fromkeys(labels) if (actor := self.resolve(label)) is not None and actor.kind in ("Role", "ExternalSystem")]
            for actor in actors:
                for qid, (variation, values) in self.scopes(actor).items():
                    if (runs_where := self.runs_outside(runs, variation, values)) is not None:
                        scope: str = ", ".join(f"`{value}`" for value in values)
                        self.error(site.file, line, "Actor-BR-3", f"{site.qid} {how} {actor.qid}, which the product deals with only in {scope} of {qid}, and runs {runs_where}; name it where the path runs in them")
