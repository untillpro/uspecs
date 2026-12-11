"""The checks of the parts of a design system, the sources of its bundles: `<Name>.css` and `<Name>.js` of each component, beside its file in
`components/`, and `_shared.css` and `_shared.js`, what the components share (DesignSystem-BR-1, DesignSystem-BR-2, DesignSystem-BR-6)."""

from __future__ import annotations

import re
from pathlib import Path

from .design_pages import Pages
from .format import SCRIPTS, SHARED_PART
from .items import Item


# A colour or a size of its own in a declaration of a style, once the `var(…)` in it are taken out
RAW_COLOR: re.Pattern[str] = re.compile(r"#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(")
RAW_SIZE: re.Pattern[str] = re.compile(r"(?<![\w.-])(?!0(?:\.0+)?(?:[a-z]|$))\d*\.?\d+(?:px|rem|em|pt|vh|vw|vmin|vmax|ch|ex|cm|mm|in)\b")
VAR: re.Pattern[str] = re.compile(r"var\((?:[^()]|\([^()]*\))*\)")
RULE: re.Pattern[str] = re.compile(r"([^{};]+)\{([^{}]*)\}")
DEFINE: re.Pattern[str] = re.compile(r"customElements\.define\(\s*['\"]([^'\"]+)['\"]")
MODULE: re.Pattern[str] = re.compile(r"^\s*(?:import|export)\b", re.M)
# The tag of a component at the start of a selector, after the attributes that a page sets on <html>, if any, e.g. `[data-layout="phone"] pos-shell`
HEAD: re.Pattern[str] = re.compile(r'\s*(?:\[data-(?:profile|theme|layout)="[^"]*"\]\s+)*([a-z][a-z0-9]*(?:-[a-z0-9]+)+)')


def line_at(text: str, index: int) -> int:
    return text.count("\n", 0, index) + 1


class Parts(Pages):
    """The checks of the parts of the design systems."""

    def component_of_part(self, system: Item, part: Path) -> Item | None:
        """The component whose file is beside a part and named as it; None for a shared part."""
        return next((item for item in self.items if item.kind == "DesignComponent" and item.container is system and item.file.with_suffix(part.suffix) == part), None)

    def part_scripts(self, system: Item) -> dict[str, str]:
        """The text of the script part of each component of a design system, by its tag."""
        scripts: dict[str, str] = {}
        for part in self.parts_of(system):
            component: Item | None = self.component_of_part(system, part) if part.suffix == ".js" else None
            if component is not None and (tag := self.tag_of(component)) is not None:
                scripts[tag] = part.read_text(encoding="utf-8")
        return scripts

    def check_ds_parts(self, system: Item, own: dict[str, Item]) -> None:
        """Each part of a design system: a style part selects its own component, and `_shared.css` the components of the design system
        (DesignSystem-BR-1); a script part defines the custom element of its component, `_shared.js` none, and each component has one
        (DesignSystem-BR-2); what the components share is there only while the design system has components (DesignSystem-BR-6)."""
        parts: list[Path] = self.parts_of(system)
        if not self.has_bundles(system):
            for part in parts:
                self.error(part, 0, "DesignSystem-BR-6", f"`{part.name}` is what the components of this design system share, and it has none; remove it")
            return
        for part in parts:
            component: Item | None = self.component_of_part(system, part)
            tag: str | None = self.tag_of(component)
            if component is not None and tag is None:
                continue
            if part.suffix == ".css":
                self.check_style_part(part, own, tag, component)
            else:
                self.check_script_part(part, own, tag, component)
        scripted: set[Path] = {part for part in parts if part.suffix == ".js"}
        for tag, item in own.items():
            if item.file.with_suffix(".js") not in scripted:
                self.error(item.file, item.line, "DesignSystem-BR-2", f"{item.qid} has no `{item.file.stem}.js` beside its file, the part that defines its custom element, `customElements.define('{tag}', …)`")

    def check_style_part(self, path: Path, own: dict[str, Item], tag: str | None, component: Item | None) -> None:
        """A style part selects its own component by its tag, `_shared.css` any component of its design system, with values from the tokens only
        (DesignSystem-BR-1)."""
        text: str = re.sub(r"/\*.*?\*/", lambda match: re.sub(r"[^\n]", " ", match.group(0)), path.read_text(encoding="utf-8"), flags=re.S)
        for rule in RULE.finditer(text):
            line: int = line_at(text, rule.start(1) + len(rule.group(1)) - len(rule.group(1).lstrip()))
            for selector in rule.group(1).split(","):
                head: re.Match[str] | None = HEAD.match(selector)
                if component is not None and (head is None or head.group(1) != tag):
                    self.error(path, line, "DesignSystem-BR-1", f"`{selector.strip()}` does not start with `{tag}`, the tag of {component.qid}, whose part this is; what several components share goes in `{SHARED_PART}.css`")
                elif component is None and (head is None or head.group(1) not in own):
                    self.error(path, line, "DesignSystem-BR-1", f"`{selector.strip()}` does not start with the tag of a component of this design system")
            for declaration in rule.group(2).split(";"):
                value: str = VAR.sub("", declaration.partition(":")[2])
                if RAW_COLOR.search(value) or RAW_SIZE.search(value):
                    at: int = line_at(text, rule.start(2) + rule.group(2).find(declaration))
                    self.error(path, at, "DesignSystem-BR-1", f"`{declaration.strip()}` has a colour or a size of its own; take it from a token, `var(--…)`")

    def check_script_part(self, path: Path, own: dict[str, Item], tag: str | None, component: Item | None) -> None:
        """A script part defines the custom element of its component, once, and no other, `_shared.js` none; a part is a piece of the one function
        of `components.js`, with no `import` or `export`, so that a page opened from a file loads it (DesignSystem-BR-2)."""
        text: str = path.read_text(encoding="utf-8")
        defines: list[re.Match[str]] = list(DEFINE.finditer(text))
        for match in defines:
            defined: str = match.group(1)
            other: Item | None = own.get(defined)
            whose: str = f"the tag of {other.qid}, which its own part `{other.file.stem}.js` defines" if other is not None else "the tag of no DesignComponent of this design system"
            if component is None:
                self.error(path, line_at(text, match.start()), "DesignSystem-BR-2", f"`{SHARED_PART}.js` defines no custom element; <{defined}> is {whose}")
            elif defined != tag:
                self.error(path, line_at(text, match.start()), "DesignSystem-BR-2", f"the part of {component.qid} defines <{tag}> alone; <{defined}> is {whose}")
        if component is not None:
            count: int = sum(1 for match in defines if match.group(1) == tag)
            if count != 1:
                where: int = next((line_at(text, match.start()) for match in defines if match.group(1) == tag), 1)
                self.error(path, where, "DesignSystem-BR-2", f"the part of {component.qid} defines its custom element once, `customElements.define('{tag}', …)`; it does {count} times")
        if (module := MODULE.search(text)) is not None:
            self.error(path, line_at(text, module.start()), "DesignSystem-BR-2", f"a part is a piece of the one function of `{SCRIPTS}`, a classic script, with no `import` or `export`, so that a page opened from a file loads it")
