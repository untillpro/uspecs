"""The checks of the use cases of a specification: their steps, with their actors and outcomes, their states and channels, and the grants that
let the actors do what the steps do."""

from __future__ import annotations

import re
from collections import Counter
from collections.abc import Iterator
from dataclasses import dataclass

from .checks_tables import TableChecks
from .format import ACTORS, ALL, APPLIES_WHEN, CHANNEL_GRANTS, WHEN, CONDITION, ENTITY_REF, OPERATIONS, ROLES, STATE_FIELDS, SYSTEM, TYPE
from .items import Field, Item, OutcomeRef, field_value
from .md import LABEL


@dataclass
class Mask:
    """A grant as a mask: who it is for, whether it is a default, what it covers and leaves out, each Entity with its fields or none for all, and its
    operations."""

    grant: Item
    actors: list[Item]
    broad: bool
    covered: list[tuple[Item, list[str] | None]]
    excluded: list[tuple[Item, list[str] | None]]
    operations: set[str]


class StepChecks(TableChecks):
    """The checks of the use cases, their steps, and the grants."""

    def check_use_case(self, use_case: Item) -> None:
        mains: list[Item] = [path for path in use_case.paths if path.label == "main"]
        if len(mains) != 1:
            self.item_error(use_case, "UseCase-BR-8", "a use case has one `## main` path")
        main_labels: set[str] = {step.label for step in mains[0].steps} if mains else set()
        step_labels: set[str] = {step.label for path in use_case.paths for step in path.steps}
        primary: Item | None = self.field_target(use_case, "primary_actor")
        acted: bool = False
        reached: set[str | None] = set()
        for path in use_case.paths:
            if not path.steps:
                self.item_error(path, "Path-BR-3", "a path has at least one step")
            if path.label != "main" and path.label[:-1] != "*" and path.label[:-1] not in step_labels:
                self.item_error(path, "Path-BR-2", f"extension {path.label} is anchored at step {path.label[:-1]}, which does not exist")
            ending: Field | None = path.fields.get("ending")
            back_to: Field | None = path.fields.get("back_to")
            if ending is not None and ending.value == "back":
                if back_to is None:
                    self.error(path.file, ending.line, "Path-BR-4", "the ending `back` needs `back_to`")
                elif back_to.value not in main_labels:
                    self.error(path.file, back_to.line, "Path-BR-4", "`back_to` is the label of a step of the main success scenario")
            elif back_to is not None:
                self.error(path.file, back_to.line, "Path-BR-4", "`back_to` is written only with the ending `back`")
            for step in path.steps:
                if step.kind == "ReferenceStep":
                    named: Item | None = self.by_qid.get(step.target or "")
                    if named is None or named.kind != "UC":
                        self.item_error(step, "ReferenceStep-BR-1", f"{step.target} names no use case")
                        continue
                    if named.journey:
                        self.item_error(step, "ReferenceStep-BR-1", "a ReferenceStep never names a Journey")
                    if step.name != named.name:
                        self.item_error(step, "ReferenceStep-BR-1", f"the text after the link is the name of {named.id}: {named.name}")
                    if not use_case.journey and named.home_context != use_case.home_context:
                        self.item_error(step, "ReferenceStep-BR-2", "in a use case with a home context, a ReferenceStep names only use cases of that same context")
                    reached.add(named.home_context)
                    if primary is not None and self.related(self.field_target(named, "primary_actor"), primary):
                        acted = True
                else:
                    if use_case.journey:
                        self.item_error(step, "UseCase-BR-5", "every step of a Journey is a ReferenceStep")
                    reached.add(use_case.home_context)
                    self.check_outcomes(step)
                    for problem in self.condition_errors(step.name or ""):
                        self.item_error(step, "UseCase-BR-15", problem)
                    if step.actor is None or step.actor == "System":
                        continue
                    actor: Item | None = self.resolve(f"`{step.actor}`")
                    if actor is None:
                        continue
                    if actor.kind not in ACTORS:
                        self.item_error(step, "ActionStep-BR-2", f"the actor of a step is an Actor or `System`, not a {actor.kind}")
                    if primary is not None and self.related(actor, primary):
                        acted = True
        if primary is not None and not acted:
            self.item_error(use_case, "UseCase-BR-6", "the primary actor is the actor of at least one step")
        if use_case.journey and len(reached - {None}) < 2:
            self.item_error(use_case, "UseCase-BR-4", "a Journey's steps reach more than one context; this use case belongs under the context it reaches")
        self.check_states(use_case)
        self.check_channels(use_case)

    # --- the actors and the outcomes of a step, and the states and channels of a use case

    def channel_actors(self, channel: Item) -> list[Item]:
        """Who uses a channel: the actors of its channel grants, a RoleGroup as each of its members (ChannelGrant)."""
        found: list[Item] = []
        for grant in self.of_kind("ChannelGrant"):
            if grant.rule is not channel:
                continue
            for label in LABEL.findall(field_value(grant, "actors") or ""):
                if (actor := self.resolve(label)) is not None:
                    found += [member for member in (self.roles_of(actor) if actor.kind in ROLES else [actor]) if member not in found]
        return found

    def check_channel_grants(self) -> None:
        """Every channel has a channel grant at least, under `## Channel grants`, as a channel is used only by the actors of its channel grants
        (ChannelGrant-BR-1)."""
        held: set[str] = {grant.rule.qid for grant in self.of_kind("ChannelGrant") if grant.rule is not None}
        for channel in self.of_kind("Channel"):
            if channel.qid not in held:
                self.item_error(channel, "ChannelGrant-BR-1", f"a channel is used only by the actors of its channel grants: `## {CHANNEL_GRANTS}` with `### {channel.id}-CG-1` and its `- actors:`")

    def check_applies_when(self, item: Item, value: Field) -> None:
        """An `applies_when` of an item, or the `when` of a grant: one condition, or a sub-bullet each for several, each a condition on a field in
        the form of UseCase-BR-15, with a field and values that its element has (SpecificationItem-BR-14, EntityGrant-BR-7, ChannelGrant-BR-2)."""
        key: str = WHEN if item.kind in ("EntityGrant", "ChannelGrant") else APPLIES_WHEN
        rule: str = "EntityGrant-BR-7" if item.kind == "EntityGrant" else "ChannelGrant-BR-2" if item.kind == "ChannelGrant" else "SpecificationItem-BR-14"
        if value.value and value.bullet.children:
            # The rule written out, so that the rules that uspecs.py checks are read from its calls
            self.error(item.file, value.line, "EntityGrant-BR-7" if rule == "EntityGrant-BR-7" else "ChannelGrant-BR-2" if rule == "ChannelGrant-BR-2" else "SpecificationItem-BR-14",
                       f"`{key}` has one condition after it, or a sub-bullet each, not both")
            return
        entries: list[tuple[str, int]] = [(value.value, value.line)] if value.value else [(child.text, child.line) for child in value.bullet.children]
        if not entries:
            self.error(item.file, value.line, "SpecificationItem-BR-7", f"`{key}` has no value")
        for text, line in entries:
            condition: re.Match[str] | None = CONDITION.fullmatch(text)
            if condition is None:
                self.error(item.file, line, rule, f"a condition of `{key}` is a field of a linked element and its values, e.g. [`QRCode`].tips is `true`, with `is not`, `has`, `has no`, or `all of`, `any of`, or `none of` before a path through a collection")
            elif (problem := self.condition_problem(condition)) is not None:
                self.error(item.file, line, rule, problem)

    def check_actors(self, step: Item) -> None:
        """The combination of the Actors and Contexts that an ActionStep links, which gives who provides its service and who consumes it."""
        use_case: Item | None = step.uc
        if use_case is None or use_case.journey:
            return
        linked: list[Item] = []
        channels: list[Item] = []
        for label in LABEL.findall(step.name or ""):
            if (item := self.resolve(label)) is not None and item.kind in ("Role", "RoleGroup", "ExternalSystem", "Context") and item not in linked:
                linked.append(item)
            elif item is not None and item.kind == "Channel" and item not in channels:
                channels.append(item)
        roles: list[Item] = [item for item in linked if item.kind in ROLES]
        systems: int = sum(1 for item in linked if item.kind == "ExternalSystem")
        contexts: int = sum(1 for item in linked if item.kind == "Context")
        actor: Item | None = self.resolve(f"`{step.actor}`") if step.actor not in (None, "System") else None
        if actor is not None and actor.kind == "ExternalSystem" and linked == [actor]:
            # An ExternalSystem that calls the product: through the channel the step names, which stands for our side
            if SYSTEM.search(step.name or ""):
                self.item_error(step, "ActionStep-BR-7", "a step of an ExternalSystem names the channel of the product that it calls, never the System; what it returns to the System is part of the step of the System, e.g. \"System reads the catalog from the [`POS`]\"")
            elif len(channels) != 1:
                self.item_error(step, "ActionStep-BR-7", "a step of an ExternalSystem names the one channel of the product that it calls, e.g. \"[`PaymentProvider`] confirms the [`Payment`] through the [`PaymentWebhook`]\"")
            else:
                step.via = channels[0]
            return
        if step.actor == "System" or SYSTEM.search(step.name or ""):
            if len(linked) > 1:
                self.item_error(step, "ActionStep-BR-8", "a step of the System serves one consumer; one that serves " + ", ".join(item.qid for item in linked) + " is several steps")
            elif contexts:
                self.item_error(step, "ActionStep-BR-7", "the System and a Context are not a combination of actors; a Context serves a Role that the step names")
            elif roles:
                step.served = roles[0]
            elif not systems:
                step.served = self.field_target(use_case, "primary_actor")
        elif not linked:
            return
        elif len(roles) == 1 and len(linked) == 1:
            step.served = roles[0]
        elif len(roles) == 1 and contexts == 1 and len(linked) == 2:
            step.served = roles[0]
        elif (len(roles) == 1 and systems == 1 and len(linked) == 2) or (len(roles) == 2 and len(linked) == 2):
            step.outside = True
        elif not (systems == 1 and len(linked) == 1):
            self.item_error(step, "ActionStep-BR-7", "the Actors and Contexts a step links are one of the combinations of the rule; it links " + ", ".join(item.qid for item in linked))

    def check_outcomes(self, step: Item) -> None:
        use_case: Item | None = step.uc
        sentence: list[Item | None] = [self.resolve(label) for label in LABEL.findall(step.name or "")]
        for outcome in step.outcomes:
            entity: Item | None = self.resolve(outcome.entity)
            if entity is None:
                continue
            group: bool = self.is_group(entity)
            if not self.is_entity(entity) and not group:
                self.error(step.file, outcome.line, "Outcome-BR-2", f"an outcome names an Entity or an EntityGroup; {entity.qid} is a {field_value(entity, TYPE) or entity.kind}")
                continue
            members: list[Item] = self.entities_of(entity)
            if outcome.state is not None and any(len(self.lifecycles(member)) > 1 and self.lifecycle_of(member, outcome) is None for member in members):
                self.error(step.file, outcome.line, "Outcome-BR-3", f"{entity.qid} has lifecycles of {', '.join(f'`{name}`' for name in self.lifecycles(entity))}; an outcome names the field whose state it gives, e.g. `[`{entity.qid}`].{next(iter(self.lifecycles(entity)), 'status')} `{outcome.state}``")
            elif outcome.state is not None and any(outcome.state not in self.states_of(member, self.lifecycle_of(member, outcome)) for member in members):
                self.error(step.file, outcome.line, "Outcome-BR-3", f"`{outcome.state}` is not a state of {'each Entity of ' if group else ''}{entity.qid}")
            for member in [] if group else members:
                self.check_computed_outcome(step, outcome, member)
            if group and outcome.fields:
                self.error(step.file, outcome.line, "Outcome-BR-4", f"an outcome of an EntityGroup names no fields, as its Entities have fields of their own; a step that writes one field names the Entity")
            elif not group:
                names: list[str] = self.field_names(entity)
                for name, count in Counter(outcome.fields).items():
                    if name not in names:
                        self.error(step.file, outcome.line, "Outcome-BR-4", f"`{name}` is not a field of {entity.qid}; its fields are {', '.join(f'`{known}`' for known in names) or 'none'}")
                    elif count > 1:
                        self.error(step.file, outcome.line, "Outcome-BR-4", f"field `{name}` of {entity.qid} is named {count} times")
            if outcome.change == "deleted" and (outcome.fields or outcome.state is not None):
                self.error(step.file, outcome.line, "Outcome-BR-5", "an outcome `deleted` names no fields and no state: the record is gone; a record that stays with a status moves into a state")
            elif outcome.change is None and outcome.state is not None and any(
                (lifecycle := self.lifecycle_of(member, outcome)) is not None
                and outcome.state in self.states_of(member, lifecycle)
                and outcome.state not in self.entered(member, lifecycle)
                and outcome.state not in self.given_by_rule(member, lifecycle)
                for member in members
            ):
                self.error(step.file, outcome.line, "Outcome-BR-5", f"no transition of {entity.qid} enters `{outcome.state}`, so this step creates it: `new [`{entity.qid}`] `{outcome.state}``")
            if use_case is not None and not use_case.journey and entity.container is not None and entity.container.id != use_case.home_context:
                self.error(step.file, outcome.line, "ActionStep-BR-4", f"a step changes only its home context, `{use_case.home_context}`; {entity.qid} is of `{entity.container.id}`, which a use case of its own changes, joined by a Journey")
            if entity not in sentence:
                self.error(step.file, outcome.line, "ActionStep-BR-11", f"the outcome {entity.qid} is also linked in the sentence of the step")

    def check_computed_outcome(self, step: Item, outcome: OutcomeRef, entity: Item) -> None:
        """No step writes a field that a rule computes: it names no such field, and moves a lifecycle that a rule computes only by one of its
        transitions, or creates its Entity in a state that neither a transition enters nor its rule gives (Attribute-BR-3)."""
        lifecycle: str | None = self.lifecycle_of(entity, outcome) if outcome.state is not None else None
        for name in outcome.fields:
            if name != lifecycle and (rule := self.computed_rule(entity, name)) is not None:
                self.error(step.file, outcome.line, "Attribute-BR-3", f"`{name}` of {entity.qid} is computed by [{rule.qid}], and no step writes it")
        if lifecycle is None or outcome.state is None or (rule := self.computed_rule(entity, lifecycle)) is None:
            return
        if outcome.state in self.given_by_rule(entity, lifecycle) and outcome.state not in self.entered(entity, lifecycle):
            self.error(step.file, outcome.line, "Attribute-BR-3", f"`{outcome.state}` of `{lifecycle}` of {entity.qid} is given by its rule [{rule.qid}]; a step moves it only by a transition of `transitions of {lifecycle}`")

    def requested(self, step: Item, answer: Item | None) -> list[tuple[Item, list[str] | None, str]]:
        """What a request asks for, each an Entity, its fields or none for all, and an operation: the Entities that the step links, with `see` when its
        answer writes nothing, and the Entities that it and its answer write, with the operation of each outcome; a change into a state that names no
        fields changes no field."""
        found: list[tuple[Item, list[str] | None, str]] = []
        outcomes: list[OutcomeRef] = [*step.outcomes, *(answer.outcomes if answer is not None else [])]
        if not outcomes:
            for label in LABEL.findall(step.name or ""):
                if (target := self.resolve(label)) is not None:
                    found += [(entity, None, "see") for entity in self.entities_of(target)]
        for outcome in outcomes:
            if (target := self.resolve(outcome.entity)) is not None:
                fields: list[str] | None = outcome.fields or ([] if outcome.change is None and outcome.state is not None else None)
                found += [(entity, fields, OPERATIONS[outcome.change]) for entity in self.entities_of(target)]
        return found

    def grant_masks(self) -> list[Mask]:
        """Each grant as a mask: who it is for, a RoleGroup counted as each of its members, whether it is a default, the Entities it covers and those
        it leaves out, each with its fields or none for all, and its operations."""
        masks: list[Mask] = []
        for grant in self.of_kind("EntityGrant"):
            actors: list[Item] = []
            for label in LABEL.findall(field_value(grant, "actors") or ""):
                if (actor := self.resolve(label)) is not None:
                    actors += [member for member in (self.roles_of(actor) if actor.kind in ROLES else [actor]) if member not in actors]
            broad, covered = self.scope_of(field_value(grant, "entities") or "")
            excluded: list[tuple[Item, list[str] | None]] = self.scope_of(field_value(grant, "except") or "")[1] if field_value(grant, "except") else []
            operations: set[str] = {name.strip() for name in (field_value(grant, "operations") or "").split(",") if name.strip()}
            masks.append(Mask(grant, actors, broad, covered, excluded, operations))
        return masks

    def enables(self, mask: Mask, entity: Item, fields: list[str] | None, operation: str) -> bool:
        """Whether a grant enables a request on an Entity, at least in part: its operation, an Entity of its scope with a field that it does not leave
        out; fields none is all of them, and an empty list none of them, a change of state only."""
        if operation not in mask.operations:
            return False
        scopes: list[list[str] | None] = [scope for scoped, scope in mask.covered if scoped is entity]
        if not any(scope is None or fields is None or bool(set(fields) & set(scope)) for scope in scopes):
            return False
        return not any(left is entity and (scope is None or (fields is not None and len(fields) > 0 and set(fields) <= set(scope))) for left, scope in mask.excluded)

    def granted(self, masks: list[Mask], entity: Item, fields: list[str] | None, operation: str) -> bool:
        """Whether the grants of an actor cover a request on an Entity: `see`, or a change of state only, when one of them enables it at least in part;
        a write of fields when they enable every field that it writes, each by one of them; a write that names no fields, every field, when one of
        them has the whole Entity in its scope."""
        if operation == "see" or fields == []:
            return any(self.enables(mask, entity, fields, operation) for mask in masks)
        if fields is None:
            return any(
                operation in mask.operations
                and any(scoped is entity and scope is None for scoped, scope in mask.covered)
                and not any(left is entity and scope is None for left, scope in mask.excluded)
                for mask in masks
            )
        return all(any(self.enables(mask, entity, [name], operation) for mask in masks) for name in fields)

    def covers_all(self, mask: Mask, entity: Item, fields: list[str] | None, operation: str) -> bool:
        """Whether a grant enables all of an Entity, or all of its fields that `fields` names, in an operation, leaving nothing of them out."""
        if operation not in mask.operations:
            return False
        if not any(scoped is entity and (scope is None or (fields is not None and set(fields) <= set(scope))) for scoped, scope in mask.covered):
            return False
        return not any(left is entity and (scope is None or fields is None or bool(set(fields) & set(scope))) for left, scope in mask.excluded)

    def grants_of(self, masks: list[Mask], actor: Item) -> list[Mask]:
        """The grants of a Role, directly, through its RoleGroup, or of a Role that it specializes, or of an ExternalSystem."""
        kinds: list[Item] = self.kinds_of(actor) if actor.kind == "Role" else []
        return [mask for mask in masks if actor in mask.actors or any(kind in mask.actors for kind in kinds)]

    def check_grants(self) -> None:
        """The scope of each grant, a narrow grant that another covers, the words in backticks of its description, and every request of a restricted
        actor: covered by a grant, citing the narrow grants that enable it and no default grant (EntityGrant-BR-1 to EntityGrant-BR-4)."""
        masks: list[Mask] = self.grant_masks()
        for mask in masks:
            grant: Item = mask.grant
            scope: str = field_value(grant, "entities") or ""
            kinds: set[bool] = {target.kind == "Context" for match in ENTITY_REF.finditer(scope) if (target := self.resolve(f"`{match.group(1)}`")) is not None}
            if scope.strip() != ALL and len(kinds) > 1:
                self.item_error(grant, "EntityGrant-BR-1", "a scope is broad, `all` or contexts, or narrow, entity groups, Entities, or fields, never both; write two grants")
            left_out: str = field_value(grant, "except") or ""
            if left_out and not mask.broad:
                self.item_error(grant, "EntityGrant-BR-1", "`except` goes with a scope of `all` or contexts only")
            if left_out.strip() == ALL or any((target := self.resolve(f"`{match.group(1)}`")) is not None and target.kind == "Context" for match in ENTITY_REF.finditer(left_out)):
                self.item_error(grant, "EntityGrant-BR-1", "`except` leaves out entity groups, Entities, or fields of an Entity, never `all` or a context")
            for word in self.field_states(grant.description)[1]:
                self.item_error(grant, "EntityGrant-BR-4", f"`{word}` in the description is neither a state nor a value of a field of an Entity that it links")
            if mask.broad:
                continue
            for other in masks:
                if other is not mask and set(other.actors) & set(mask.actors) and mask.covered and all(
                    self.covers_all(other, entity, fields, operation) for entity, fields in mask.covered for operation in mask.operations
                ):
                    self.item_error(grant, "EntityGrant-BR-3", f"{other.grant.qid} covers {grant.qid} already; leave its scope out of {other.grant.qid}, by `except`")
                    break
        for step, members, asked, mine in self.requests(masks):
            cited: set[str] = {upstream.id for upstream in step.upstreams}
            for mask in mine:
                if mask.broad and mask.grant.qid in cited:
                    self.item_error(step, "EntityGrant-BR-2", f"{mask.grant.qid} is a default grant, over `all` or contexts, and is cited nowhere")
                elif not mask.broad and mask.grant.qid not in cited and any(self.enables(mask, entity, fields, operation) for entity, fields, operation in asked):
                    self.item_error(step, "EntityGrant-BR-2", f"this request is enabled by {mask.grant.qid}, a narrow grant; it cites it, `([{mask.grant.qid}])`")
            reported: set[tuple[str, str]] = set()
            for entity, fields, operation in asked:
                if (entity.qid, operation) in reported:
                    continue
                if all(self.grants_of(masks, member) and not self.granted(self.grants_of(masks, member), entity, fields, operation) for member in members):
                    reported.add((entity.qid, operation))
                    what: str = f"{entity.qid}.({', '.join(fields)})" if fields else entity.qid
                    self.item_error(step, "EntityGrant-BR-2", f"no grant of {', '.join(member.qid for member in members)} covers {operation} on {what}; grant it, or the use case refuses it")

    def requests(self, masks: list[Mask]) -> Iterator[tuple[Item, list[Item], list[tuple[Item, list[str] | None, str]], list[Mask]]]:
        """Each request of an actor, an ActionStep of one, with the Roles it stands for, what it asks for, and the grants of those Roles; none
        with no grant."""
        if not masks:
            return
        for use_case in self.of_kind("UC"):
            for path in use_case.paths:
                for index, step in enumerate(path.steps):
                    if step.kind != "ActionStep" or step.actor in (None, "System"):
                        continue
                    actor: Item | None = self.resolve(f"`{step.actor}`")
                    if actor is None or actor.kind not in ACTORS:
                        continue
                    members: list[Item] = self.roles_of(actor) if actor.kind in ROLES else [actor]
                    following: Item | None = path.steps[index + 1] if index + 1 < len(path.steps) else None
                    answer: Item | None = following if following is not None and following.kind == "ActionStep" and following.actor == "System" else None
                    mine: list[Mask] = [mask for mask in masks if any(mask in self.grants_of(masks, member) for member in members)]
                    yield step, members, self.requested(step, answer), mine

    def check_states(self, use_case: Item) -> None:
        for key in STATE_FIELDS:
            value: Field | None = use_case.fields.get(key)
            if value is None:
                continue
            for word in self.field_states(value.value)[1]:
                self.error(use_case.file, value.line, "UseCase-BR-15", f"`{word}` in `{key}` is neither a state nor a value of a field of an Entity or a ValueObject linked in it")
            for problem in self.condition_errors(value.value):
                self.error(use_case.file, value.line, "UseCase-BR-15", f"in `{key}`, {problem}")

    def check_channels(self, use_case: Item) -> None:
        listed: list[Item] = [item for label in LABEL.findall(field_value(use_case, "channels") or "") if (item := self.resolve(label)) is not None and item.kind == "Channel"]
        guarantee: Field | None = use_case.fields.get("success_guarantee")
        for label in LABEL.findall(guarantee.value if guarantee is not None else ""):
            if (channel := self.resolve(label)) is not None and channel.kind == "Channel" and channel not in listed and guarantee is not None:
                self.error(use_case.file, guarantee.line, "UseCase-BR-17", f"the success guarantee links {channel.qid}, which is not one of the channels of the use case")
        for path in use_case.paths:
            for step in path.steps:
                for position, label in enumerate(step.channels):
                    if label in step.channels[:position]:
                        self.error(step.file, step.channels_line, "ActionStep-BR-12", f"the step names {label} twice")
                    elif (channel := self.resolve(label)) is not None and channel not in listed:
                        self.error(step.file, step.channels_line, "ActionStep-BR-12", f"the step happens on {channel.qid}, which is not one of the channels of the use case")
                if step.via is None:
                    continue
                if step.via not in listed:
                    self.item_error(step, "UseCase-BR-11", f"the step names {step.via.qid}, which is not one of the channels of the use case")
                caller: Item | None = self.resolve(f"`{step.actor}`")
                if caller is not None and (granted := self.channel_actors(step.via)) and caller not in granted:
                    self.item_error(step, "UseCase-BR-16", f"the step of {caller.qid} names {step.via.qid}, whose channel grants do not name it")
        if not listed or any(not self.channel_actors(channel) for channel in listed):
            return
        actors: list[Item] = [actor for channel in listed for actor in self.channel_actors(channel)]
        for path in use_case.paths:
            for step in path.steps:
                if step.served is not None and not any(self.related(step.served, actor) for actor in actors):
                    self.item_error(step, "UseCase-BR-16", f"the step serves {step.served.qid}, who uses none of the channels of the use case: " + ", ".join(channel.qid for channel in listed))
