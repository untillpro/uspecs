"""The design of a specification: its checks, and the files that the checker writes for it, `tokens.css` of the design system, and the anatomy of each
interaction context with the navigation map of each channel."""

from __future__ import annotations

import json
import re
from collections import Counter
from pathlib import Path

from .design_pages import Pages, plain
from .design_tokens import LAYOUT, THEME, as_dict
from .format import (
    ASSETS, CODE_POINT, CUSTOM_ELEMENT, DESIGN, DESIGN_FOLDER, ICON_ATTRIBUTE, LOWER_KEBAB, PART, SCRIPTS, SHELL, SHOWN, SHOWN_LIST,
    SHOWS, START, STYLES, TAG, TITLED_ELEMENT, TOKENS, TYPE,
)
from .items import Drawing, Field, Item, field_value
from .md import LABEL


# A colour or a size of its own in a declaration of `components.css`, once the `var(…)` in it are taken out
RAW_COLOR: re.Pattern[str] = re.compile(r"#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(")
RAW_SIZE: re.Pattern[str] = re.compile(r"(?<![\w.-])(?!0(?:\.0+)?(?:[a-z]|$))\d*\.?\d+(?:px|rem|em|pt|vh|vw|vmin|vmax|ch|ex|cm|mm|in)\b")
VAR: re.Pattern[str] = re.compile(r"var\((?:[^()]|\([^()]*\))*\)")
RULE: re.Pattern[str] = re.compile(r"([^{};]+)\{([^{}]*)\}")
DEFINE: re.Pattern[str] = re.compile(r"customElements\.define\(\s*['\"]([^'\"]+)['\"]")
MODULE: re.Pattern[str] = re.compile(r"^\s*(?:import|export)\b", re.M)


# The longest clause that a tip of the anatomy shows (DesignComponent-BR-5, Part-BR-4)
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


