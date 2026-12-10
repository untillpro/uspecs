"""The design of a specification: its checks, and the files that the checker writes for it, `tokens.css` of the design system, and the anatomy of each
interaction context with the navigation map of each channel."""

from __future__ import annotations

import html
import json
import os
import re
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from .checks import Checker
from .format import (
    FIX_COMMAND,
    ASSETS, CODE_POINT, CUSTOM_ELEMENT, DESIGN, DESIGN_FOLDER, IC, ICON_ATTRIBUTE, ICON_PROPERTY, LOWER_KEBAB, NAVIGATION, PART, SCRIPTS, SHELL, SHOWN, SHOWN_LIST,
    SHOWS, START, STYLES, TAG, TITLED_ELEMENT, TOKENS, TOKENS_CSS, SPECSHUB_FOLDER, TYPE, VIEWER_CSS, VIEWER_JS,
)
from .load import Drawing, Field, Item, field_value
from .md import LABEL
from .model import SKILL_DIR

# The viewer that the checker writes into each page of the anatomy, a script and its styles
VIEWER: Path = SKILL_DIR / "scripts" / "anatomy"
# The version of the Design Tokens Format, the set and the modifier of a bundled resolver document, and the order that resolves them
FORMAT_VERSION: str = "2025.10"
BASE: str = "base"
PROFILE: str = "profile"
THEME: str = "theme"
LAYOUT: str = "layout"
# The modifiers of the tokens, in the order that resolves them, each with the attribute of `<html>` that a page sets to its context
MODIFIERS: dict[str, str] = {PROFILE: "data-profile", THEME: "data-theme", LAYOUT: "data-layout"}
TYPES: frozenset[str] = frozenset(
    {"color", "dimension", "fontFamily", "fontWeight", "duration", "cubicBezier", "number", "strokeStyle", "border", "transition", "shadow", "gradient", "typography"}
)
ALIAS: re.Pattern[str] = re.compile(r"\{([^{}]+)\}")
FONT_WEIGHTS: dict[str, int] = {
    "thin": 100, "hairline": 100, "extra-light": 200, "ultra-light": 200, "light": 300, "normal": 400, "regular": 400, "book": 400, "medium": 500,
    "semi-bold": 600, "demi-bold": 600, "bold": 700, "extra-bold": 800, "ultra-bold": 800, "black": 900, "heavy": 900, "extra-black": 950, "ultra-black": 950,
}
COLOR_FUNCTIONS: frozenset[str] = frozenset({"hsl", "hwb", "lab", "lch", "oklab", "oklch"})
# A colour or a size of its own in a declaration of `components.css`, once the `var(…)` in it are taken out
RAW_COLOR: re.Pattern[str] = re.compile(r"#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(")
RAW_SIZE: re.Pattern[str] = re.compile(r"(?<![\w.-])(?!0(?:\.0+)?(?:[a-z]|$))\d*\.?\d+(?:px|rem|em|pt|vh|vw|vmin|vmax|ch|ex|cm|mm|in)\b")
VAR: re.Pattern[str] = re.compile(r"var\((?:[^()]|\([^()]*\))*\)")
RULE: re.Pattern[str] = re.compile(r"([^{};]+)\{([^{}]*)\}")
DEFINE: re.Pattern[str] = re.compile(r"customElements\.define\(\s*['\"]([^'\"]+)['\"]")
MODULE: re.Pattern[str] = re.compile(r"^\s*(?:import|export)\b", re.M)


def as_dict(value: object) -> dict[str, object] | None:
    return cast(dict[str, object], value) if isinstance(value, dict) else None


def as_list(value: object) -> list[object] | None:
    return cast(list[object], value) if isinstance(value, list) else None


def number(value: object) -> str | None:
    """A JSON number as CSS writes it, with no `.0` on a whole number."""
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return None
    return str(int(value)) if float(value).is_integer() else str(value)


def aliases(value: object) -> list[str]:
    """The paths that the aliases in a value name, a string that is a path in braces, e.g. `{color.accent}`, at any depth of the value."""
    if isinstance(value, str):
        return [alias.group(1)] if (alias := ALIAS.fullmatch(value)) is not None else []
    if (fields := as_dict(value)) is not None:
        return [path for part in fields.values() for path in aliases(part)]
    return [path for part in as_list(value) or [] for path in aliases(part)]


