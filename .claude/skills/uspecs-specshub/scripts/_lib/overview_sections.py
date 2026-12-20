"""The sections of the overview of a specification, `.overview.md`, on its contexts, variations, settings, journeys, and state flow."""

from __future__ import annotations

from pathlib import Path

from .checks_logic import LogicChecks
from .format import CONDITION, FOUNDATION, MUTUAL_STYLE
from .items import Item, field_value, groups_of, variants_of
from .md import LABEL, natural, table


class Sections(LogicChecks):
    """The sections of the overview on the contexts, the variations, the settings, the journeys, and the state flow."""

    def contexts(self) -> list[str]:
        contexts: list[Item] = self.of_kind("Context")
        if not contexts:
            return []
        use_cases: list[Item] = self.of_kind("UC")
        rows: list[list[str]] = [
            [
                self.link(context),
                context.description,
                ", ".join(self.link(use_case) for use_case in use_cases if use_case.home_context == context.id),
            ]
            for context in contexts
        ]
        lines: list[str] = table(["Context", "Responsibility", "Use cases"], rows)
        uses: dict[tuple[str, str], dict[str, set[Path]]] = self.uses()
        number: dict[str, str] = {context.qid: f"c{index}" for index, context in enumerate(contexts)}

        def arrow_label(elements: dict[str, set[Path]]) -> str:
            """The label of an arrow: the two elements that the downstream links in the most files, ties by ID, then how many are left."""
            ranked: list[str] = sorted(elements, key=lambda qid: (-len(elements[qid]), natural(self.by_qid[qid].id)))
            return ", ".join(self.by_qid[qid].id for qid in ranked[:2]) + (f" +{len(ranked) - 2}" if len(ranked) > 2 else "")

        between: list[tuple[tuple[str, str], dict[str, set[Path]]]] = sorted(
            ((pair, elements) for pair, elements in uses.items() if pair[0] in number and pair[1] in number), key=lambda entry: entry[0]
        )
        pairs: dict[tuple[str, str], dict[str, set[Path]]] = dict(between)
        users: dict[str, set[str]] = {}
        for upstream, downstream in pairs:
            users.setdefault(upstream, set()).add(downstream)
        foundations: list[str] = [qid for qid in number if len(users.get(qid, set())) > FOUNDATION]

        def arrows_of(entities: bool, foundation: str | None) -> list[tuple[tuple[str, str], dict[str, set[Path]]]]:
            """The arrows of a graph of the context map, of the exposed Entities, or of the exposed value types: of a foundation context, or,
            with None, of the others."""
            return [
                (pair, kept)
                for pair, elements in between
                if (pair[0] == foundation if foundation is not None else pair[0] not in foundations)
                and (kept := {qid: files for qid, files in elements.items() if self.is_entity(self.by_qid[qid]) == entities})
            ]

        # The graphs in their order, each with the line before it, its title, and its arrows
        graphs: list[tuple[str | None, str, list[tuple[tuple[str, str], dict[str, set[Path]]]]]] = [
            (None, "Exposed entities, which the downstream refers to and reads:", arrows_of(True, None)),
            (None, "Conformist value types, which the downstream adopts as they are, each to keep in its context, or to move to the model of the product:", arrows_of(False, None)),
        ]
        for qid in foundations:
            lead: str = f"Foundation context {self.link(self.by_qid[qid])}, which {len(users[qid])} other contexts link, a candidate for an Open Host Service, which the technical design decides."
            graphs.append((lead, f"The exposed entities of {self.link(self.by_qid[qid])}:", arrows_of(True, qid)))
            graphs.append((None, f"The Conformist value types of {self.link(self.by_qid[qid])}:", arrows_of(False, qid)))
        drawn: list[set[tuple[str, str]]] = [{pair for pair, _ in arrows} for _, _, arrows in graphs]
        mutual_pairs: list[tuple[str, str]] = sorted({(min(pair), max(pair)) for pair in pairs if (pair[1], pair[0]) in pairs})
        # An arrow of mutually dependent contexts is red where its loop shows whole, in a graph with the arrow back; a loop that no graph
        # shows whole is red wherever its arrows are, so that none is hidden
        red: list[set[tuple[str, str]]] = [set() for _ in graphs]
        for first, second in mutual_pairs:
            loop: set[tuple[str, str]] = {(first, second), (second, first)}
            whole: list[int] = [index for index, pairs_drawn in enumerate(drawn) if loop <= pairs_drawn]
            for index in whole or range(len(graphs)):
                red[index] |= loop & drawn[index]

        def graph(index: int) -> list[str]:
            """A graph of the context map, with its arrows in red where they are; none when it has no arrow."""
            lead, title, arrows = graphs[index]
            if not arrows:
                return [""] + [lead] if lead else []
            nodes: list[str] = [qid for qid in number if any(qid in pair for pair, _ in arrows)]
            styled: list[str] = [str(position) for position, (pair, _) in enumerate(arrows) if pair in red[index]]
            return [
                *(["", lead] if lead else []),
                "",
                title,
                "",
                "```mermaid",
                "flowchart LR",
                *[f'  {number[qid]}["{qid}"]' for qid in nodes],
                *[f'  {number[upstream]} -->|"{arrow_label(elements)}"| {number[downstream]}' for (upstream, downstream), elements in arrows],
                *([f"  linkStyle {','.join(styled)} {MUTUAL_STYLE}"] if styled else []),
                "```",
            ]

        if between:
            intro: str = "The context map, from what each context exposes: an arrow points from a context to a context that links what it exposes, labeled with the two elements that the downstream links in the most files, then `+N` for the rest"
            if mutual_pairs:
                intro += "; the arrows of mutually dependent contexts are in red where the arrow back is in the same graph, and everywhere when no graph has both"
            intro += "."
            if foundations:
                intro += f" A foundation context, which more than {FOUNDATION} other contexts link, has diagrams of its own, and its arrows are not in the two graphs: "
                intro += ", ".join(self.link(self.by_qid[qid]) for qid in foundations) + "."
            lines += ["", intro]
        for index in range(len(graphs)):
            lines += graph(index)
        owners: dict[Path, Item] = {}
        for item in self.items:
            if item.kind in ("UC", "ModelElement", "Context"):
                owners.setdefault(item.file, item)

        def where(files: set[Path]) -> str:
            """The items whose files link an element, by their IDs, or the files that hold no item."""
            found: list[Item] = sorted({id(item): item for path in files if (item := owners.get(path)) is not None}.values(), key=lambda item: natural(item.id))
            return ", ".join([self.link(item) for item in found] + [f"`{self.rel(path)}`" for path in sorted(files) if path not in owners])

        mutual: list[str] = []
        for first, second in mutual_pairs:
            mutual.append(f"- {self.link(self.by_qid[first])} and {self.link(self.by_qid[second])}")
            for provider, user in ((second, first), (first, second)):
                elements: dict[str, set[Path]] = pairs[(provider, user)]
                ordered: list[str] = sorted(elements, key=lambda qid: natural(self.by_qid[qid].id))
                mutual.append(f"  - {self.link(self.by_qid[user])} uses " + "; ".join(f"{self.link(self.by_qid[qid])} in {where(elements[qid])}" for qid in ordered))
        if mutual:
            intro = "To review, the mutually dependent contexts: each depends on the other, so neither changes, is built, or is released alone."
            intro += " Keep a pair where the business needs it, or drop one direction by moving what one context says to the other; each element is listed with the items that link it:"
            lines += ["", intro, "", *mutual]
        channels: list[Item] = self.of_kind("Channel")
        if channels and use_cases:
            matrix: list[list[str]] = []
            for context in contexts:
                used: set[str] = set()
                for use_case in use_cases:
                    if use_case.home_context != context.id:
                        continue
                    for label in LABEL.findall(field_value(use_case, "channels") or ""):
                        channel: Item | None = self.resolve(label)
                        if channel is not None:
                            used.add((channel.container or channel).qid)
                matrix.append([self.link(context), *["yes" if channel.qid in used else "" for channel in channels]])
            lines += ["", "The channels that the use cases of each context name:", ""]
            lines += table(["Context", *[self.link(channel) for channel in channels]], matrix)
        return lines

    def variations(self) -> list[str]:
        """Per variation, what holds in each variant: the actors, the contexts, the items, and the extensions scoped to it, through one of its groups,
        or from the variant it is within; then its groups. The columns of the actors and the contexts only when some are scoped."""
        lines: list[str] = []
        for variation in self.of_kind("Variation"):
            variants: dict[str, str | None] = variants_of(variation)
            groups: dict[str, list[str]] = groups_of(variation)
            scoped: list[tuple[Item, list[str]]] = []
            for item in self.items:
                if (scope := self.scopes(item).get(variation.qid)) is not None:
                    scoped.append((item, scope[1]))

            def column(item: Item) -> str:
                """The column that lists a scoped item."""
                if item.kind in ("Role", "ExternalSystem"):
                    return "Actors"
                return {"Context": "Contexts", "Path": "Extensions"}.get(item.kind, "Items")

            columns: list[str] = [name for name in ("Actors", "Contexts", "Items", "Extensions") if name in ("Items", "Extensions") or any(column(item) == name for item, _ in scoped)]

            def named(name: str, kind: str) -> list[Item]:
                """The items of a column whose `applies_in` names a variant, or a group of it."""
                return [item for item, values in scoped if column(item) == kind and any(value == name or name in groups.get(value, []) for value in values)]

            def holding(name: str, kind: str) -> str:
                """The links of the items of a column that hold in a variant, then those it gets from the variants it is within."""
                text: str = ", ".join(self.link(item) for item in named(name, kind))
                current: str | None = variants.get(name)
                while current is not None:
                    if inherited := named(current, kind):
                        text += f"{'; ' if text else ''}from `{current}`: " + ", ".join(self.link(item) for item in inherited)
                    current = variants.get(current)
                return text

            rows: list[list[str]] = [
                [f"`{name}`", f"`{parent}`" if parent else "", ", ".join(f"`{group}`" for group, members in groups.items() if name in members), *[holding(name, kind) for kind in columns]]
                for name, parent in variants.items()
            ]
            lines += [f"### {self.link(variation)}", "", *table(["Variant", "Within", "Groups", *columns], rows), ""]
            if groups:
                group_rows: list[list[str]] = [
                    [
                        f"`{group}`",
                        ", ".join(f"`{member}`" for member in members),
                        *[", ".join(self.link(item) for item, values in scoped if column(item) == kind and group in values) for kind in columns],
                    ]
                    for group, members in groups.items()
                ]
                lines += [*table(["Group", "Variants", *columns], group_rows), ""]
        if not lines:
            return []
        return [
            "What holds in each variant: the actors, the contexts, the items, and the extensions scoped to it, through one of its groups, or from the variant it is within.",
            "",
            *lines[:-1],
        ]

    def settings(self) -> list[str]:
        """Per field that an `applies_when` names, what holds while it has a value: a row per value as written, `not`, `has`, or `has no` before
        it, with the items and the extensions whose `applies_when` names it; an item with two conditions under both."""
        rows: dict[str, dict[str, dict[str, list[Item]]]] = {}
        for item in self.items:
            for text in self.conditions_of(item):
                if (condition := CONDITION.fullmatch(text)) is None:
                    continue
                quantifier, label, path, operator, values = condition.groups()
                # One table per field, however a file links its element
                element: Item | None = self.resolve(label)
                field: str = f"{'' if quantifier is None else quantifier + ' of '}{self.link(element) if element is not None else f'[{label}]'}.{path}"
                value: str = {"is": "", "is not": "not "}.get(operator, operator + " ") + values
                column: str = "Extensions" if item.kind == "Path" else "Items"
                rows.setdefault(field, {}).setdefault(value, {"Items": [], "Extensions": []})[column].append(item)
        lines: list[str] = []
        for field, values in sorted(rows.items(), key=lambda entry: natural(entry[0])):
            cells: list[list[str]] = [[value, *(", ".join(self.link(item) for item in found[column]) for column in ("Items", "Extensions"))] for value, found in values.items()]
            lines += [f"### {field}", "", *table(["Value", "Items", "Extensions"], cells), ""]
        if not lines:
            return []
        return ["What holds only while a setting has a value: the items and the extensions whose `applies_when` names it.", "", *lines[:-1]]

    def journeys(self) -> list[str]:
        """The Journeys, with the contexts their steps reach, in the order the steps reach them."""
        rows: list[list[str]] = []
        for journey in self.of_kind("UC"):
            if not journey.journey:
                continue
            reached: list[str] = []
            for path in journey.paths:
                for step in path.steps:
                    named: Item | None = self.by_qid.get(step.target or "")
                    if named is not None and named.home_context is not None and named.home_context not in reached:
                        reached.append(named.home_context)
            rows.append([self.link(journey), journey.name or "", ", ".join(f"[`{context}`]" for context in reached)])
        if not rows:
            return []
        lines: list[str] = table(["Journey", "Name", "Contexts"], rows)
        in_journeys: set[str] = {step.target or "" for step in self.of_kind("ReferenceStep") if step.uc is not None and step.uc.journey}
        alone: list[Item] = [use_case for use_case in self.of_kind("UC") if not use_case.journey and use_case.qid not in in_journeys]
        if alone:
            lines += ["", "To review, the use cases that no Journey names: " + ", ".join(self.link(use_case) for use_case in alone)]
        reached_channels: set[str] = {
            channel.qid
            for use_case in self.of_kind("UC")
            if use_case.qid in in_journeys
            for label in LABEL.findall(field_value(use_case, "channels") or "")
            if (channel := self.resolve(label)) is not None
        }
        unreached: list[Item] = [channel for channel in self.of_kind("Channel") if channel.qid not in reached_channels]
        if unreached:
            lines += ["", "To review, the channels of none of the use cases that Journeys name: " + ", ".join(self.link(channel) for channel in unreached)]
        return lines

    def state_flow(self) -> list[str]:
        """For each state of an Entity, the use cases whose steps set it, as an outcome, or the rule that gives it, and the use cases whose
        precondition names it."""
        set_by: dict[tuple[str, str], list[Item]] = {}
        named_by: dict[tuple[str, str], list[Item]] = {}
        entities: dict[str, Item] = {}
        for step in self.of_kind("ActionStep"):
            for outcome in step.outcomes:
                entity: Item | None = self.resolve(outcome.entity)
                if entity is not None and self.is_entity(entity) and step.uc is not None and outcome.state in self.states_of(entity, self.lifecycle_of(entity, outcome)):
                    entities[entity.qid] = entity
                    users: list[Item] = set_by.setdefault((entity.qid, outcome.state), [])
                    if step.uc not in users:
                        users.append(step.uc)
        for entity in self.of_kind("ModelElement"):
            if not self.is_entity(entity):
                continue
            for lifecycle in self.lifecycles(entity):
                rule: Item | None = self.computed_rule(entity, lifecycle)
                if rule is None:
                    continue
                for state in sorted(self.given_by_rule(entity, lifecycle) & set(self.states_of(entity, lifecycle))):
                    entities[entity.qid] = entity
                    users = set_by.setdefault((entity.qid, state), [])
                    if rule not in users:
                        users.append(rule)
        for use_case in self.of_kind("UC"):
            for entity, state in self.field_states(field_value(use_case, "precondition") or "")[0]:
                entities[entity.qid] = entity
                users = named_by.setdefault((entity.qid, state), [])
                if use_case not in users:
                    users.append(use_case)
        keys: list[tuple[str, str]] = sorted(set(set_by) | set(named_by), key=lambda key: (key[0], self.states_of(entities[key[0]]).index(key[1])))
        rows: list[list[str]] = [
            [
                f"{self.link(entities[qid])} `{state}`",
                ", ".join(self.link(use_case) for use_case in set_by.get((qid, state), [])),
                ", ".join(self.link(use_case) for use_case in named_by.get((qid, state), [])),
            ]
            for qid, state in keys
        ]
        if not rows:
            return []
        return [
            "The states of each Entity: the use cases whose steps set it, as an outcome, or the rule that gives it, and the use cases whose precondition names it.",
            "",
            *table(["State", "Set by", "Named in the precondition of"], rows),
        ]
