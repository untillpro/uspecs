"""The loading of the design of a specification: its design systems, those of the Library that it takes, the design of each channel, with the
extension of its design system and its interaction contexts, each item of the class that the design system of its channel tells."""

from __future__ import annotations

import re
from functools import partial
from pathlib import Path

from .format import (
    FIX_COMMAND, index_name, index_missing, CHANNEL_DESIGN, CHANNEL_DS_FILES, CHANNELS, COMPONENTS, CONTENTS, DEFAULT_CHANNEL_DESIGN, DEFAULT_DESIGN_SYSTEM,
    DESIGN_FOLDER, DESIGN_SYSTEM, DS, DS_FILES, FRAME, IC, LAYOUTS, LIBRARY_ORIGINS, LIBRARY_SYSTEMS, LOWER_KEBAB, NAVIGATION, PART_SUFFIXES, SHARED_PART, THEMES,
    TOKENS, TOKENS_CSS, TYPE,
)
from .items import Field, Item
from .load_items import ItemLoader
from .md import FIELD_TEXT, Doc, description, item_head
from .model import FIELDS, MODEL


# The design systems of the Library that the product takes, in the body of `design/_index.md`: names in kebab-case, separated by commas
DESIGN_DS: re.Pattern[str] = re.compile(r"- ds: (.*)")
DS_NAME: re.Pattern[str] = re.compile(r"[a-z0-9][a-z0-9-]*")