class Designer(Pages):
    """The design of a specification: its checks, and the files that the checker writes."""

    def check_design(self) -> None:
        components: dict[str, Item] = self.components()
        self.check_unlinked_design()
        self.check_library_system()
        self.check_components(components)
        self.check_prefixes()
        for design in self.ui_designs:
            self.check_ui_design(design, self.drawable(design))
        for system in self.systems():
            folder: Path = system.file.parent
            own: dict[str, Item] = self.components_of(system)
            self.check_styles(folder / STYLES, own)
            self.check_scripts(folder / SCRIPTS, own)
            self.check_uses(system, own, components)
            self.check_icon_names(system)
        # The tokens are read, and their errors reported, as tokens.css is written
        self.check_generated_design()

    def check_library_system(self) -> None:
        """A design system of the Library serves several products, so its files link no item of one of them (DesignSystem-BR-5)."""
        library: Path | None = self.library_folder
        if library is None:
            return
        for doc in self.docs:
            if not doc.path.is_relative_to(library):
                continue
            for label, line in doc.labels:
                if (target := self.resolve(label)) is not None and not target.file.is_relative_to(library):
                    self.error(doc.path, line, "DesignSystem-BR-5", f"[{label}] is an item of {self.root.name}; a design system of the Library links no item of a product, as several name it")

    def check_unlinked_design(self) -> None:
        """No item outside `design/` links a DesignItem (Design-BR-1)."""
        design_folder: Path = self.root / DESIGN_FOLDER
        for doc in self.docs:
            if design_folder in self.in_specification(doc.path).parents:
                continue
            for label, line in doc.labels:
                if (target := self.resolve(label)) is not None and target.kind in DESIGN:
                    self.error(doc.path, line, "Design-BR-1", f"[{label}] is an item of the design, which no item outside `{DESIGN_FOLDER}/` links")

    def check_components(self, components: dict[str, Item]) -> None:
        """The tag of each DesignComponent (DesignComponent-BR-1), and the opening clause of its description (DesignComponent-BR-5)."""
        for item in self.of_kind("DesignComponent"):
            opening: str = summary(plain(item.description or ""))
            if len(opening) > SUMMARY_MAX:
                self.error(item.file, item.line, "DesignComponent-BR-5", f"the description opens with a clause of {len(opening)} characters, which the tip of the anatomy shows; open it with what it is, {SUMMARY_MAX} at most, then `:` and its details")
            value: Field | None = item.fields.get("tag")
            if value is None:
                continue
            tag: re.Match[str] | None = TAG.fullmatch(value.value)
            if tag is None:
                self.error(item.file, value.line, "DesignComponent-BR-1", "`tag` is the name of a custom element in backticks: lowercase letters and digits joined by `-`, with one `-` at least, e.g. `bill-lines`")
            elif components.get(tag.group(1)) is not item:
                self.error(item.file, value.line, "DesignComponent-BR-1", f"the tag `{tag.group(1)}` is also the tag of {components[tag.group(1)].qid}")

    def check_prefixes(self) -> None:
        """The tags of the components of a channel start with one name, the same for all, and those of the shared design system with none of
        these names (DesignComponent-BR-2)."""
        prefixes: dict[str, str] = {}
        for system in self.channel_systems:
            own: dict[str, Item] = self.components_of(system)
            if not own:
                continue
            prefix: str = Counter(tag.split("-")[0] for tag in own).most_common(1)[0][0]
            prefixes[prefix] = system.qid
            for tag, item in own.items():
                if tag.split("-")[0] != prefix:
                    self.error(item.file, item.fields["tag"].line, "DesignComponent-BR-2", f"the tags of the components of {system.qid} start with one name, the same for all, `{prefix}-`; `{tag}` does not")
        for tag, item in self.components_of(self.design_system).items():
            if (channel := prefixes.get(tag.split("-")[0])) is not None:
                self.error(item.file, item.fields["tag"].line, "DesignComponent-BR-2", f"`{tag}` is the tag of a shared component, and starts with `{tag.split('-')[0]}-`, the name of {channel} in the tags of its components")

    def check_ui_design(self, design: Item, components: dict[str, Item]) -> None:
        channel: Item | None = self.by_qid.get(design.id)
        if channel is None or channel.kind != "Channel":
            self.error(design.file.parent, 0, "ChannelDesign-BR-1", f"the folder of a channel design is named by the ID of a Channel of the product; there is no channel {design.id}")
        elif field_value(channel, "kind") != "ui":
            self.error(design.file.parent, 0, "ChannelDesign-BR-1", f"{design.id} is a channel of kind `{field_value(channel, 'kind')}`, which has no design yet; only a channel of kind `ui` has one")
        shell: Item | None = self.shell_of(design)
        contexts: list[Item] = self.contexts_of(design)
        if shell is None and contexts:
            self.error(design.file.parent, 0, "UIDesign-BR-1", f"the design of {design.id} has interaction contexts, and no {SHELL}.md")
        if shell is not None:
            self.check_starts(shell, design)
            self.check_shell_names(shell)
        framing: Item | None = self.labels_of(shell, "component")[0] if shell is not None and self.labels_of(shell, "component") else None
        if shell is not None and framing is not None and framing.kind == "DesignComponent" and framing not in components.values():
            self.error(shell.file, shell.fields["component"].line, "Shell-BR-2", f"{framing.qid} is a component of neither the design system of {design.id} nor the shared one")
        frame: str | None = self.tag_of(framing)
        for context in contexts:
            self.check_context(context, design, frame, components)

    def token_contexts(self) -> dict[str, list[str]] | None:
        """The contexts of each modifier of the tokens, read with no error reported, which the reading of the tokens reports; None with no tokens."""
        if self.design_system is None or not (path := self.design_system.file.parent / TOKENS).is_file():
            return None
        try:
            data: object = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            return None
        modifiers: dict[str, object] = as_dict((as_dict(data) or {}).get("modifiers")) or {}
        return {name: sorted(as_dict((as_dict(modifier) or {}).get("contexts")) or {}) for name, modifier in modifiers.items()}

    def check_shell_names(self, shell: Item) -> None:
        """The themes and the layouts of a shell: in lowercase kebab-case, each once, and contexts of the tokens (Shell-BR-3)."""
        contexts: dict[str, list[str]] | None = self.token_contexts()
        for key, modifier in (("themes", THEME), ("layouts", LAYOUT)):
            value: Field | None = shell.fields.get(key)
            if value is None:
                continue
            names: list[str] = self.names_of(shell, key)
            if not names or any(LOWER_KEBAB.fullmatch(name) is None for name in names) or len(set(names)) != len(names):
                self.error(shell.file, value.line, "Shell-BR-3", f"`{key}` is names in lowercase kebab-case, separated by commas, each once")
                continue
            if contexts is None:
                continue
            for name in names:
                if name not in contexts.get(modifier, []):
                    self.error(shell.file, value.line, "Shell-BR-3", f"`{name}` is no context of the modifier `{modifier}` of the tokens")

    def check_starts(self, shell: Item, design: Item) -> None:
        """Where the channel starts (Shell-BR-1)."""
        value: Field | None = shell.fields.get("start")
        if value is None:
            return
        if value.value or not value.bullet.children:
            self.error(shell.file, value.line, "Shell-BR-1", "`start` has a sub-bullet per interaction context where the channel starts, and nothing after `start:`")
        starts = value.bullet.children
        for child in starts:
            entry: re.Match[str] | None = START.fullmatch(child.text)
            target: Item | None = self.resolve(f"`{entry.group(1)}`") if entry is not None else None
            if entry is None:
                self.error(shell.file, child.line, "Shell-BR-1", "a start is the link to an interaction context, then `, when` and its condition")
            elif target is None or target.kind != "InteractionContext" or target.container is not design:
                self.error(shell.file, child.line, "Shell-BR-1", f"a start is an interaction context of {design.id}; [`{entry.group(1)}`] is not one")
            elif entry.group(2) is None and len(starts) > 1:
                self.error(shell.file, child.line, "Shell-BR-1", f"the channel starts in {len(starts)} interaction contexts, and each says when, `, when` and its condition")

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
            if target.kind == "InteractionContext" and (target.container is not design or target is context):
                self.error(context.file, context.fields["leads_to"].line, "InteractionContext-BR-2", f"`leads_to` names interaction contexts of {design.id} but itself; {target.qid} is not one")
        self.check_named_drawings(context)
        icons: dict[str, str] = {**self.icons_of(self.design_system), **self.icons_of(self.system_of(design))}
        used: list[str] = []
        for drawing in self.drawings_of(context):
            if drawing.html is None:
                continue
            of: str = f"the drawing {drawing.name}" if drawing.name is not None else "the drawing"
            tags: list[str] = list(dict.fromkeys(CUSTOM_ELEMENT.findall(drawing.html)))
            for tag in tags:
                if tag not in components:
                    self.error(context.file, drawing.line, "InteractionContext-BR-3", f"<{tag}> in {of} is the tag of no DesignComponent of the design system of {design.id}, or of the shared one")
            for tag in dict.fromkeys(TITLED_ELEMENT.findall(drawing.html)):
                self.error(context.file, drawing.line, "InteractionContext-BR-3", f"<{tag}> in {of} takes `title`, which the browser shows as a tooltip over all of it, hiding the tip of the anatomy; name the attribute otherwise, e.g. `heading`")
            drawn: str = drawing.html.strip()
            if frame is not None and not (drawn.startswith(f"<{frame}") and drawn.endswith(f"</{frame}>")):
                self.error(context.file, drawing.line, "Shell-BR-2", f"{of} is one element, <{frame}>, the component of the shell, with the rest inside it")
            for match in ICON_ATTRIBUTE.finditer(drawing.html):
                for name in match.group(1).split():
                    if name not in icons:
                        self.error(context.file, drawing.line, "DesignSystem-BR-4", f"`icon` in {of} names `{name}`, which no `--icon-{name}` of the assets of the design systems of {design.id} defines")
            used += [tag for tag in tags if tag not in used]
        self.check_parts(context, [tag for tag in used if tag != frame and tag in components], components, supported)

    def check_named_drawings(self, context: Item) -> None:
        """`## Drawing` holds one `html` block, or named drawings, a `###` each, two or more, each named once and with its `html` block
        (InteractionContext-BR-6)."""
        line: int = context.drawing_line or context.line
        named: list[Drawing] = [drawing for drawing in context.drawings if drawing.name is not None]
        own: Drawing | None = next((drawing for drawing in context.drawings if drawing.name is None), None)
        if own is None or (not named and own.html is None):
            self.error(context.file, line, "InteractionContext-BR-6", "`## Drawing` holds one `html` block, the drawing of the interaction context, or named drawings, a `###` each with its own")
        elif named and own.html is not None:
            self.error(context.file, line, "InteractionContext-BR-6", "with named drawings, `## Drawing` holds no `html` block of its own: each is under the `###` of its name")
        if len(named) == 1:
            self.error(context.file, named[0].line, "InteractionContext-BR-6", "named drawings are two or more; with one, its `html` block is right under `## Drawing`, with no `###`")
        seen: set[str] = set()
        for drawing in named:
            if drawing.html is None:
                self.error(context.file, drawing.line, "InteractionContext-BR-6", f"the drawing {drawing.name} holds one `html` block")
            if drawing.name in seen:
                self.error(context.file, drawing.line, "InteractionContext-BR-6", f"the drawing {drawing.name} is named twice")
            seen.add(drawing.name or "")

    def check_uses(self, system: Item, own: dict[str, Item], components: dict[str, Item]) -> None:
        """`uses` of a component names components that it may draw, of its design system or of the shared one, and holds each component whose tag the
        script of the component writes in its own code, between its `customElements.define` and the next (DesignComponent-BR-4)."""
        allowed: dict[str, Item] = {**self.components_of(self.design_system), **own}
        path: Path = system.file.parent / SCRIPTS
        text: str = path.read_text(encoding="utf-8") if path.is_file() else ""
        defines: list[re.Match[str]] = list(DEFINE.finditer(text))
        code: dict[str, str] = {match.group(1): text[match.start() : defines[index + 1].start() if index + 1 < len(defines) else len(text)] for index, match in enumerate(defines)}
        for tag, item in own.items():
            value: Field | None = item.fields.get("uses")
            line: int = value.line if value is not None else item.line
            uses: list[Item] = self.labels_of(item, "uses")
            for target in uses:
                if target.kind != "DesignComponent" or target is item or target not in allowed.values():
                    self.error(item.file, line, "DesignComponent-BR-4", f"`uses` names components that {item.qid} may draw, of its design system or of the shared one, but itself; {target.qid} is not one")
            for drawn in dict.fromkeys(CUSTOM_ELEMENT.findall(code.get(tag, ""))):
                target = components.get(drawn)
                if drawn == tag or target is None:
                    continue
                if target not in allowed.values():
                    self.error(item.file, line, "DesignComponent-BR-4", f"the script of <{tag}> draws <{drawn}>, the tag of {target.qid}, a component of neither its design system nor the shared one")
                elif target not in uses:
                    self.error(item.file, line, "DesignComponent-BR-4", f"the script of <{tag}> draws <{drawn}>, the tag of {target.qid}, which `uses` lacks")

    def check_icon_names(self, system: Item) -> None:
        """Each `--icon-<name>` of `assets.css` of a design system is the code point of a glyph in hexadecimal, and each name that its script writes
        whole in `icon="…"` is one of the design system or of the shared one (DesignSystem-BR-4)."""
        defined: dict[str, str] = self.icons_of(system)
        assets: Path = system.file.parent / ASSETS
        for name, value in defined.items():
            if CODE_POINT.fullmatch(value) is None:
                written: str = assets.read_text(encoding="utf-8")
                self.error(assets, written.count("\n", 0, max(written.find(f"--icon-{name}"), 0)) + 1, "DesignSystem-BR-4", f"`--icon-{name}` is the code point of a glyph in hexadecimal, e.g. `e938`; `{value}` is not")
        path: Path = system.file.parent / SCRIPTS
        if not path.is_file():
            return
        icons: dict[str, str] = {**self.icons_of(self.design_system), **defined}
        text: str = path.read_text(encoding="utf-8")
        for match in ICON_ATTRIBUTE.finditer(text):
            for name in match.group(1).split():
                if name not in icons:
                    self.error(path, text.count("\n", 0, match.start()) + 1, "DesignSystem-BR-4", f"`icon` names `{name}`, which no `--icon-{name}` of the assets of this design system or of the shared one defines")

    def check_parts(self, context: Item, used: list[str], components: dict[str, Item], supported: set[str]) -> None:
        """A part per component that the drawing uses (InteractionContext-BR-4), each of its form (Part-BR-1), with steps of the interaction context
        (Part-BR-2), and fields of the model (Part-BR-3)."""
        placed: list[Item] = []
        for bullet in context.part_bullets:
            part: re.Match[str] | None = PART.fullmatch(bullet.text)
            component: Item | None = self.resolve(f"`{part.group(1)}`") if part is not None else None
            if part is None or component is None or component.kind != "DesignComponent":
                self.error(context.file, bullet.line, "Part-BR-1", "a part is the link to a DesignComponent, then `: ` and what it does there")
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
                self.error(context.file, context.drawing_line or context.line, "InteractionContext-BR-4", f"<{tag}> is in the drawing, and `## Parts` has no part [`{components[tag].qid}`]")
        for index, tag in enumerate(placed_tags):
            if tag not in used or tag in placed_tags[:index]:
                why: str = "twice" if tag in placed_tags[:index] else "and the drawing does not use it"
                self.error(context.file, context.drawing_line or context.line, "InteractionContext-BR-4", f"`## Parts` has [`{placed[index].qid}`] {why}")

    def check_styles(self, path: Path, components: dict[str, Item]) -> None:
        """`components.css` of a design system selects its own components by their tags, with values from the tokens only (DesignSystem-BR-1)."""
        if not path.is_file():
            return
        text: str = re.sub(r"/\*.*?\*/", lambda match: re.sub(r"[^\n]", " ", match.group(0)), path.read_text(encoding="utf-8"), flags=re.S)
        for rule in RULE.finditer(text):
            line: int = text.count("\n", 0, rule.start(1) + len(rule.group(1)) - len(rule.group(1).lstrip())) + 1
            for selector in rule.group(1).split(","):
                # The tag of a component, after the attributes that a page sets on <html>, if any, e.g. `[data-layout="phone"] pos-shell`
                head: re.Match[str] | None = re.match(r'\s*(?:\[data-(?:profile|theme|layout)="[^"]*"\]\s+)*([a-z][a-z0-9]*(?:-[a-z0-9]+)+)', selector)
                if head is None or head.group(1) not in components:
                    self.error(path, line, "DesignSystem-BR-1", f"`{selector.strip()}` does not start with the tag of a component of this design system")
            for declaration in rule.group(2).split(";"):
                value: str = VAR.sub("", declaration.partition(":")[2])
                if RAW_COLOR.search(value) or RAW_SIZE.search(value):
                    at: int = text.count("\n", 0, rule.start(2) + rule.group(2).find(declaration)) + 1
                    self.error(path, at, "DesignSystem-BR-1", f"`{declaration.strip()}` has a colour or a size of its own; take it from a token, `var(--…)`")

    def check_scripts(self, path: Path, components: dict[str, Item]) -> None:
        """`components.js` defines the custom element of each DesignComponent, and no other, as a classic script (DesignSystem-BR-2)."""
        if not path.is_file():
            if components:
                self.error(path.parent, 0, "DesignSystem-BR-2", f"the design system has components, and no `{SCRIPTS}` that defines them")
            return
        text: str = path.read_text(encoding="utf-8")
        defined: dict[str, int] = {match.group(1): text.count("\n", 0, match.start()) + 1 for match in DEFINE.finditer(text)}
        for tag, item in components.items():
            if tag not in defined:
                self.error(path, 1, "DesignSystem-BR-2", f"no `customElements.define('{tag}', …)` for {item.qid}")
        for tag, line in defined.items():
            if tag not in components:
                self.error(path, line, "DesignSystem-BR-2", f"<{tag}> is the tag of no DesignComponent")
        if (module := MODULE.search(text)) is not None:
            self.error(path, text.count("\n", 0, module.start()) + 1, "DesignSystem-BR-2", "a classic script has no `import` or `export`, so that a page opened from a file loads it")
