"""The loading of the design of a specification: the design of each channel, its interaction contexts, and the design systems."""

from __future__ import annotations

import re
from functools import partial
from pathlib import Path

from .format import (
    index_name, index_missing, CHANNEL_DS_FILES, CHANNELS, COMPONENTS, CONTENTS, DESIGN_FOLDER, DS, DS_FILES, IC, NAVIGATION, PART_SUFFIXES, SHARED_PART, SHELL,
)
from .items import Item
from .load_items import ItemLoader
from .md import Doc


# The design system of the Library that the product names, in the body of `design/_index.md`
DESIGN_DS: re.Pattern[str] = re.compile(r"- ds: ([a-z0-9][a-z0-9-]*)\s*")


class DesignLoader(ItemLoader):
    """The loading of the design of a specification."""

    def content_readme(self, folder: Path) -> Doc | None:
        """The _index.md of a folder of the design that lists what it holds: its title, the sentence of what it holds, a body, and `## Contents`."""
        readme: Path = folder / index_name()
        if not readme.is_file():
            self.error(folder, 0, "BR-11", index_missing())
            return None
        doc: Doc = self.doc(readme)
        self.check_title(doc)
        self.listing.append((doc, folder))
        self.readmes.append((doc, self.default_description(folder)))
        for section in doc.sections[1:]:
            if not (section.level == 2 and section.title in (CONTENTS, CONTENTS.lower())):
                self.error(doc.path, section.line, "BR-15", f"this index holds its title, the sentence of what its folder holds, a body, and `## {CONTENTS}`")
        return doc

    def load_design(self, folder: Path) -> None:
        """`design/`: its _index.md, with the design system of the Library that it names, if any, the design system that the channels share, `ds/`, and `channels/`."""
        if (doc := self.content_readme(folder)) is not None:
            for index, text in enumerate(doc.lines):
                if text.startswith("## "):
                    break
                if (named := DESIGN_DS.fullmatch(text)) is not None:
                    if self.design_ds is not None:
                        self.error(doc.path, index + 1, "Design-BR-2", "the product names its design system once")
                    else:
                        self.design_ds = (doc.path, index + 1, named.group(1))
        for entry in self.entries(folder):
            if entry.name == DS and entry.is_dir():
                self.load_design_system(entry)
            elif entry.name == CHANNELS and entry.is_dir():
                self.load_channel_designs(entry)
            elif entry.name != index_name():
                self.error(entry, 0, "BR-12", f"`{DESIGN_FOLDER}/` holds its index, `{DS}/`, and `{CHANNELS}/`")
        self.load_library_system()

    def load_library_system(self) -> None:
        """The design system of the Library that the product names, `- ds: <name>` of `design/_index.md`, as the shared one, in place of `design/ds/` (Design-BR-2)."""
        for shell in self.items:
            if shell.kind == SHELL and "ds" in shell.fields:
                self.error(shell.file, shell.fields["ds"].line, "Design-BR-2", f"the product names its design system once, `- ds: <name>` of `{DESIGN_FOLDER}/{index_name()}`, and no shell names one")
        if self.design_ds is None:
            return
        path, line, name = self.design_ds
        if self.design_system is not None:
            self.error(path, line, "Design-BR-2", f"`ds` names a design system of the Library, and the product has its own, `{DESIGN_FOLDER}/{DS}/`; remove one")
            return
        from .workspace import library_of

        library: Path | None = library_of(self.root)
        folder: Path | None = library / "design-systems" / name if library is not None else None
        if folder is None or not (folder / index_name()).is_file():
            where: str = "`design-systems/` of the Library" if library is not None else "the Library, and the product is in no workspace with `library:`"
            self.error(path, line, "Design-BR-2", f"`{name}` names no design system of {where}")
            return
        self.library_system = True
        self.library_folder = folder
        self.load_design_system(folder)

    def load_channel_designs(self, folder: Path) -> None:
        """`design/channels/`: its _index.md, and a folder per channel."""
        self.content_readme(folder)
        for entry in self.entries(folder):
            if entry.is_dir():
                self.load_ui_design(entry)
            elif entry.name != index_name():
                self.error(entry, 0, "BR-12", f"`{CHANNELS}/` of the design holds its index and a folder per channel")

    def load_design_system(self, folder: Path, channel: Item | None = None) -> None:
        """A design system: its _index.md, its files, and `components/`, a file per DesignComponent; the shared one, `design/ds/`, with the foundations
        and the tokens, its components qualified by `ds`, or the one of a channel, `<Channel>/ds/`, its components qualified by the channel."""
        system = Item("DesignSystem", DS, folder / index_name(), 1, container=channel, qid=channel.id if channel is not None else DS)
        if channel is None:
            self.design_system = system
        else:
            self.channel_systems.append(system)
        files: dict[str, str] = DS_FILES if channel is None else CHANNEL_DS_FILES
        self.content_readme(folder)
        self.ds_parts[folder] = []
        for entry in self.entries(folder):
            if entry.name == COMPONENTS and entry.is_dir():
                self.load_subfolders(entry, partial(self.load_components, system=system, top=entry))
            elif entry.name not in (index_name(), *files) or not entry.is_file():
                where: str = f"`{DS}/`" if channel is None else f"`{channel.id}/{DS}/`"
                self.error(entry, 0, "BR-12", f"{where} holds its index, {', '.join(f'`{name}`' for name in files)}, and `{COMPONENTS}/`")

    def load_components(self, folder: Path, system: Item, top: Path) -> None:
        """`components/` of a design system, or one of its subfolders: a file per DesignComponent, its parts beside it, `<Name>.css` and `<Name>.js`,
        what the components share, `_shared.css` and `_shared.js`, in `components/` itself, and an index that indexes them (DesignSystem-BR-6)."""
        items: list[Item] = []
        stems: set[str] = {entry.stem for entry in self.entries(folder) if entry.is_file() and entry.suffix == ".md"}
        for entry in self.entries(folder):
            if entry.name == index_name() or entry.is_dir():
                continue
            if entry.is_file() and entry.suffix == ".md":
                if (item := self.load_item_file(self.doc(entry), "DesignComponent", system)) is not None:
                    items.append(item)
            elif entry.is_file() and entry.suffix in PART_SUFFIXES:
                if entry.stem in stems or (entry.stem == SHARED_PART and folder == top):
                    self.ds_parts[system.file.parent].append(entry)
                elif entry.stem == SHARED_PART:
                    self.error(entry, 0, "DesignSystem-BR-6", f"what the components share, `{SHARED_PART}{entry.suffix}`, is in `{COMPONENTS}/` itself, not in a subfolder")
                else:
                    self.error(entry, 0, "DesignSystem-BR-6", f"a part is beside the file of its component, and `{entry.stem}.md` is not here; name it as the component, or `{SHARED_PART}{entry.suffix}` in `{COMPONENTS}/` for what the components share")
            else:
                self.error(entry, 0, "BR-12", f"`{folder.name}/` holds its index, a file per component with its parts, `<Name>.css` and `<Name>.js`, `{SHARED_PART}.css` and `{SHARED_PART}.js`, and its subfolders")
        self.register_index(folder, "DesignComponent", items, grouped=True)

    def load_ui_design(self, folder: Path) -> None:
        """The folder of a channel in `design/channels/`: its Shell, its navigation map, which the checker writes, its design system, `ds/`, its
        interaction contexts, `ic/`, a file each with the page that the checker writes, and an index that indexes its Shell."""
        design = Item("UIDesign", folder.name, folder / index_name(), 1, qid=folder.name)
        self.ui_designs.append(design)
        items: list[Item] = []
        for entry in self.entries(folder):
            # A page here other than the navigation map is stale, which the check of the pages reports, and the checker removes
            if entry.name == index_name() or (entry.is_file() and entry.suffix == ".html"):
                continue
            if entry.name == f"{SHELL}.md" and entry.is_file():
                if (item := self.load_item_file(self.doc(entry), SHELL, design)) is not None:
                    items.append(item)
            elif entry.name == DS and entry.is_dir():
                self.load_design_system(entry, design)
            elif entry.name == IC and entry.is_dir():
                self.load_subfolders(entry, partial(self.load_interaction_contexts, design=design))
            else:
                self.error(entry, 0, "BR-12", f"the folder of a channel holds its index, its {SHELL}.md, its navigation map, `{NAVIGATION}`, its design system, `{DS}/`, and its interaction contexts, `{IC}/`")
        self.register_index(folder, None, items)

    def load_interaction_contexts(self, folder: Path, design: Item) -> None:
        """`ic/` of a channel, a Grouped, or one of its subfolders: a file per InteractionContext, qualified by the channel, the page of each that
        the checker writes, and an index that indexes them."""
        items: list[Item] = []
        for entry in self.entries(folder):
            if entry.name == index_name() or entry.is_dir() or (entry.is_file() and entry.suffix == ".html"):
                continue
            if entry.is_file() and entry.suffix == ".md":
                if (item := self.load_item_file(self.doc(entry), "InteractionContext", design)) is not None:
                    items.append(item)
            else:
                self.error(entry, 0, "BR-12", f"`{IC}/` of a channel holds its index, a file per interaction context, the pages that the checker writes, and its subfolders")
        self.register_index(folder, "InteractionContext", items, grouped=True)
