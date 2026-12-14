"""The items of the design of a specification, and the files that the checker writes for it: `tokens.css` and the bundles of the design systems,
and the anatomy of each interaction context with the navigation map of each channel."""

from __future__ import annotations

import html
import json
import os
import re
from pathlib import Path

from .design_tokens import Tokens
from .format import (
    FIX_COMMAND, ASSETS, COMPONENT_KINDS, COMPONENTS, FRAME, IC, IC_KINDS, ICON_PROPERTY, LAYOUTS, NAVIGATION, PART, SCRIPTS, SHARED_PART, START,
    START_FIELD, STYLES, TAG, THEMES, TOKENS, TOKENS_CSS, SPECSHUB_FOLDER, VIEWER_CSS, VIEWER_JS,
)
from .items import Drawing, Field, Item, field_value
from .md import LABEL, natural
from .model import MODEL, SKILL_DIR

# The viewer that the checker writes into each page of the anatomy, a script and its styles
VIEWER: Path = SKILL_DIR / "scripts" / "anatomy"


def plain(text: str) -> str:
    """A text of the specification with its links as their labels, as a page shows it."""
    return re.sub(r"\[`?([^`\]]+)`?\]", r"\1", text)


class Pages(Tokens):
    """The items of the design, and the files that the checker writes for it."""

    # --- the items of the design

    def channel_of(self, item: Item) -> Item | None:
        """The container of a DesignItem in a channel: the design of its channel."""
        return item.container if item.container is not None and item.container in self.channel_designs else None

    def contexts_of(self, design: Item) -> list[Item]:
        return [item for item in self.items if item.kind in IC_KINDS and item.container is design]

    def components(self) -> dict[str, Item]:
        """The components of all the design systems and their extensions, by their tags."""
        found: dict[str, Item] = {}
        for item in self.of_kind(*COMPONENT_KINDS):
            if (tag := TAG.fullmatch(field_value(item, "tag") or "")) is not None:
                found.setdefault(tag.group(1), item)
        return found

    def systems(self) -> list[Item]:
        """The design systems, then the extension of each channel that has one."""
        return [*self.design_systems, *self.extensions]

    def extension_of(self, design: Item) -> Item | None:
        """The extension of the design system of a channel, `<Channel>/ds/`, if it has one."""
        return next((extension for extension in self.extensions if extension.container is design), None)

    def extended(self, system: Item | None) -> Item | None:
        """The design system that an extension extends, the one that its channel names; None for a design system."""
        return self.system_of_design.get(system.container) if system is not None and system.container is not None else None

    def components_of(self, system: Item | None) -> dict[str, Item]:
        """The components of one design system, or of one extension, by their tags."""
        return {tag: item for tag, item in self.components().items() if system is not None and item.container is system}

    def drawable(self, design: Item) -> dict[str, Item]:
        """The components that the drawings of a channel use: those of the design system it names, and those of its extension."""
        return {**self.components_of(self.system_of_design.get(design)), **self.components_of(self.extension_of(design))}

    def is_ui(self, design: Item) -> bool:
        """Whether a channel design is of a UI, which has a frame, themes and layouts, and pages of its anatomy."""
        return MODEL.is_a(design.kind, "UIChannelDesign")

    def frame_field(self, design: Item) -> tuple[Item, Field] | None:
        """Where the frame of a channel is named: in its extension, or else in the design system it names."""
        for system in (self.extension_of(design), self.system_of_design.get(design)):
            if system is not None and (value := system.fields.get(FRAME)) is not None:
                return system, value
        return None

    def frame_of(self, design: Item) -> Item | None:
        """The component that frames each interaction context of a channel, if it has one."""
        named: tuple[Item, Field] | None = self.frame_field(design)
        return self.labels_of(named[0], FRAME)[0] if named is not None and self.labels_of(named[0], FRAME) else None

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

    def parts_of(self, system: Item) -> list[Path]:
        """The parts of a design system in the order of its bundles: what the components share, `_shared`, first, then the part of each component
        by its name, the ID of the component, as the index of `components/` lists them."""
        return sorted(self.ds_parts.get(system.file.parent, []), key=lambda path: (path.stem != SHARED_PART, natural(path.stem), path.suffix))

    def has_bundles(self, system: Item) -> bool:
        """Whether a design system has bundles: when it has components."""
        return any(item.kind in COMPONENT_KINDS and item.container is system for item in self.items)

    def bundles(self, system: Item) -> dict[Path, str]:
        """`components.css` and `components.js` of a design system, as the checker writes them from its parts: the styles one after the other, and
        the scripts in one function, so that the parts share what `_shared.js` declares with no globals; none with no components."""
        if not self.has_bundles(system):
            return {}
        folder: Path = system.file.parent
        parts: list[Path] = self.parts_of(system)
        texts: dict[str, list[str]] = {".css": [], ".js": []}
        for path in parts:
            name: str = path.relative_to(folder).as_posix()
            body: str = path.read_text(encoding="utf-8").strip("\n")
            texts[path.suffix].append((f"/* --- {name} */\n" if path.suffix == ".css" else f"// --- {name}\n") + body + "\n")
        said: str = f"Written by `{FIX_COMMAND}` from the parts in `{COMPONENTS}/`, `{SHARED_PART}` first, then each component by its name; edit the parts, never this file"
        return {
            folder / STYLES: f"/* {said} */\n" + "".join("\n" + text for text in texts[".css"]),
            folder / SCRIPTS: f"// {said}\n(function () {{\n" + "\n".join(texts[".js"]) + "})();\n",
        }

    def hand_written(self, system: Item) -> list[Path]:
        """The bundles of a design system with components that the checker did not write, with no header of its own, e.g. those of a design system
        of 0.20 not split yet, or split in part; kept as they are, parts or none, and reported, until the author removes them, as writing them
        would lose what no part holds yet (HTMLDesignSystem-BR-5)."""
        if not self.has_bundles(system):
            return []
        folder: Path = system.file.parent
        kept: list[Path] = []
        for path, header in ((folder / STYLES, "/* Written by "), (folder / SCRIPTS, "// Written by ")):
            if path.is_file() and not path.read_text(encoding="utf-8").startswith(header):
                kept.append(path)
        return kept

    def icons_of(self, system: Item | None) -> dict[str, str]:
        """The names of the glyphs that `assets.css` of a design system defines, `--icon-<name>`, each with its value."""
        path: Path | None = system.file.parent / ASSETS if system is not None else None
        if path is None or not path.is_file():
            return {}
        text: str = re.sub(r"/\*.*?\*/", "", path.read_text(encoding="utf-8"), flags=re.S)
        return {match.group(1): match.group(2).strip() for match in ICON_PROPERTY.finditer(text)}

    # --- the files that the checker writes

    def drawn_systems(self) -> list[Item]:
        """The design systems that a UI channel draws with, whose `.specshub/` holds the viewer that the pages of their channels link."""
        return [system for system in self.design_systems if any(self.is_ui(design) for design in self.drawn_by(system))]

    def generated_design(self) -> tuple[dict[Path, str], list[Path]]:
        """The files of the design that the checker writes, with their text, and the pages it removes, those of interaction contexts that are gone."""
        written: dict[Path, str] = {}
        for system in self.design_systems:
            css: str | None = self.tokens_css(system)
            if css is not None:
                written[system.file.parent / TOKENS_CSS] = css
        # The viewer, once per design system that a UI channel draws with, for all the pages of its channels, which link it
        for system in self.drawn_systems():
            for name, text in self.viewer_files().items():
                written[system.file.parent / SPECSHUB_FOLDER / name] = text
        stale: list[Path] = []
        # The bundles of each design system and extension, written from its parts; those of one with no components are stale; a bundle written by
        # hand, with no header of the checker, is kept, as writing it would lose what no part holds yet
        for system in self.systems():
            bundles: dict[Path, str] = {path: text for path, text in self.bundles(system).items() if path not in self.hand_written(system)}
            written.update(bundles)
            stale += [path for path in (system.file.parent / STYLES, system.file.parent / SCRIPTS) if not self.has_bundles(system) and path.is_file()]
        for design in self.channel_designs:
            folder: Path = design.file.parent
            contexts: list[Item] = self.contexts_of(design)
            if self.is_ui(design):
                for context in contexts:
                    written[context.file.parent / f"{context.id}.html"] = self.page(context, design)
                written[folder / NAVIGATION] = self.navigation(design, contexts)
            # A page is stale where none is written: in the folder of the channel, and in `ic/` and its subfolders
            places: list[Path] = [folder, *([folder / IC, *(path for path in (folder / IC).rglob("*") if path.is_dir() and not path.name.startswith("."))] if (folder / IC).is_dir() else [])]
            for place in places:
                stale += [entry for entry in self.entries(place) if entry.suffix == ".html" and entry not in written]
        return written, stale

    def check_generated_design(self) -> None:
        """The pages of the anatomy, the navigation maps, and the viewer that they link (UIChannelDesign-BR-1), and `tokens.css` (HTMLDesignSystem-BR-3),
        are as the checker writes them."""
        written, stale = self.generated_design()
        for path, text in written.items():
            if path.is_file() and path.read_text(encoding="utf-8") == text:
                continue
            if path.name == TOKENS_CSS:
                self.error(path, 1, "HTMLDesignSystem-BR-3", f"{TOKENS_CSS} is not as the checker writes it from {TOKENS}; run `{FIX_COMMAND}`")
            elif path.name in (STYLES, SCRIPTS) and any(path.parent == system.file.parent for system in self.systems()):
                self.error(path, 1, "HTMLDesignSystem-BR-5", f"{path.name} is not as the checker writes it from the parts in `{COMPONENTS}/`; edit the parts, then run `{FIX_COMMAND}`")
            elif path.parent.name == SPECSHUB_FOLDER:
                self.error(path, 1, "UIChannelDesign-BR-1", f"{SPECSHUB_FOLDER}/{path.name} is not as the checker writes it from the viewer of the skill; run `{FIX_COMMAND}`")
            else:
                self.error(path, 1, "UIChannelDesign-BR-1", f"{path.name} is not as the checker writes it; run `{FIX_COMMAND}`")
        for system in self.systems():
            for path in self.hand_written(system):
                self.error(path, 1, "HTMLDesignSystem-BR-5", f"{path.name} is written by hand, so `{FIX_COMMAND}` keeps it as it is; split it into the parts of the components, `<Name>{path.suffix}` beside the file of each and `{SHARED_PART}{path.suffix}`, then remove it, and run `{FIX_COMMAND}`, which writes it from the parts")
        for path in stale:
            if path.suffix == ".html":
                self.error(path, 1, "UIChannelDesign-BR-1", f"{path.name} is the page of no interaction context; run `{FIX_COMMAND}`, which removes it")
            else:
                self.error(path, 1, "HTMLDesignSystem-BR-5", f"{path.name} is the bundle of a design system with no components; run `{FIX_COMMAND}`, which removes it")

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
        """The copies of the viewer that the checker writes into `.specshub/` of a design system, each under a line that says so."""
        styles, script = self.viewer()
        return {
            VIEWER_CSS: "/* Written by the checker of the uspecs-specshub skill from its viewer; never edit it by hand */\n" + styles,
            VIEWER_JS: "// Written by the checker of the uspecs-specshub skill from its viewer; never edit it by hand\n" + script,
        }

    def viewer_part(self, folder: Path, name: str, design: Item) -> str:
        """The styles or the script of the viewer in a page in `folder`: a link to its copy in `.specshub/` of the design system of the channel, or,
        with none, its text."""
        system: Item | None = self.system_of_design.get(design)
        if system is not None:
            href: str = os.path.relpath(system.file.parent / SPECSHUB_FOLDER / name, folder).replace(os.sep, "/")
            return f'<link rel="stylesheet" href="{href}">' if name == VIEWER_CSS else f'<script src="{href}"></script>'
        styles, script = self.viewer()
        return f"<style>\n{styles.rstrip()}\n</style>" if name == VIEWER_CSS else f"<script>\n{script.rstrip()}\n</script>"

    def ds_links(self, folder: Path, design: Item) -> list[str]:
        """The links of a page of a channel to the design system it names and to its extension, by relative paths: the assets, the tokens, and the
        styles of each, the design system first, then their scripts, so that the scripts of the extension find those it extends loaded."""
        styles: list[str] = []
        scripts: list[str] = []
        named: Item | None = self.system_of_design.get(design)
        for system in (named, self.extension_of(design)):
            if system is None:
                continue
            root: Path = system.file.parent
            # The bundles, which the checker writes with the pages, are linked when the design system has them, before they are written
            for name in (ASSETS, TOKENS_CSS, STYLES):
                if (root / name).is_file() if name == ASSETS else ((root / TOKENS).is_file() and system is named if name == TOKENS_CSS else self.has_bundles(system)):
                    styles.append(f'<link rel="stylesheet" href="{os.path.relpath(root / name, folder).replace(os.sep, "/")}">')
            if self.has_bundles(system):
                scripts.append(f'<script src="{os.path.relpath(root / SCRIPTS, folder).replace(os.sep, "/")}"></script>')
        return styles + scripts

    def head(self, title: str, folder: Path, design: Item, links: bool, theme: str | None = None, layout: str | None = None) -> list[str]:
        """The top of a page: `<html>` with the profile, the theme, and the layout it starts in, and, for the page of an interaction context, the
        links to the design system of its channel and to its extension; then the styles of the viewer."""
        attributes: str = f' data-profile="{html.escape(design.id)}"' + (f' data-theme="{html.escape(theme)}"' if theme else "") + (f' data-layout="{html.escape(layout)}"' if layout else "")
        return [
            "<!doctype html>",
            f'<html lang="en"{attributes}>',
            "<head>",
            '<meta charset="utf-8">',
            '<meta name="viewport" content="width=device-width, initial-scale=1">',
            f"<title>{html.escape(title)}</title>",
            "<!-- Written by the checker of the uspecs-specshub skill from the files of the design; never edit it by hand -->",
            *(self.ds_links(folder, design) if links else []),
            self.viewer_part(folder, VIEWER_CSS, design),
            "</head>",
        ]

    def page(self, context: Item, design: Item) -> str:
        """The anatomy of an interaction context: its drawing, each part named under the mouse, with what its component is and what it does there."""
        folder: Path = context.file.parent
        components: dict[str, Item] = self.components()
        tips: dict[str, dict[str, str]] = {}
        frame: Item | None = self.frame_of(design)
        if frame is not None and (tag := self.tag_of(frame)) is not None:
            tips[tag] = {"name": frame.qid, "is": plain(frame.description), "does": plain(design.description)}
        for bullet in context.part_bullets:
            part: re.Match[str] | None = PART.fullmatch(bullet.text)
            component: Item | None = self.resolve(f"`{part.group(1)}`") if part is not None else None
            if part is not None and component is not None and (tag := self.tag_of(component)) is not None and tag in components:
                tips[tag] = {"name": component.qid, "is": plain(component.description), "does": plain(part.group(2))}
        steps: list[Item] = [step for step in self.labels_of(context, "supports") if step.kind == "ActionStep"]
        leads: list[Item] = [target for target in self.labels_of(context, "leads_to") if target.kind in IC_KINDS]
        system: Item | None = self.system_of_design.get(design)
        themes: list[str] = self.channel_names(design, system, THEMES)
        layouts: list[str] = self.channel_names(design, system, LAYOUTS)
        opens: str | None = layouts[0] if layouts else None
        sizes: dict[str, tuple[int, int]] = {name: size for name, size in self.sizes_of(system).items() if name in layouts} if system is not None else {}
        drawings: list[Drawing] = self.drawings_of(context)
        names: list[str] = [drawing.name for drawing in drawings if drawing.name is not None]
        data: str = json.dumps(
            {"parts": tips, "themes": themes, "layouts": layouts, **({"sizes": {name: list(size) for name, size in sizes.items()}} if sizes else {}), **({"drawings": names} if names else {})},
            ensure_ascii=False, indent=1,
        ).replace("</", "<\\/")
        # The drawing, or each named one in an element of its own, the first shown, the others hidden until the viewer shows them
        stage: list[str] = [drawings[0].html or ""] if drawings and not names else [
            part for index, drawing in enumerate(drawings)
            for part in (f'<div class="anatomy-drawing" data-drawing="{html.escape(drawing.name or "")}"{" hidden" if index else ""}>', drawing.html or "", "</div>")
        ]
        # A design system that gives the size of the screen of a layout: the drawing inside the outline of a device, at the size of the layout it
        # opens in, which the viewer changes with the layout; a layout with no size draws it as if there were no outline
        if sizes:
            first: tuple[int, int] | None = sizes.get(opens) if opens is not None else None
            device: str = f'<div class="anatomy-device"{"" if first is not None else " data-off"}>'
            screen: str = f'<div class="anatomy-screen" style="width:{first[0]}px;height:{first[1]}px">' if first is not None else '<div class="anatomy-screen">'
            stage = [device, screen, *stage, "</div>", "</div>"]
        title: str = context.id + (f": {context.name}" if context.name else "")
        lines: list[str] = self.head(f"{design.id} · {title}", folder, design, True, themes[0] if themes else None, opens)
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
            self.viewer_part(folder, VIEWER_JS, design),
            "</body>",
            "</html>",
        ]
        return "\n".join(lines) + "\n"

    def page_link(self, context: Item, folder: Path) -> str:
        """The link from a page in `folder` to the page of an interaction context, next to its file."""
        return html.escape(os.path.relpath(context.file.parent / f"{context.id}.html", folder).replace(os.sep, "/"))

    def navigation(self, design: Item, contexts: list[Item]) -> str:
        """The navigation map of a channel: where it starts, and where each of its interaction contexts leads."""
        folder: Path = design.file.parent
        lines: list[str] = self.head(f"{design.id} · navigation map", folder, design, False)
        lines += [
            "<body>",
            '<header class="anatomy-head">',
            f'<p class="anatomy-crumbs">{html.escape(design.id)} · navigation map</p>',
            f"<h1>{html.escape(design.id)}</h1>",
            f"<p>{html.escape(plain(design.description))}</p>",
            "</header>",
            '<h2 class="anatomy-sub">Starts at</h2>',
            '<ul class="anatomy-map">',
        ]
        start: Field | None = design.fields.get(START_FIELD)
        if start is None:
            lines.append("<li>Not designed yet: the description of the channel above says where it starts</li>")
        for child in start.bullet.children if start is not None else []:
            entry: re.Match[str] | None = START.fullmatch(child.text)
            target: Item | None = self.resolve(f"`{entry.group(1)}`") if entry is not None else None
            if entry is not None and target is not None and target.kind in IC_KINDS:
                when: str = f", when {html.escape(plain(entry.group(2)))}" if entry.group(2) else ""
                lines.append(f'<li><a href="{self.page_link(target, folder)}">{html.escape(target.id)}</a>{when}</li>')
        lines += ["</ul>", '<h2 class="anatomy-sub">Interaction contexts</h2>', '<ul class="anatomy-map">']
        for context in sorted(contexts, key=lambda item: item.id):
            leads: list[Item] = [target for target in self.labels_of(context, "leads_to") if target.kind in IC_KINDS]
            to: str = (" → " + ", ".join(f'<a href="{self.page_link(target, folder)}">{html.escape(target.id)}</a>' for target in leads)) if leads else ""
            lines.append(f'<li><a href="{self.page_link(context, folder)}">{html.escape(context.id)}</a>: {html.escape(plain(context.description))}{to}</li>')
        lines += ["</ul>", "</body>", "</html>"]
        return "\n".join(lines) + "\n"