class DesignLoader(ItemLoader):
    """The loading of the design of a specification."""

    def content_readme(self, folder: Path, generated: bool = False) -> Doc | None:
        """The _index.md of a folder of the design that lists what it holds: its title, the sentence of what it holds, its fields, a body, and
        `## Contents`; or, `generated`, sections that the checker writes whole, which BR-17 checks."""
        readme: Path = folder / index_name()
        if not readme.is_file():
            self.error(folder, 0, "BR-11", index_missing())
            return None
        doc: Doc = self.doc(readme)
        self.check_title(doc)
        self.listing.append((doc, folder))
        self.readmes.append((doc, self.default_description(folder)))
        for section in doc.sections[1:] if not generated else []:
            if not (section.level == 2 and section.title in (CONTENTS, CONTENTS.lower())):
                self.error(doc.path, section.line, "BR-15", f"this index holds its title, the sentence of what its folder holds, its fields, a body, and `## {CONTENTS}`")
        return doc

    def index_fields(self, doc: Doc) -> dict[str, Field]:
        """The fields of an _index.md, the bullets right after the sentence of what its folder holds, e.g. `- type:` and `- ds:`."""
        fields: dict[str, Field] = {}
        if not doc.sections or doc.sections[0].level != 1:
            return fields
        _, bullets, _ = item_head(doc, doc.sections[0])
        for bullet in bullets:
            match: re.Match[str] | None = FIELD_TEXT.fullmatch(bullet.text)
            if match is None:
                self.error(doc.path, bullet.line, "BR-15", "a field of an index is written `- field: value`")
            elif match.group(1) in fields:
                self.error(doc.path, bullet.line, "BR-15", f"`{match.group(1)}` is written twice")
            else:
                fields[match.group(1)] = Field((match.group(2) or "").strip(), bullet.line, bullet)
        return fields

    def declared_class(self, doc: Doc, fields: dict[str, Field], base: str, default: str) -> str:
        """The class that an _index.md says in `- type:`, a concrete class of the MetaModel that extends the base; with none, or a wrong one, the
        error, and the class that the format had before, so that its items are read as they were (BR-24)."""
        value: Field | None = fields.get(TYPE)
        what: str = "a channel design" if base == CHANNEL_DESIGN else "a design system"
        if value is None:
            self.error(doc.path, 1, "BR-24", f"{what} says its class in `- {TYPE}:`, after its description, e.g. `- {TYPE}: {default}`")
            return default
        if (problem := MODEL.class_of(value.value, base)) is not None:
            self.error(doc.path, value.line, "BR-24", f"{problem}")
            return default
        for key, field in fields.items():
            if key not in FIELDS.get(value.value, {}):
                self.error(doc.path, field.line, "BR-15", f"a {value.value} has no field `{key}`; its fields are {', '.join(f'`{name}`' for name in FIELDS.get(value.value, {}))}")
        return value.value

    def load_design(self, folder: Path) -> None:
        """`design/`: its _index.md, with the design systems of the Library that it takes, its own design systems, `ds/<name>/`, and `channels/`."""
        if (doc := self.content_readme(folder)) is not None:
            for index, text in enumerate(doc.lines):
                if text.startswith("## "):
                    break
                if (named := DESIGN_DS.fullmatch(text)) is None:
                    continue
                if self.library_ds:
                    self.error(doc.path, index + 1, "ProductDesign-BR-2", "`- ds:` lists the design systems of the Library that the product takes once, separated by commas")
                    continue
                names: list[str] = [name.strip() for name in named.group(1).split(",")]
                if not all(DS_NAME.fullmatch(name) for name in names) or len(set(names)) != len(names):
                    self.error(doc.path, index + 1, "ProductDesign-BR-2", "`- ds:` names design systems of the Library in kebab-case, separated by commas, each once")
                self.library_ds = [(name, doc.path, index + 1) for name in dict.fromkeys(names) if DS_NAME.fullmatch(name)]
        channels: Path | None = None
        for entry in self.entries(folder):
            if entry.name == DS and entry.is_dir():
                self.load_own_systems(entry)
            elif entry.name == CHANNELS and entry.is_dir():
                channels = entry
            elif entry.name != index_name():
                self.error(entry, 0, "BR-12", f"`{DESIGN_FOLDER}/` holds its index, `{DS}/`, and `{CHANNELS}/`")
        self.load_library_systems()
        if channels is not None:
            self.load_channel_designs(channels)

    def load_own_systems(self, folder: Path) -> None:
        """`design/ds/`: a folder per design system of the product, named in kebab-case, and nothing else (ProductDesign-BR-3)."""
        for entry in self.entries(folder):
            if not entry.is_dir():
                self.error(entry, 0, "ProductDesign-BR-3", f"`{DESIGN_FOLDER}/{DS}/` holds a folder per design system, `{DS}/<name>/`, and nothing else; `{FIX_COMMAND}` moves the files of one design system into a folder of its own")
            elif not LOWER_KEBAB.fullmatch(entry.name):
                self.error(entry, 0, "ProductDesign-BR-3", f"a design system is named in lowercase kebab-case, `{DS}/<name>/`; `{entry.name}` is not")
            else:
                self.load_design_system(entry, entry.name, library=False)

    def load_library_systems(self) -> None:
        """The design systems of the Library that the product takes, `- ds:` of `design/_index.md`, each by its name (ProductDesign-BR-2), and named
        as none of its own (ProductDesign-BR-3)."""
        if not self.library_ds:
            return
        from .workspace import library_of

        library: Path | None = library_of(self.root)
        own: set[str] = {system.id for system in self.design_systems}
        for name, path, line in self.library_ds:
            folder: Path | None = library / LIBRARY_SYSTEMS / name if library is not None else None
            if folder is None or not (folder / index_name()).is_file():
                where: str = f"`{LIBRARY_SYSTEMS}/` of the Library" if library is not None else "the Library, and the product is in no hub with `library:`"
                self.error(path, line, "ProductDesign-BR-2", f"`{name}` names no design system of {where}")
            elif name in own:
                self.error(path, line, "ProductDesign-BR-3", f"`{name}` names a design system of the Library and one of the product, `{DESIGN_FOLDER}/{DS}/{name}/`; rename one")
            else:
                self.library_systems[folder] = name
                self.load_design_system(folder, name, library=True)

    def load_library_origins(self) -> None:
        """The origins of the Library of the hub that holds the product, which the components of its design systems link as their upstreams
        (InteractionDesignSystem-BR-1), and the projects as their owners (ProjectSpecification-BR-8)."""
        from .workspace import library_of

        library: Path | None = library_of(self.root)
        if library is not None and (library / LIBRARY_ORIGINS).is_dir():
            self.library_origins = library / LIBRARY_ORIGINS
            self.load_subfolders(self.library_origins, partial(self.load_kinds_folder, name="origins"))

    def load_design_system(self, folder: Path, name: str, library: bool) -> Item:
        """A design system: its _index.md, with its class in `- type:`, its files, and `components/`, a file per component of the class that its
        class holds; its components qualified by its name."""
        doc: Doc | None = self.content_readme(folder)
        fields: dict[str, Field] = self.index_fields(doc) if doc is not None else {}
        kind: str = self.declared_class(doc, fields, DESIGN_SYSTEM, DEFAULT_DESIGN_SYSTEM) if doc is not None else DEFAULT_DESIGN_SYSTEM
        system = Item(kind, name, folder / index_name(), 1, qid=name, fields=fields, description=description(doc) if doc is not None else "")
        self.design_systems.append(system)
        self.load_system_files(folder, system, DS_FILES, f"`{name}/`")
        return system

    def load_system_files(self, folder: Path, system: Item, files: dict[str, str], where: str) -> None:
        """The files of a design system or of an extension, and `components/`, its components of the class of its class."""
        self.ds_parts[folder] = []
        component: str = MODEL.held(system.kind, COMPONENTS) or "HTMLComponent"
        for entry in self.entries(folder):
            if entry.name == COMPONENTS and entry.is_dir():
                self.load_subfolders(entry, partial(self.load_components, system=system, top=entry, kind=component))
            elif entry.name in (TOKENS, TOKENS_CSS) and files is CHANNEL_DS_FILES:
                self.error(entry, 0, "ChannelDesign-BR-4", f"the extension of a channel has no tokens of its own: they are in the design system it extends, with a profile per channel that draws with it")
            elif entry.name not in (index_name(), *files) or not entry.is_file():
                self.error(entry, 0, "BR-12", f"{where} holds its index, {', '.join(f'`{name}`' for name in files)}, and `{COMPONENTS}/`")

    def load_components(self, folder: Path, system: Item, top: Path, kind: str) -> None:
        """`components/` of a design system, or one of its subfolders: a file per component, its parts beside it, `<Name>.css` and `<Name>.js`,
        what the components share, `_shared.css` and `_shared.js`, in `components/` itself, and an index that indexes them (HTMLDesignSystem-BR-5)."""
        items: list[Item] = []
        stems: set[str] = {entry.stem for entry in self.entries(folder) if entry.is_file() and entry.suffix == ".md"}
        for entry in self.entries(folder):
            if entry.name == index_name() or entry.is_dir():
                continue
            if entry.is_file() and entry.suffix == ".md":
                if (item := self.load_item_file(self.doc(entry), kind, system)) is not None:
                    items.append(item)
            elif entry.is_file() and entry.suffix in PART_SUFFIXES:
                if entry.stem in stems or (entry.stem == SHARED_PART and folder == top):
                    self.ds_parts[system.file.parent].append(entry)
                elif entry.stem == SHARED_PART:
                    self.error(entry, 0, "HTMLDesignSystem-BR-5", f"what the components share, `{SHARED_PART}{entry.suffix}`, is in `{COMPONENTS}/` itself, not in a subfolder")
                else:
                    self.error(entry, 0, "HTMLDesignSystem-BR-5", f"a part is beside the file of its component, and `{entry.stem}.md` is not here; name it as the component, or `{SHARED_PART}{entry.suffix}` in `{COMPONENTS}/` for what the components share")
            else:
                self.error(entry, 0, "BR-12", f"`{folder.name}/` holds its index, a file per component with its parts, `<Name>.css` and `<Name>.js`, `{SHARED_PART}.css` and `{SHARED_PART}.js`, and its subfolders")
        self.register_index(folder, kind, items, grouped=True)

    def load_channel_designs(self, folder: Path) -> None:
        """`design/channels/`: its _index.md, whose sections the checker writes, the groups of the channels, and a folder per channel, flat."""
        self.channels_index = self.content_readme(folder, generated=True)
        for entry in self.entries(folder):
            if entry.is_dir():
                self.load_channel_design(entry)
            elif entry.name != index_name():
                self.error(entry, 0, "BR-12", f"`{CHANNELS}/` of the design holds its index and a folder per channel")

    def system_named(self, design: Item, value: Field | None) -> Item | None:
        """The one design system that a channel design names in `ds`, of the product or of the Library that the product takes, of a class that fits
        the class of the channel design (ChannelDesign-BR-2, ProductDesign-BR-2)."""
        if value is None or not value.value:
            self.error(design.file, value.line if value is not None else 1, "ChannelDesign-BR-2", f"a channel design names the design system it draws with, `- ds: <name>`, one of the product or of the Library that it takes")
            return None
        names: list[str] = [name.strip() for name in value.value.split(",")]
        if len(names) != 1:
            self.error(design.file, value.line, "ChannelDesign-BR-2", f"a channel design draws with one design system; it names {len(names)}, and the components that the channel alone draws are in its extension, `{DS}/`")
            return None
        system: Item | None = next((system for system in self.design_systems if system.id == names[0]), None)
        if system is None:
            from .workspace import library_of

            library: Path | None = library_of(self.root)
            if library is not None and (library / LIBRARY_SYSTEMS / names[0] / index_name()).is_file():
                self.error(design.file, value.line, "ProductDesign-BR-2", f"`{names[0]}` is a design system of the Library that `- ds:` of `{DESIGN_FOLDER}/{index_name()}` does not list; add it there")
            else:
                self.error(design.file, value.line, "ChannelDesign-BR-2", f"`{names[0]}` names no design system of the product, `{DESIGN_FOLDER}/{DS}/<name>/`, or of the Library that it takes")
            return None
        fits: str | None = MODEL.held(design.kind, "ds")
        if fits is not None and not MODEL.is_a(system.kind, fits):
            self.error(design.file, value.line, "ChannelDesign-BR-2", f"a {design.kind} draws with a {fits}; `{system.id}` is a {system.kind}")
        return system

    def load_channel_design(self, folder: Path) -> None:
        """The folder of a channel in `design/channels/`: its _index.md, with its class, its design system, and where it starts, its navigation map,
        which the checker writes, the extension of its design system, `ds/`, and its interaction contexts, `ic/`, a file each, of the class that its
        design system supports, with the page that the checker writes."""
        doc: Doc | None = self.content_readme(folder)
        fields: dict[str, Field] = self.index_fields(doc) if doc is not None else {}
        kind: str = self.declared_class(doc, fields, CHANNEL_DESIGN, DEFAULT_CHANNEL_DESIGN) if doc is not None else DEFAULT_CHANNEL_DESIGN
        design = Item(kind, folder.name, folder / index_name(), 1, qid=folder.name, fields=fields, description=description(doc) if doc is not None else "")
        self.channel_designs.append(design)
        system: Item | None = self.system_named(design, fields.get("ds")) if doc is not None else None
        if system is not None:
            self.system_of_design[design] = system
        context: str = MODEL.held(system.kind if system is not None else DEFAULT_DESIGN_SYSTEM, "supports") or "HTMLInteractionContext"
        for entry in self.entries(folder):
            # A page here other than the navigation map is stale, which the check of the pages reports, and the checker removes
            if entry.name == index_name() or (entry.is_file() and entry.suffix == ".html"):
                continue
            if entry.name == DS and entry.is_dir():
                self.load_extension(entry, design, system)
            elif entry.name == IC and entry.is_dir():
                self.load_subfolders(entry, partial(self.load_interaction_contexts, design=design, kind=context))
            else:
                self.error(entry, 0, "BR-12", f"the folder of a channel holds its index, its navigation map, `{NAVIGATION}`, the extension of its design system, `{DS}/`, and its interaction contexts, `{IC}/`; `{FIX_COMMAND}` moves a `Shell.md` of 0.21 into the index")

    def load_extension(self, folder: Path, design: Item, system: Item | None) -> None:
        """`ds/` of a channel: the extension of the design system that the channel names, of its class, with no type, no tokens, and no themes or
        layouts of its own (ChannelDesign-BR-4); its frame, if any, and its components, qualified by the channel."""
        doc: Doc | None = self.content_readme(folder)
        fields: dict[str, Field] = self.index_fields(doc) if doc is not None else {}
        for key, field in fields.items():
            if key in (TYPE, THEMES, LAYOUTS):
                self.error(folder / index_name(), field.line, "ChannelDesign-BR-4", f"the extension of a channel has no `{key}` of its own: it is of the class of the design system it extends, which has its themes and its layouts")
            elif key != FRAME:
                self.error(folder / index_name(), field.line, "BR-15", f"the extension of a channel has one field, `{FRAME}`; `{key}` is none")
        kind: str = system.kind if system is not None else DEFAULT_DESIGN_SYSTEM
        extension = Item(kind, design.id, folder / index_name(), 1, container=design, qid=design.id, fields=fields, description=description(doc) if doc is not None else "")
        self.extensions.append(extension)
        self.load_system_files(folder, extension, CHANNEL_DS_FILES, f"`{design.id}/{DS}/`")

    def load_interaction_contexts(self, folder: Path, design: Item, kind: str) -> None:
        """`ic/` of a channel, a Grouped, or one of its subfolders: a file per interaction context, qualified by the channel, the page of each that
        the checker writes, and an index that indexes them."""
        items: list[Item] = []
        for entry in self.entries(folder):
            if entry.name == index_name() or entry.is_dir() or (entry.is_file() and entry.suffix == ".html"):
                continue
            if entry.is_file() and entry.suffix == ".md":
                if (item := self.load_item_file(self.doc(entry), kind, design)) is not None:
                    items.append(item)
            else:
                self.error(entry, 0, "BR-12", f"`{IC}/` of a channel holds its index, a file per interaction context, the pages that the checker writes, and its subfolders")
        self.register_index(folder, kind, items, grouped=True)
