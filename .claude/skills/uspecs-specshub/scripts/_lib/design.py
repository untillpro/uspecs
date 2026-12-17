"""The design of a specification: its checks, and the files that the checker writes for it, `tokens.css` and the bundles of the design systems, and the
anatomy of each interaction context with the navigation map of each channel."""

from __future__ import annotations

import json
import re
from collections import Counter
from pathlib import Path

from .design_parts import Parts
from .design_pages import plain
from .design_tokens import LAYOUT, THEME, as_dict, layout_size
from .format import (
    ASSETS, CODE_POINT, COMPONENT_KINDS, CUSTOM_ELEMENT, DESIGN, DESIGN_FOLDER, FRAME, IC_KINDS, ICON_ATTRIBUTE, LAYOUTS, LIBRARY_QUALIFIER, LOWER_KEBAB, PART,
    SHOWN, SHOWN_LIST, SHOWS, START, START_FIELD, STATUS, TAG, THEMES, TITLED_ELEMENT, TOKENS, TYPE, VAGUE_SITUATION, WHEN,
)
from .items import Drawing, Field, Item, field_value
from .md import LABEL


# The longest clause that a tip of the anatomy shows (InteractionDesignComponent-BR-2, Part-BR-4)
SUMMARY_MAX = 200


def summary(text: str) -> str:
    """The opening clause of a text, as a tip of the anatomy shows it: up to its first `.`, `;`, or `:` that ends a clause, followed by a space
    or the end, outside backticks, and not that of `e.g.`, `i.e.`, or `etc.`; `viewer.js` cuts it alike."""
    code = False
    for index, char in enumerate(text):
        if char == "`":
            code = not code
        elif not code and char in ".;:" and (index + 1 == len(text) or text[index + 1].isspace()):
            if char == "." and re.search(r"\b(e\.g|i\.e|etc)$", text[:index]):
                continue
            return text[:index]
    return text