def var_name(path: tuple[str, ...]) -> str:
    """The custom property of a token: its path, the names of its groups and its own, joined by `-`, with `-` for a space; the root token of a
    group, `$root`, is the group itself."""
    return "--" + "-".join(part.replace(" ", "-") for part in path if part != "$root")


def plain(text: str) -> str:
    """A text of the specification with its links as their labels, as a page shows it."""
    return re.sub(r"\[`?([^`\]]+)`?\]", r"\1", text)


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


@dataclass
class Token:
    """A token of the set `base`: its type, its value, and what it is for."""

    type: str | None
    value: object
    description: str | None


class Designer(Checker):
    """The design of a specification: its checks, and the files that the checker writes."""

    # --- the items of the design

    def channel_of(self, item: Item) -> Item | None:
        """The container of a DesignItem in a channel: the folder of its channel."""
        return item.container if item.container is not None and item.container in self.ui_designs else None

    def shell_of(self, design: Item) -> Item | None:
        return next((item for item in self.items if item.kind == SHELL and item.container is design), None)

    def contexts_of(self, design: Item) -> list[Item]:
        return [item for item in self.items if item.kind == "InteractionContext" and item.container is design]

    def components(self) -> dict[str, Item]:
        """The Components of all the design systems, by their tags."""
        found: dict[str, Item] = {}
        for item in self.of_kind("DesignComponent"):
            if (tag := TAG.fullmatch(field_value(item, "tag") or "")) is not None:
                found.setdefault(tag.group(1), item)
        return found

    def systems(self) -> list[Item]:
        """The design systems: the shared one, then the one of each channel that has one."""
        return ([self.design_system] if self.design_system is not None else []) + self.channel_systems

    def system_of(self, design: Item) -> Item | None:
        """The design system of a channel, `<Channel>/ds/`, if it has one."""
        return next((system for system in self.channel_systems if system.container is design), None)

    def components_of(self, system: Item | None) -> dict[str, Item]:
        """The Components of one design system, by their tags."""
        return {tag: item for tag, item in self.components().items() if system is not None and item.container is system}

    def drawable(self, design: Item) -> dict[str, Item]:
        """The Components that the drawings of a channel use: those of the shared design system, and those of its own."""
        return {**self.components_of(self.design_system), **self.components_of(self.system_of(design))}

    def labels_of(self, item: Item, key: str) -> list[Item]:
        value: Field | None = item.fields.get(key)
        return [target for label in LABEL.findall(value.value if value is not None else "") if (target := self.resolve(label)) is not None]

    def tag_of(self, component: Item | None) -> str | None:
        tag = TAG.fullmatch(field_value(component, "tag") or "") if component is not None else None
        return tag.group(1) if tag is not None else None

    def drawings_of(self, context: Item) -> list[Drawing]:
        """The drawings of an interaction context: its named ones, or, with none, the one of `## Drawing`."""
        named: list[Drawing] = [drawing for drawing in context.drawings if drawing.name is not None]
        return named or context.drawings[:1]

    def icons_of(self, system: Item | None) -> dict[str, str]:
        """The names of the glyphs that `assets.css` of a design system defines, `--icon-<name>`, each with its value."""
        path: Path | None = system.file.parent / ASSETS if system is not None else None
        if path is None or not path.is_file():
            return {}
        text: str = re.sub(r"/\*.*?\*/", "", path.read_text(encoding="utf-8"), flags=re.S)
        return {match.group(1): match.group(2).strip() for match in ICON_PROPERTY.finditer(text)}

    # --- checks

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

    # --- tokens

    def expected_contexts(self) -> dict[str, list[str]]:
        """The modifiers that the tokens have, with their contexts: a profile per channel of kind `ui`, and the themes and the layouts that the
        shells name, each modifier only when some shell names one of it."""
        expected: dict[str, list[str]] = {PROFILE: sorted(item.id for item in self.of_kind("Channel") if field_value(item, "kind") == "ui")}
        for modifier, key in ((THEME, "themes"), (LAYOUT, "layouts")):
            names: list[str] = sorted({name for shell in self.of_kind(SHELL) for name in self.names_of(shell, key)})
            if names:
                expected[modifier] = names
        return expected

    def names_of(self, shell: Item, key: str) -> list[str]:
        """The themes or the layouts that a shell names, in its order."""
        return [name.strip() for name in (field_value(shell, key) or "").split(",") if name.strip()]

    def read_tokens(self, folder: Path) -> tuple[dict[tuple[str, ...], Token], dict[str, dict[str, dict[tuple[str, ...], object]]]] | None:
        """The tokens of the set `base`, and the values of each context of each modifier, from `tokens.resolver.json`, with the errors of its form
        (Token-BR-1, Token-BR-2, Token-BR-3); None when there is no file, or it is no JSON."""
        path: Path = folder / TOKENS
        if not path.is_file():
            return None
        try:
            data: object = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as problem:
            self.error(path, problem.lineno, "Token-BR-1", f"{TOKENS} is no JSON: {problem.msg}")
            return None
        root: dict[str, object] | None = as_dict(data)
        if root is None:
            self.error(path, 1, "Token-BR-1", f"{TOKENS} is a resolver document, a JSON object")
            return None
        if root.get("version") != FORMAT_VERSION:
            self.error(path, 1, "Token-BR-1", f"`version` of a resolver document is `{FORMAT_VERSION}`")
        expected: dict[str, list[str]] = self.expected_contexts()
        present: dict[str, object] = (as_dict(root.get("modifiers")) or {}) if self.library_system else {}
        order: list[dict[str, str]] = [{"$ref": f"#/sets/{BASE}"}, *({"$ref": f"#/modifiers/{modifier}"} for modifier in MODIFIERS if modifier in expected or modifier in present)]
        if root.get("resolutionOrder") != order:
            self.error(path, 1, "Token-BR-1", "`resolutionOrder` is the set `base`, then the modifiers `profile`, `theme`, and `layout` that there are: " + json.dumps(order))
        sets: dict[str, object] = as_dict(root.get("sets")) or {}
        base: dict[str, object] = as_dict(sets.get(BASE)) or {}
        sources: list[object] = as_list(base.get("sources")) or []
        if set(sets) != {BASE} or not sources:
            self.error(path, 1, "Token-BR-1", f"`sets` has one set, `{BASE}`, with its tokens inline in `sources`")
        tokens: dict[tuple[str, ...], Token] = {}
        for source in sources:
            if (group := as_dict(source)) is None or "$ref" in group:
                self.error(path, 1, "Token-BR-1", f"the sources of `{BASE}` are tokens inline, a bundled resolver document")
                continue
            self.walk_tokens(path, group, (), None, tokens)
        modifiers: dict[str, object] = as_dict(root.get("modifiers")) or {}
        # A design system of the Library serves the channels of several products: it holds their profiles, themes, and layouts, and this product
        # needs only its own among them
        shared: bool = self.library_system
        for name in sorted(set(modifiers) - set(expected)):
            if shared and name in MODIFIERS:
                continue
            why: str = "which no shell names" if name in MODIFIERS else f"the modifiers are {', '.join(f'`{modifier}`' for modifier in MODIFIERS)}"
            self.error(path, 1, "Token-BR-1", f"the modifier `{name}` is not of the tokens: {why}")
        values: dict[str, dict[str, dict[tuple[str, ...], object]]] = {}
        # A design system of the Library is written whole, every modifier of its tokens, so that each product that names it writes the same tokens.css
        walked: dict[str, list[str]] = {**{name: [] for name in MODIFIERS if name in modifiers}, **expected} if shared else expected
        for modifier, names in walked.items():
            contexts: dict[str, object] = as_dict((as_dict(modifiers.get(modifier)) or {}).get("contexts")) or {}
            if shared and set(names) - set(contexts) and modifier in expected:
                what = "channel of kind `ui`" if modifier == PROFILE else f"{modifier} that a shell names"
                self.error(path, 1, "Token-BR-1", f"the modifier `{modifier}` of this design system of the Library has a context per {what} of each product that names it; it has none for {', '.join(sorted(set(names) - set(contexts)))}")
            elif not shared and sorted(contexts) != names:
                what: str = "channel of kind `ui`" if modifier == PROFILE else f"{modifier} that a shell names"
                self.error(path, 1, "Token-BR-1", f"the modifier `{modifier}` has a context per {what}: {', '.join(names) or 'none'}")
            values[modifier] = {}
            for name, context in contexts.items():
                values[modifier][name] = {}
                for source in as_list(context) or [context]:
                    if (group := as_dict(source)) is None or "$ref" in group:
                        self.error(path, 1, "Token-BR-1", f"the context {name} of `{modifier}` is a list of tokens inline")
                        continue
                    self.walk_profile(path, name, group, (), tokens, values[modifier][name])
        for token_path, token in tokens.items():
            self.check_token_value(path, token_path, token.type, token.value, tokens, "Token-BR-2")
        return tokens, values

    def walk_tokens(self, path: Path, group: dict[str, object], at: tuple[str, ...], inherited: str | None, tokens: dict[tuple[str, ...], Token]) -> None:
        own: object = group.get("$type")
        kind: str | None = own if isinstance(own, str) else inherited
        for name, child in group.items():
            if name.startswith("$") and name != "$root":
                continue
            node: dict[str, object] | None = as_dict(child)
            where: str = ".".join((*at, name))
            if any(mark in name for mark in "{}.") or (name.startswith("$") and name != "$root") or node is None:
                self.error(path, 1, "Token-BR-2", f"`{where}` is a token or a group, a JSON object whose name has no `{{`, `}}`, or `.`, and starts with no `$`")
                continue
            if "$value" not in node:
                self.walk_tokens(path, node, (*at, name), kind, tokens)
                continue
            token_type: object = node.get("$type", kind)
            description: object = node.get("$description")
            if not isinstance(token_type, str) or token_type not in TYPES:
                self.error(path, 1, "Token-BR-2", f"the token `{where}` has a `$type` of its own or of a group above it, one of the types of the format")
            if not isinstance(description, str) or not description.strip():
                self.error(path, 1, "Token-BR-2", f"the token `{where}` has `$description`, what it is for")
            tokens[(*at, name)] = Token(token_type if isinstance(token_type, str) else None, node.get("$value"), description if isinstance(description, str) else None)

    def walk_profile(self, path: Path, profile: str, group: dict[str, object], at: tuple[str, ...], tokens: dict[tuple[str, ...], Token], values: dict[tuple[str, ...], object]) -> None:
        for name, child in group.items():
            node: dict[str, object] | None = as_dict(child)
            where: str = ".".join((*at, name))
            if node is None:
                self.error(path, 1, "Token-BR-3", f"`{where}` of the context {profile} is a group or a token of the base")
                continue
            if "$value" not in node:
                self.walk_profile(path, profile, node, (*at, name), tokens, values)
                continue
            token: Token | None = tokens.get((*at, name))
            if token is None or set(node) != {"$value"}:
                self.error(path, 1, "Token-BR-3", f"`{where}` of the context {profile} is a token of the base, with `$value` only")
                continue
            values[(*at, name)] = node["$value"]
            self.check_token_value(path, (*at, name), token.type, node["$value"], tokens, "Token-BR-3")

    def check_token_value(self, path: Path, token_path: tuple[str, ...], kind: str | None, value: object, tokens: dict[tuple[str, ...], Token], rule: str) -> None:
        """The value of a token is in the form of its type, and an alias in it names a token of the base."""
        for alias in aliases(value):
            if tuple(alias.split(".")) not in tokens:
                self.error(path, 1, "Token-BR-3", f"`{{{alias}}}` in `{'.'.join(token_path)}` names no token of the base")
        if kind is not None and kind in TYPES and self.css_values(token_path, kind, value) is None:
            self.error(path, 1, rule, f"the value of `{'.'.join(token_path)}` is not in the form of the type `{kind}`")

    def css_values(self, token_path: tuple[str, ...], kind: str, value: object) -> list[tuple[str, str]] | None:
        """The custom properties of a token, with their values in CSS; a typography is one per part; None when the value is not of its type."""
        if kind == "typography":
            parts: dict[str, object] | None = as_dict(value)
            if parts is None:
                return self.alias(value, token_path)
            found: list[tuple[str, str]] = []
            for key, part_type in (("fontFamily", "fontFamily"), ("fontSize", "dimension"), ("fontWeight", "fontWeight"), ("letterSpacing", "dimension"), ("lineHeight", "number")):
                if key in parts:
                    css: str | None = self.css(part_type, parts[key])
                    if css is None:
                        return None
                    found.append((var_name((*token_path, re.sub(r"[A-Z]", lambda match: "-" + match.group(0).lower(), key))), css))
            return found
        css = self.css(kind, value)
        return [(var_name(token_path), css)] if css is not None else None

    def alias(self, value: object, token_path: tuple[str, ...]) -> list[tuple[str, str]] | None:
        css: str | None = self.css("alias", value)
        return [(var_name(token_path), css)] if css is not None else None

    def css(self, kind: str, value: object) -> str | None:
        """A value of a type of the Design Tokens Format in CSS, or None when it is not of that type."""
        if isinstance(value, str) and (alias := ALIAS.fullmatch(value)) is not None:
            return f"var({var_name(tuple(alias.group(1).split('.')))})"
        fields: dict[str, object] | None = as_dict(value)
        items: list[object] | None = as_list(value)
        if kind == "color" and fields is not None:
            space: object = fields.get("colorSpace")
            components: list[object] = as_list(fields.get("components")) or []
            alpha: str | None = number(fields.get("alpha")) if "alpha" in fields else None
            hex_value: object = fields.get("hex")
            values: list[str | None] = ["none" if part == "none" else number(part) for part in components]
            if not isinstance(space, str) or len(values) != 3 or None in values:
                return None
            if space == "srgb" and isinstance(hex_value, str) and re.fullmatch(r"#[0-9a-fA-F]{6}", hex_value):
                return hex_value if alpha is None else f"color(srgb {' '.join(str(part) for part in values)} / {alpha})"
            joined: str = " ".join(str(part) for part in values) + (f" / {alpha}" if alpha is not None else "")
            return f"{space}({joined})" if space in COLOR_FUNCTIONS else f"color({space} {joined})"
        if kind in ("dimension", "duration") and fields is not None:
            amount: str | None = number(fields.get("value"))
            unit: object = fields.get("unit")
            units: tuple[str, ...] = ("px", "rem") if kind == "dimension" else ("ms", "s")
            return f"{amount}{unit}" if amount is not None and unit in units else None
        if kind == "number":
            return number(value)
        if kind == "fontFamily":
            names: list[object] = items if items is not None else [value]
            if not names or not all(isinstance(name, str) for name in names):
                return None
            return ", ".join(f'"{name}"' if " " in str(name) else str(name) for name in names)
        if kind == "fontWeight":
            if isinstance(value, str):
                return str(FONT_WEIGHTS[value]) if value in FONT_WEIGHTS else None
            weight: str | None = number(value)
            return weight if weight is not None and 1 <= float(weight) <= 1000 else None
        if kind == "cubicBezier" and items is not None and len(items) == 4:
            points: list[str | None] = [number(point) for point in items]
            return f"cubic-bezier({', '.join(str(point) for point in points)})" if None not in points else None
        if kind == "strokeStyle":
            return value if isinstance(value, str) else "dashed" if fields is not None else None
        if kind == "border" and fields is not None:
            return self.joined([("dimension", fields.get("width")), ("strokeStyle", fields.get("style")), ("color", fields.get("color"))])
        if kind == "transition" and fields is not None:
            return self.joined([("duration", fields.get("duration")), ("cubicBezier", fields.get("timingFunction")), ("duration", fields.get("delay"))])
        if kind == "shadow":
            layers: list[object] = items if items is not None else [value]
            shadows: list[str] = []
            for layer in layers:
                shadow: dict[str, object] | None = as_dict(layer)
                if shadow is None:
                    return None
                body: str | None = self.joined([(part_type, shadow.get(key)) for key, part_type in (("offsetX", "dimension"), ("offsetY", "dimension"), ("blur", "dimension"), ("spread", "dimension"), ("color", "color"))])
                if body is None:
                    return None
                shadows.append(("inset " if shadow.get("inset") is True else "") + body)
            return ", ".join(shadows)
        if kind == "gradient" and items is not None:
            stops: list[str] = []
            for stop in items:
                entry: dict[str, object] | None = as_dict(stop)
                color: str | None = self.css("color", entry.get("color")) if entry is not None else None
                position: str | None = number(entry.get("position")) if entry is not None else None
                if color is None or position is None:
                    return None
                stops.append(f"{color} {number(min(max(float(position), 0.0), 1.0) * 100)}%")
            return f"linear-gradient({', '.join(stops)})"
        return None

    def joined(self, parts: list[tuple[str, object]]) -> str | None:
        values: list[str | None] = [self.css(kind, value) for kind, value in parts]
        return " ".join(str(value) for value in values) if None not in values else None

    def tokens_css(self, folder: Path) -> str | None:
        """`tokens.css`, written from `tokens.resolver.json`: the tokens of the base in `:root`, then the values of each context of each modifier, in the
        order that resolves them, under the attribute that a page sets, e.g. `[data-theme="dark"]`; as the selectors weigh the same, a later one wins."""
        read = self.read_tokens(folder)
        if read is None:
            return None
        tokens, contexts = read
        lines: list[str] = [f"/* Written by the checker of the uspecs-specshub skill from {TOKENS}; never edit it by hand */", "", ":root {"]
        for token_path, token in tokens.items():
            for name, css in (self.css_values(token_path, token.type, token.value) or []) if token.type is not None else []:
                lines.append(f"  {name}: {css};")
        lines.append("}")
        for modifier, attribute in MODIFIERS.items():
            for context, values in sorted(contexts.get(modifier, {}).items()):
                declarations: list[str] = []
                for token_path, value in values.items():
                    token_type: str | None = tokens[token_path].type
                    for name, css in (self.css_values(token_path, token_type, value) or []) if token_type is not None else []:
                        declarations.append(f"  {name}: {css};")
                if declarations:
                    lines += ["", f'[{attribute}="{context}"] {{', *declarations, "}"]
        return "\n".join(lines) + "\n"

    # --- the files that the checker writes

    def generated_design(self) -> tuple[dict[Path, str], list[Path]]:
        """The files of the design that the checker writes, with their text, and the pages it removes, those of interaction contexts that are gone."""
        written: dict[Path, str] = {}
        if self.design_system is not None:
            css: str | None = self.tokens_css(self.design_system.file.parent)
            if css is not None:
                written[self.design_system.file.parent / TOKENS_CSS] = css
            # The viewer, once for all the pages of the channels, which link it
            if self.ui_designs:
                for name, text in self.viewer_files().items():
                    written[self.design_system.file.parent / SPECSHUB_FOLDER / name] = text
        stale: list[Path] = []
        for design in self.ui_designs:
            folder: Path = design.file.parent
            shell: Item | None = self.shell_of(design)
            contexts: list[Item] = self.contexts_of(design)
            for context in contexts:
                written[context.file.parent / f"{context.id}.html"] = self.page(context, design, shell)
            if shell is not None:
                written[folder / NAVIGATION] = self.navigation(design, shell, contexts)
            # A page is stale where none is written: in the folder of the channel, and in `ic/` and its subfolders
            places: list[Path] = [folder, *([folder / IC, *(path for path in (folder / IC).rglob("*") if path.is_dir() and not path.name.startswith("."))] if (folder / IC).is_dir() else [])]
            for place in places:
                stale += [entry for entry in self.entries(place) if entry.suffix == ".html" and entry not in written]
        return written, stale

    def check_generated_design(self) -> None:
        """The pages of the anatomy, the navigation maps, and the viewer that they link (UIDesign-BR-2), and `tokens.css` (DesignSystem-BR-3), are as
        the checker writes them."""
        written, stale = self.generated_design()
        for path, text in written.items():
            if path.is_file() and path.read_text(encoding="utf-8") == text:
                continue
            if path.name == TOKENS_CSS:
                self.error(path, 1, "DesignSystem-BR-3", f"{TOKENS_CSS} is not as the checker writes it from {TOKENS}; run `{FIX_COMMAND}`")
            elif path.parent.name == SPECSHUB_FOLDER:
                self.error(path, 1, "UIDesign-BR-2", f"{SPECSHUB_FOLDER}/{path.name} is not as the checker writes it from the viewer of the skill; run `{FIX_COMMAND}`")
            else:
                self.error(path, 1, "UIDesign-BR-2", f"{path.name} is not as the checker writes it; run `{FIX_COMMAND}`")
        for path in stale:
            self.error(path, 1, "UIDesign-BR-2", f"{path.name} is the page of no interaction context; run `{FIX_COMMAND}`, which removes it")

    def write_design(self) -> int:
        """Write the files of the design that the checker writes, and remove the stale pages; return how many changed. The errors found on the way are
        those that the check reports, and are not kept."""
        reported: int = len(self.errors)
        written, stale = self.generated_design()
        del self.errors[reported:]
        changed: int = 0
        for path, text in written.items():
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8", newline="\n")
                changed += 1
        for path in stale:
            path.unlink()
            changed += 1
        return changed

    def viewer(self) -> tuple[str, str]:
        return (VIEWER / "viewer.css").read_text(encoding="utf-8"), (VIEWER / "viewer.js").read_text(encoding="utf-8")

    def viewer_files(self) -> dict[str, str]:
        """The copies of the viewer that the checker writes into `.specshub/` of the shared design system, each under a line that says so."""
        styles, script = self.viewer()
        return {
            VIEWER_CSS: "/* Written by the checker of the uspecs-specshub skill from its viewer; never edit it by hand */\n" + styles,
            VIEWER_JS: "// Written by the checker of the uspecs-specshub skill from its viewer; never edit it by hand\n" + script,
        }

    def viewer_part(self, folder: Path, name: str) -> str:
        """The styles or the script of the viewer in a page in `folder`: a link to its copy in `.specshub/` of the shared design system, or, with
        no shared design system, its text."""
        if self.design_system is not None:
            href: str = os.path.relpath(self.design_system.file.parent / SPECSHUB_FOLDER / name, folder).replace(os.sep, "/")
            return f'<link rel="stylesheet" href="{href}">' if name == VIEWER_CSS else f'<script src="{href}"></script>'
        styles, script = self.viewer()
        return f"<style>\n{styles.rstrip()}\n</style>" if name == VIEWER_CSS else f"<script>\n{script.rstrip()}\n</script>"

    def ds_links(self, folder: Path, design: Item) -> list[str]:
        """The links of a page of a channel to the shared design system and to the one of its channel, by relative paths: the assets, the tokens,
        and the styles of each, the shared first, then their scripts, so that the scripts of the channel find the shared ones loaded."""
        styles: list[str] = []
        scripts: list[str] = []
        for system in (self.design_system, self.system_of(design)):
            if system is None:
                continue
            root: Path = system.file.parent
            for name in (ASSETS, TOKENS_CSS, STYLES):
                if (root / name).is_file() or (name == TOKENS_CSS and system is self.design_system):
                    styles.append(f'<link rel="stylesheet" href="{os.path.relpath(root / name, folder).replace(os.sep, "/")}">')
            if (root / SCRIPTS).is_file():
                scripts.append(f'<script src="{os.path.relpath(root / SCRIPTS, folder).replace(os.sep, "/")}"></script>')
        return styles + scripts

    def head(self, title: str, folder: Path, profile: str, design: Item | None, theme: str | None = None, layout: str | None = None) -> list[str]:
        """The top of a page: `<html>` with the profile, the theme, and the layout it starts in, and, for the page of an interaction context, the
        links to the design systems of its channel; then the styles of the viewer."""
        attributes: str = f' data-profile="{html.escape(profile)}"' + (f' data-theme="{html.escape(theme)}"' if theme else "") + (f' data-layout="{html.escape(layout)}"' if layout else "")
        links: list[str] = self.ds_links(folder, design) if design is not None else []
        return [
            "<!doctype html>",
            f'<html lang="en"{attributes}>',
            "<head>",
            '<meta charset="utf-8">',
            '<meta name="viewport" content="width=device-width, initial-scale=1">',
            f"<title>{html.escape(title)}</title>",
            "<!-- Written by the checker of the uspecs-specshub skill from the files of the design; never edit it by hand -->",
            *links,
            self.viewer_part(folder, VIEWER_CSS),
            "</head>",
        ]

    def page(self, context: Item, design: Item, shell: Item | None) -> str:
        """The anatomy of an interaction context: its drawing, each part named under the mouse, with what its component is and what it does there."""
        folder: Path = context.file.parent
        components: dict[str, Item] = self.components()
        tips: dict[str, dict[str, str]] = {}
        frame: Item | None = self.labels_of(shell, "component")[0] if shell is not None and self.labels_of(shell, "component") else None
        if frame is not None and (tag := self.tag_of(frame)) is not None:
            tips[tag] = {"name": frame.qid, "is": plain(frame.description), "does": plain(shell.description) if shell is not None else ""}
        for bullet in context.part_bullets:
            part: re.Match[str] | None = PART.fullmatch(bullet.text)
            component: Item | None = self.resolve(f"`{part.group(1)}`") if part is not None else None
            if part is not None and component is not None and (tag := self.tag_of(component)) is not None and tag in components:
                tips[tag] = {"name": component.qid, "is": plain(component.description), "does": plain(part.group(2))}
        steps: list[Item] = [step for step in self.labels_of(context, "supports") if step.kind == "ActionStep"]
        leads: list[Item] = [target for target in self.labels_of(context, "leads_to") if target.kind == "InteractionContext"]
        themes: list[str] = self.names_of(shell, "themes") if shell is not None else []
        layouts: list[str] = self.names_of(shell, "layouts") if shell is not None else []
        drawings: list[Drawing] = self.drawings_of(context)
        names: list[str] = [drawing.name for drawing in drawings if drawing.name is not None]
        data: str = json.dumps({"parts": tips, "themes": themes, "layouts": layouts, **({"drawings": names} if names else {})}, ensure_ascii=False, indent=1).replace("</", "<\\/")
        # The drawing, or each named one in an element of its own, the first shown, the others hidden until the viewer shows them
        stage: list[str] = [drawings[0].html or ""] if drawings and not names else [
            part for index, drawing in enumerate(drawings)
            for part in (f'<div class="anatomy-drawing" data-drawing="{html.escape(drawing.name or "")}"{" hidden" if index else ""}>', drawing.html or "", "</div>")
        ]
        title: str = context.id + (f": {context.name}" if context.name else "")
        lines: list[str] = self.head(f"{design.id} · {title}", folder, design.id, design, themes[0] if themes else None, layouts[0] if layouts else None)
        navigation: str = os.path.relpath(design.file.parent / NAVIGATION, folder).replace(os.sep, "/")
        lines += [
            "<body>",
            '<header class="anatomy-head">',
            f'<p class="anatomy-crumbs"><a href="{html.escape(navigation)}">{html.escape(design.id)}</a> · interaction context</p>',
            '<div class="anatomy-switches" id="anatomy-switches"></div>',
            f"<h1>{html.escape(title)}</h1>",
            f"<p>{html.escape(plain(context.description))}</p>",
        ]
        if steps:
            lines.append('<p class="anatomy-meta">Supports: ' + "; ".join(f"<b>{html.escape(step.qid)}</b> {html.escape(plain(step.name or ''))}" for step in steps) + "</p>")
        if leads:
            lines.append('<p class="anatomy-meta">Leads to: ' + ", ".join(f'<a href="{self.page_link(target, folder)}">{html.escape(target.id)}</a>' for target in leads) + "</p>")
        lines += [
            "</header>",
            '<main class="anatomy-stage" id="anatomy-stage">',
            *stage,
            "</main>",
            '<h2 class="anatomy-sub">Parts</h2>',
            '<ul class="anatomy-parts" id="anatomy-parts"></ul>',
            '<div class="anatomy-outline" id="anatomy-outline"></div>',
            '<div class="anatomy-tip" id="anatomy-tip" role="tooltip"></div>',
            f"<script>\nconst ANATOMY = {data};\n</script>",
            self.viewer_part(folder, VIEWER_JS),
            "</body>",
            "</html>",
        ]
        return "\n".join(lines) + "\n"

    def page_link(self, context: Item, folder: Path) -> str:
        """The link from a page in `folder` to the page of an interaction context, next to its file."""
        return html.escape(os.path.relpath(context.file.parent / f"{context.id}.html", folder).replace(os.sep, "/"))

    def navigation(self, design: Item, shell: Item, contexts: list[Item]) -> str:
        """The navigation map of a channel: where it starts, and where each of its interaction contexts leads."""
        folder: Path = shell.file.parent
        lines: list[str] = self.head(f"{design.id} · navigation map", folder, design.id, None)
        lines += [
            "<body>",
            '<header class="anatomy-head">',
            f'<p class="anatomy-crumbs">{html.escape(design.id)} · navigation map</p>',
            f"<h1>{html.escape(design.id)}</h1>",
            f"<p>{html.escape(plain(shell.description))}</p>",
            "</header>",
            '<h2 class="anatomy-sub">Starts at</h2>',
            '<ul class="anatomy-map">',
        ]
        start: Field | None = shell.fields.get("start")
        if start is None:
            lines.append("<li>Not designed yet: the description of the shell above says where the channel starts</li>")
        for child in start.bullet.children if start is not None else []:
            entry: re.Match[str] | None = START.fullmatch(child.text)
            target: Item | None = self.resolve(f"`{entry.group(1)}`") if entry is not None else None
            if entry is not None and target is not None and target.kind == "InteractionContext":
                when: str = f", when {html.escape(plain(entry.group(2)))}" if entry.group(2) else ""
                lines.append(f'<li><a href="{self.page_link(target, folder)}">{html.escape(target.id)}</a>{when}</li>')
        lines += ["</ul>", '<h2 class="anatomy-sub">Interaction contexts</h2>', '<ul class="anatomy-map">']
        for context in sorted(contexts, key=lambda item: item.id):
            leads: list[Item] = [target for target in self.labels_of(context, "leads_to") if target.kind == "InteractionContext"]
            to: str = (" → " + ", ".join(f'<a href="{self.page_link(target, folder)}">{html.escape(target.id)}</a>' for target in leads)) if leads else ""
            lines.append(f'<li><a href="{self.page_link(context, folder)}">{html.escape(context.id)}</a>: {html.escape(plain(context.description))}{to}</li>')
        lines += ["</ul>", "</body>", "</html>"]
        return "\n".join(lines) + "\n"
