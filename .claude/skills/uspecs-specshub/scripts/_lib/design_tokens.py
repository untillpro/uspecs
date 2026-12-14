"""The tokens of the design system of a specification: read from the Design Tokens Format, checked, and written as `tokens.css`."""

from __future__ import annotations

import json
import re
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from .checks import Checker
from .format import LAYOUTS, THEMES, TOKENS
from .items import Item, field_value
from .model import MODEL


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


@dataclass
class Token:
    """A token of the set `base`: its type, its value, and what it is for."""

    type: str | None
    value: object
    description: str | None


# The size of the screen of a layout, `<width>x<height>` in CSS pixels, each above zero
SIZE: re.Pattern[str] = re.compile(r"([0-9]+)x([0-9]+)")


def layout_size(text: str) -> tuple[int, int] | None:
    """The width and the height of a size of a layout, `390x844`; None when it is not one, or either is zero."""
    match: re.Match[str] | None = SIZE.fullmatch(text)
    if match is None or int(match.group(1)) == 0 or int(match.group(2)) == 0:
        return None
    return int(match.group(1)), int(match.group(2))


class Tokens(Checker):
    """The tokens of the design system: read, checked, and written as CSS."""

    def drawn_by(self, system: Item) -> list[Item]:
        """The channel designs that draw with a design system, those that name it."""
        return [design for design in self.channel_designs if self.system_of_design.get(design) is system]

    def expected_contexts(self, system: Item) -> dict[str, list[str]]:
        """The modifiers that the tokens of a design system have, with their contexts: a profile per UI channel design that draws with it, and the
        themes and the layouts that it names, each modifier only when it names one of it."""
        expected: dict[str, list[str]] = {PROFILE: sorted(design.id for design in self.drawn_by(system) if MODEL.is_a(design.kind, "UIChannelDesign"))}
        for modifier, key in ((THEME, THEMES), (LAYOUT, LAYOUTS)):
            names: list[str] = sorted(set(self.names_of(system, key)))
            if names:
                expected[modifier] = names
        return expected

    def names_of(self, system: Item, key: str) -> list[str]:
        """The themes or the layouts that a design system names, in its order, a layout by its name alone, without its size."""
        return [entry.split()[0] for entry in self.entries_of(system, key)]

    def entries_of(self, system: Item, key: str) -> list[str]:
        """What `themes` or `layouts` of a design system lists, each entry as written, separated by commas, e.g. `phone 390x844`."""
        return [entry.strip() for entry in (field_value(system, key) or "").split(",") if entry.strip()]

    def sizes_of(self, system: Item) -> dict[str, tuple[int, int]]:
        """The size of the screen of each layout of a design system that gives one, after its name, `<width>x<height>` in CSS pixels, e.g.
        `phone 390x844`; a malformed size is none, which the check of the names reports (UIDesignSystem-BR-2)."""
        sizes: dict[str, tuple[int, int]] = {}
        for entry in self.entries_of(system, LAYOUTS):
            words: list[str] = entry.split()
            if len(words) == 2 and (size := layout_size(words[1])) is not None:
                sizes[words[0]] = size
        return sizes

    def own_names(self, design: Item, key: str) -> list[str]:
        """The themes or the layouts that a UI channel design names, `themes` or `layouts`, in its order, as written."""
        return [entry.strip() for entry in (field_value(design, key) or "").split(",") if entry.strip()]

    def channel_names(self, design: Item, system: Item | None, key: str) -> list[str]:
        """The themes or the layouts that the drawings of a UI channel design offer, of those of the design system it draws with: those it names,
        in its order, each by its first word, as uspecsui reads them, or, with none of them, all of them (UIChannelDesign-BR-2, which reports the
        rest); the first is the one they open in."""
        names: list[str] = self.names_of(system, key) if system is not None else []
        kept: list[str] = list(dict.fromkeys(name for entry in self.own_names(design, key) if (name := entry.split()[0]) in names))
        return kept or names

    def read_tokens(self, system: Item) -> tuple[dict[tuple[str, ...], Token], dict[str, dict[str, dict[tuple[str, ...], object]]]] | None:
        """The tokens of the set `base`, and the values of each context of each modifier, from `tokens.resolver.json` of a design system, with the
        errors of its form (Token-BR-1, Token-BR-2, Token-BR-3); None when there is no file, or it is no JSON."""
        path: Path = system.file.parent / TOKENS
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
        expected: dict[str, list[str]] = self.expected_contexts(system)
        # A design system of the Library serves the channels of several products: it holds a profile for each, and this product needs only its own
        shared: bool = system.file.parent in self.library_systems
        present: dict[str, object] = {name: value for name, value in (as_dict(root.get("modifiers")) or {}).items() if name == PROFILE} if shared else {}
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
        for name in sorted(set(modifiers) - set(expected)):
            if shared and name == PROFILE:
                continue
            why: str = f"which `{system.id}` does not name in `- {THEMES if name == THEME else LAYOUTS}:`" if name in (THEME, LAYOUT) else f"the modifiers are {', '.join(f'`{modifier}`' for modifier in MODIFIERS)}"
            self.error(path, 1, "Token-BR-1", f"the modifier `{name}` is not of the tokens: {why}")
        values: dict[str, dict[str, dict[tuple[str, ...], object]]] = {}
        # A design system of the Library is written whole, every profile of its tokens, so that each product that takes it writes the same tokens.css
        walked: dict[str, list[str]] = {**({PROFILE: []} if PROFILE in modifiers else {}), **expected} if shared else expected
        for modifier, names in walked.items():
            contexts: dict[str, object] = as_dict((as_dict(modifiers.get(modifier)) or {}).get("contexts")) or {}
            what: str = "channel that draws with it" if modifier == PROFILE else f"{modifier} that `{system.id}` names"
            if shared and modifier == PROFILE and set(names) - set(contexts):
                self.error(path, 1, "Token-BR-1", f"the modifier `{modifier}` of this design system of the Library has a context per {what}, of each product that takes it; it has none for {', '.join(sorted(set(names) - set(contexts)))}")
            elif not (shared and modifier == PROFILE) and sorted(contexts) != names:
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

    def tokens_css(self, system: Item) -> str | None:
        """`tokens.css`, written from `tokens.resolver.json`: the tokens of the base in `:root`, then the values of each context of each modifier, in the
        order that resolves them, under the attribute that a page sets, e.g. `[data-theme="dark"]`; as the selectors weigh the same, a later one wins."""
        read = self.read_tokens(system)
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