class Designer(Parts):
    """The design of a specification: its checks, and the files that the checker writes."""

    def check_design(self) -> None:
        components: dict[str, Item] = self.components()
        self.check_unlinked_design()
        self.check_library_systems()
        self.check_product_design()
        self.check_components(components)
        self.check_when()
        self.check_prefixes()
        for design in self.channel_designs:
            self.check_channel_design(design, self.drawable(design))
        for system in self.systems():
            own: dict[str, Item] = self.components_of(system)
            self.check_ds_parts(system, own)
            self.check_uses(system, own, components)
            self.check_icon_names(system)
        for system in self.design_systems:
            self.check_theme_names(system)
        # The tokens are read, and their errors reported, as tokens.css is written
        self.check_generated_design()

    def check_library_systems(self) -> None:
        """A design system of the Library serves several products, so its files link no item of one of them (InteractionDesignSystem-BR-1)."""
        for library in self.library_systems:
            for doc in self.docs:
                if not doc.path.is_relative_to(library):
                    continue
                for label, line in doc.labels:
                    if (target := self.resolve(label)) is not None and not target.file.is_relative_to(library) and not (self.library_origins is not None and target.file.is_relative_to(self.library_origins)):
                        self.error(doc.path, line, "InteractionDesignSystem-BR-1", f"[{label}] is an item of {self.root.name}; a design system of the Library links no item of a product, as several take it, and its own items and the origins of the Library alone, `[{LIBRARY_QUALIFIER}/<ID>]`")

    def check_product_design(self) -> None:
        """Each design system of the Library that the product takes is named by a channel design (ProductDesign-BR-2); no design system of the product
        is named as one of its channels (ProductDesign-BR-3)."""
        named: set[str] = {system.id for system in self.system_of_design.values()}
        for name, path, line in self.library_ds:
            if name not in named and any(system.id == name for system in self.design_systems):
                self.error(path, line, "ProductDesign-BR-2", f"`{name}` is a design system of the Library that no channel design names, `- ds: {name}`; remove it from `- ds:`, or name it")
        channels: set[str] = {item.id for item in self.of_kind("Channel")}
        for system in self.design_systems:
            if system.id in channels:
                self.error(system.file, 1, "ProductDesign-BR-3", f"`{system.id}` names a design system and a channel, and the qualified ID of a component starts with either; rename the design system")

    def check_unlinked_design(self) -> None:
        """No item outside `design/` links a DesignItem (ProductDesign-BR-1)."""
        design_folder: Path = self.root / DESIGN_FOLDER
        for doc in self.docs:
            if design_folder in self.in_specification(doc.path).parents:
                continue
            for label, line in doc.labels:
                if (target := self.resolve(label)) is not None and target.kind in DESIGN:
                    self.error(doc.path, line, "ProductDesign-BR-1", f"[{label}] is an item of the design, which no item outside `{DESIGN_FOLDER}/` links")

    def check_components(self, components: dict[str, Item]) -> None:
        """The tag of each component (HTMLComponent-BR-1), and the opening clause of its description (InteractionDesignComponent-BR-2)."""
        for item in self.of_kind(*COMPONENT_KINDS):
            opening: str = summary(plain(item.description or ""))
            if len(opening) > SUMMARY_MAX:
                self.error(item.file, item.line, "InteractionDesignComponent-BR-2", f"the description opens with a clause of {len(opening)} characters, which the tip of the anatomy shows; open it with what it is, {SUMMARY_MAX} at most, then `:` and its details")
            value: Field | None = item.fields.get("tag")
            if value is None:
                continue
            tag: re.Match[str] | None = TAG.fullmatch(value.value)
            if tag is None:
                self.error(item.file, value.line, "HTMLComponent-BR-1", "`tag` is the name of a custom element in backticks: lowercase letters and digits joined by `-`, with one `-` at least, e.g. `bill-lines`")
            elif components.get(tag.group(1)) is not item:
                self.error(item.file, value.line, "HTMLComponent-BR-1", f"the tag `{tag.group(1)}` is also the tag of {components[tag.group(1)].qid}")

    def check_when(self) -> None:
        """The `when` of each component names a situation, and no other component that a channel can draw with has the same: none of its design
        system, nor, for one of an extension, of the design system it extends; a rejected one is drawn no more, and compared with none
        (InteractionDesignComponent-BR-3)."""
        for system in self.systems():
            seen: dict[str, Item] = {}
            for owner in (self.extended(system), system):
                for item in self.of_kind(*COMPONENT_KINDS):
                    value: Field | None = item.fields.get(WHEN)
                    if owner is None or item.container is not owner or value is None or not value.value or field_value(item, STATUS) == "rejected":
                        continue
                    when: str = " ".join(value.value.lower().replace("`", "").split()).rstrip(".")
                    other: Item = seen.setdefault(when, item)
                    if owner is not system:
                        continue
                    if VAGUE_SITUATION.match(when):
                        self.error(item.file, value.line, "InteractionDesignComponent-BR-3", f"`{WHEN}` names the situation that calls for the component, e.g. `the guest checks what is still to pay`: {value.value}")
                    elif other is not item:
                        self.error(item.file, value.line, "InteractionDesignComponent-BR-3", f"`{WHEN}` is the same as that of {other.qid}, so that nobody can choose between them; say what tells them apart")

    def check_prefixes(self) -> None:
        """The tags of the components of the extension of a channel start with one name, the same for all, and those of a design system with none of
        these names (HTMLComponent-BR-2)."""
        prefixes: dict[str, str] = {}
        for system in self.extensions:
            own: dict[str, Item] = self.components_of(system)
            if not own:
                continue
            prefix: str = Counter(tag.split("-")[0] for tag in own).most_common(1)[0][0]
            prefixes[prefix] = system.qid
            for tag, item in own.items():
                if tag.split("-")[0] != prefix:
                    self.error(item.file, item.fields["tag"].line, "HTMLComponent-BR-2", f"the tags of the components of {system.qid} start with one name, the same for all, `{prefix}-`; `{tag}` does not")
        for system in self.design_systems:
            for tag, item in self.components_of(system).items():
                if (channel := prefixes.get(tag.split("-")[0])) is not None:
                    self.error(item.file, item.fields["tag"].line, "HTMLComponent-BR-2", f"`{tag}` is the tag of a component of the design system {system.id}, and starts with `{tag.split('-')[0]}-`, the name of {channel} in the tags of its components")

    def check_channel_design(self, design: Item, components: dict[str, Item]) -> None:
        channel: Item | None = self.by_qid.get(design.id)
        if channel is None or channel.kind != "Channel":
            self.error(design.file.parent, 0, "ChannelDesign-BR-1", f"the folder of a channel design is named by the ID of a Channel of the product; there is no channel {design.id}")
        contexts: list[Item] = self.contexts_of(design)
        self.check_starts(design)
        frame: str | None = self.check_frame(design) if self.is_ui(design) else None
        self.check_channel_names(design)
        for context in contexts:
            self.check_context(context, design, frame, components)

    def check_channel_names(self, design: Item) -> None:
        """The themes and the layouts that a UI channel design offers, `themes` and `layouts`: names of those of the design system it draws with,
        separated by commas, each once, the first layout the one its drawings open in (UIChannelDesign-BR-2)."""
        system: Item | None = self.system_of_design.get(design)
        for key in (THEMES, LAYOUTS):
            value: Field | None = design.fields.get(key)
            if value is None:
                continue
            names: list[str] = self.names_of(system, key) if system is not None else []
            own: list[str] = self.own_names(design, key)
            named: str = ", ".join(f"`{name}`" for name in names) if names else "none"
            unknown: list[str] = [name for name in own if name not in names]
            if not own or len(set(own)) != len(own):
                self.error(design.file, value.line, "UIChannelDesign-BR-2", f"`{key}` is names of the {key} of the design system that {design.id} draws with, {named}, separated by commas, each once")
            elif unknown:
                self.error(design.file, value.line, "UIChannelDesign-BR-2", f"`{key}` names {key} of the design system that {design.id} draws with, {named}; " + ", ".join(f"`{name}`" for name in unknown) + (" is not" if len(unknown) == 1 else " are not"))

    def check_frame(self, design: Item) -> str | None:
        """The frame of a channel, named once, by the design system it names or by its extension, a component of the one that names it
        (UIDesignSystem-BR-1); its tag."""
        named: list[tuple[Item, Field]] = [(system, value) for system in (self.system_of_design.get(design), self.extension_of(design)) if system is not None and (value := system.fields.get(FRAME)) is not None]
        if len(named) > 1:
            self.error(named[1][0].file, named[1][1].line, "UIDesignSystem-BR-1", f"the frame of {design.id} is named once, by its extension or by the design system it names; {named[0][0].qid} names one too")
        if not named:
            return None
        system, value = named[0]
        framing: list[Item] = self.labels_of(system, FRAME)
        if len(framing) != 1 or framing[0].kind not in COMPONENT_KINDS or framing[0].container is not system:
            self.error(system.file, value.line, "UIDesignSystem-BR-1", f"`{FRAME}` is the link to one component of {system.qid}, the one that frames each interaction context")
            return None
        return self.tag_of(framing[0])

    def check_theme_names(self, system: Item) -> None:
        """The themes and the layouts of a design system: in lowercase kebab-case, each once, and contexts of its tokens; a layout with the size
        of its screen, if any, after its name, `<width>x<height>` in CSS pixels, each above zero (UIDesignSystem-BR-2)."""
        contexts: dict[str, list[str]] | None = self.token_contexts(system)
        for key, modifier in ((THEMES, THEME), (LAYOUTS, LAYOUT)):
            value: Field | None = system.fields.get(key)
            if value is None:
                continue
            malformed: list[str] = [
                entry for entry in self.entries_of(system, key)
                if len(entry.split()) > (2 if key == LAYOUTS else 1) or (len(entry.split()) == 2 and layout_size(entry.split()[1]) is None)
            ]
            if malformed:
                what: str = "a name, then the size of its screen, if any, `<width>x<height>` in CSS pixels, each above zero, e.g. `phone 390x844`" if key == LAYOUTS else "a name"
                self.error(system.file, value.line, "UIDesignSystem-BR-2", f"each entry of `{key}` is {what}: " + ", ".join(f"`{entry}`" for entry in malformed))
                continue
            names: list[str] = self.names_of(system, key)
            if not names or any(LOWER_KEBAB.fullmatch(name) is None for name in names) or len(set(names)) != len(names):
                self.error(system.file, value.line, "UIDesignSystem-BR-2", f"`{key}` is names in lowercase kebab-case, separated by commas, each once")
                continue
            if contexts is None:
                continue
            for name in names:
                if name not in contexts.get(modifier, []):
                    self.error(system.file, value.line, "UIDesignSystem-BR-2", f"`{name}` is no context of the modifier `{modifier}` of the tokens")

    def token_contexts(self, system: Item) -> dict[str, list[str]] | None:
        """The contexts of each modifier of the tokens of a design system, read with no error reported, which the reading of the tokens reports; None
        with no tokens."""
        if not (path := system.file.parent / TOKENS).is_file():
            return None
        try:
            data: object = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            return None
        modifiers: dict[str, object] = as_dict((as_dict(data) or {}).get("modifiers")) or {}
        return {name: sorted(as_dict((as_dict(modifier) or {}).get("contexts")) or {}) for name, modifier in modifiers.items()}

    def check_starts(self, design: Item) -> None:
        """Where the channel starts (ChannelDesign-BR-3)."""
        value: Field | None = design.fields.get(START_FIELD)
        if value is None:
            return
        if value.value or not value.bullet.children:
            self.error(design.file, value.line, "ChannelDesign-BR-3", "`start` has a sub-bullet per interaction context where the channel starts, and nothing after `start:`")
        starts = value.bullet.children
        for child in starts:
            entry: re.Match[str] | None = START.fullmatch(child.text)
            target: Item | None = self.resolve(f"`{entry.group(1)}`") if entry is not None else None
            if entry is None:
                self.error(design.file, child.line, "ChannelDesign-BR-3", "a start is the link to an interaction context, then `, when` and its condition")
            elif target is None or target.kind not in IC_KINDS or target.container is not design:
                self.error(design.file, child.line, "ChannelDesign-BR-3", f"a start is an interaction context of {design.id}; [`{entry.group(1)}`] is not one")
            elif entry.group(2) is None and len(starts) > 1:
                self.error(design.file, child.line, "ChannelDesign-BR-3", f"the channel starts in {len(starts)} interaction contexts, and each says when, `, when` and its condition")

    def check_context(self, context: Item, design: Item, frame: str | None, components: dict[str, Item]) -> None:
        supported: set[str] = set()
        for step in self.labels_of(context, "supports"):
            if step.kind != "ActionStep" or step.uc is None:
                continue
            supported.add(step.qid)
            channels: list[Item] = self.labels_of(step.uc, "channels")
            if not any(channel.kind == "Channel" and channel.id == design.id for channel in channels):
                self.error(context.file, context.fields["supports"].line, "InteractionContext-BR-1", f"{step.qid} is a step of {step.uc.qid}, whose `channels` do not hold {design.id}")
        for target in self.labels_of(context, "leads_to"):
            if target.kind in IC_KINDS and (target.container is not design or target is context):
                self.error(context.file, context.fields["leads_to"].line, "InteractionContext-BR-2", f"`leads_to` names interaction contexts of {design.id} but itself; {target.qid} is not one")
        if "drawing" not in self.class_rows(context.kind):
            return
        self.check_named_drawings(context)
        icons: dict[str, str] = {**self.icons_of(self.system_of_design.get(design)), **self.icons_of(self.extension_of(design))}
        used: list[str] = []
        for drawing in self.drawings_of(context):
            if drawing.html is None:
                continue
            of: str = f"the drawing {drawing.name}" if drawing.name is not None else "the drawing"
            tags: list[str] = list(dict.fromkeys(CUSTOM_ELEMENT.findall(drawing.html)))
            for tag in tags:
                if tag not in components:
                    self.error(context.file, drawing.line, "HTMLInteractionContext-BR-1", f"<{tag}> in {of} is the tag of no component of the design system of {design.id}, or of its extension")
            for tag in dict.fromkeys(TITLED_ELEMENT.findall(drawing.html)):
                self.error(context.file, drawing.line, "HTMLInteractionContext-BR-1", f"<{tag}> in {of} takes `title`, which the browser shows as a tooltip over all of it, hiding the tip of the anatomy; name the attribute otherwise, e.g. `heading`")
            drawn: str = drawing.html.strip()
            if frame is not None and not (drawn.startswith(f"<{frame}") and drawn.endswith(f"</{frame}>")):
                self.error(context.file, drawing.line, "UIDesignSystem-BR-1", f"{of} is one element, <{frame}>, the frame of the channel, with the rest inside it")
            for match in ICON_ATTRIBUTE.finditer(drawing.html):
                for name in match.group(1).split():
                    if name not in icons:
                        self.error(context.file, drawing.line, "HTMLDesignSystem-BR-4", f"`icon` in {of} names `{name}`, which no `--icon-{name}` of the assets of the design system of {design.id}, or of its extension, defines")
            used += [tag for tag in tags if tag not in used]
        self.check_parts(context, [tag for tag in used if tag != frame and tag in components], components, supported)

    def class_rows(self, kind: str) -> set[str]:
        """The fields of a class of the MetaModel, inherited ones included, by their names."""
        from .model import MODEL

        return set(MODEL.rows.get(kind, {}))

    def check_named_drawings(self, context: Item) -> None:
        """`## Drawing` holds one `html` block, or named drawings, a `###` each, two or more, each named once and with its `html` block
        (HTMLInteractionContext-BR-3)."""
        line: int = context.drawing_line or context.line
        named: list[Drawing] = [drawing for drawing in context.drawings if drawing.name is not None]
        own: Drawing | None = next((drawing for drawing in context.drawings if drawing.name is None), None)
        if own is None or (not named and own.html is None):
            self.error(context.file, line, "HTMLInteractionContext-BR-3", "`## Drawing` holds one `html` block, the drawing of the interaction context, or named drawings, a `###` each with its own")
        elif named and own.html is not None:
            self.error(context.file, line, "HTMLInteractionContext-BR-3", "with named drawings, `## Drawing` holds no `html` block of its own: each is under the `###` of its name")
        if len(named) == 1:
            self.error(context.file, named[0].line, "HTMLInteractionContext-BR-3", "named drawings are two or more; with one, its `html` block is right under `## Drawing`, with no `###`")
        seen: set[str] = set()
        for drawing in named:
            if drawing.html is None:
                self.error(context.file, drawing.line, "HTMLInteractionContext-BR-3", f"the drawing {drawing.name} holds one `html` block")
            if drawing.name in seen:
                self.error(context.file, drawing.line, "HTMLInteractionContext-BR-3", f"the drawing {drawing.name} is named twice")
            seen.add(drawing.name or "")

    def check_uses(self, system: Item, own: dict[str, Item], components: dict[str, Item]) -> None:
        """`uses` of a component names components that it may draw, of its design system or, in an extension, of the one it extends, and holds each
        component whose tag the script part of the component writes (HTMLComponent-BR-3)."""
        allowed: dict[str, Item] = {**self.components_of(self.extended(system)), **own}
        code: dict[str, str] = self.part_scripts(system)
        for tag, item in own.items():
            value: Field | None = item.fields.get("uses")
            line: int = value.line if value is not None else item.line
            uses: list[Item] = self.labels_of(item, "uses")
            for target in uses:
                if target.kind not in COMPONENT_KINDS or target is item or target not in allowed.values():
                    self.error(item.file, line, "HTMLComponent-BR-3", f"`uses` names components that {item.qid} may draw, of its design system or of the one it extends, but itself; {target.qid} is not one")
            for drawn in dict.fromkeys(CUSTOM_ELEMENT.findall(code.get(tag, ""))):
                target = components.get(drawn)
                if drawn == tag or target is None:
                    continue
                if target not in allowed.values():
                    self.error(item.file, line, "HTMLComponent-BR-3", f"the script of <{tag}> draws <{drawn}>, the tag of {target.qid}, a component of neither its design system nor the one it extends")
                elif target not in uses:
                    self.error(item.file, line, "HTMLComponent-BR-3", f"the script of <{tag}> draws <{drawn}>, the tag of {target.qid}, which `uses` lacks")

    def check_icon_names(self, system: Item) -> None:
        """Each `--icon-<name>` of `assets.css` of a design system is the code point of a glyph in hexadecimal, and each name that its script writes
        whole in `icon="…"`, in a script part, is one of the design system or of the one it extends (HTMLDesignSystem-BR-4)."""
        defined: dict[str, str] = self.icons_of(system)
        assets: Path = system.file.parent / ASSETS
        for name, value in defined.items():
            if CODE_POINT.fullmatch(value) is None:
                written: str = assets.read_text(encoding="utf-8")
                self.error(assets, written.count("\n", 0, max(written.find(f"--icon-{name}"), 0)) + 1, "HTMLDesignSystem-BR-4", f"`--icon-{name}` is the code point of a glyph in hexadecimal, e.g. `e938`; `{value}` is not")
        icons: dict[str, str] = {**self.icons_of(self.extended(system)), **defined}
        for path in self.parts_of(system):
            if path.suffix != ".js":
                continue
            text: str = path.read_text(encoding="utf-8")
            for match in ICON_ATTRIBUTE.finditer(text):
                for name in match.group(1).split():
                    if name not in icons:
                        self.error(path, text.count("\n", 0, match.start()) + 1, "HTMLDesignSystem-BR-4", f"`icon` names `{name}`, which no `--icon-{name}` of the assets of this design system or of the one it extends defines")

    def check_parts(self, context: Item, used: list[str], components: dict[str, Item], supported: set[str]) -> None:
        """A part per component that the drawing uses (HTMLInteractionContext-BR-2), each of its form (Part-BR-1), with steps of the interaction context
        (Part-BR-2), and fields of the model (Part-BR-3)."""
        placed: list[Item] = []
        for bullet in context.part_bullets:
            part: re.Match[str] | None = PART.fullmatch(bullet.text)
            component: Item | None = self.resolve(f"`{part.group(1)}`") if part is not None else None
            if part is None or component is None or component.kind not in COMPONENT_KINDS:
                self.error(context.file, bullet.line, "Part-BR-1", "a part is the link to a component, then `: ` and what it does there")
                continue
            placed.append(component)
            words, _, shown = part.group(2).partition(SHOWS)
            opening: str = summary(plain(words))
            if len(opening) > SUMMARY_MAX:
                self.error(context.file, bullet.line, "Part-BR-4", f"what the part does opens with a clause of {len(opening)} characters, which its tip shows; open it with what it does, {SUMMARY_MAX} at most, then `:` and its details")
            for label in LABEL.findall(words):
                step: Item | None = None if label.startswith("`") else self.resolve(label)
                if step is not None and step.kind == "ActionStep" and step.qid not in supported:
                    self.error(context.file, bullet.line, "Part-BR-2", f"{step.qid} is not among the `supports` of {context.qid}")
            if not shown:
                continue
            if not SHOWN_LIST.fullmatch(shown.strip()):
                self.error(context.file, bullet.line, "Part-BR-1", f"after `{SHOWS.strip()}`, the elements a part shows, each a link, then a field after a dot, or two or more in parentheses after a dot")
                continue
            for entry in SHOWN.finditer(shown):
                element: Item | None = self.resolve(f"`{entry.group(1)}`")
                fields: list[str] = [entry.group(2)] if entry.group(2) else entry.group(3).split(", ")
                if element is None or element.kind != "ModelElement" or field_value(element, TYPE) not in ("Entity", "ValueObject"):
                    self.error(context.file, bullet.line, "Part-BR-3", f"[`{entry.group(1)}`] is no Entity or ValueObject, whose fields a part shows")
                    continue
                for name in fields:
                    if name not in self.field_names(element):
                        self.error(context.file, bullet.line, "Part-BR-3", f"{element.qid} has no field `{name}`")
        tags: dict[int, str] = {id(item): tag for tag, item in components.items()}
        placed_tags: list[str] = [tags.get(id(item), "") for item in placed]
        for tag in used:
            if tag not in placed_tags:
                self.error(context.file, context.drawing_line or context.line, "HTMLInteractionContext-BR-2", f"<{tag}> is in the drawing, and `## Parts` has no part [`{components[tag].qid}`]")
        for index, tag in enumerate(placed_tags):
            if tag not in used or tag in placed_tags[:index]:
                why: str = "twice" if tag in placed_tags[:index] else "and the drawing does not use it"
                self.error(context.file, context.drawing_line or context.line, "HTMLInteractionContext-BR-2", f"`## Parts` has [`{placed[index].qid}`] {why}")
