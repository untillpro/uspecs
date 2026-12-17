"""The format of a SpecsHub specification: its kinds, its folders and sections, its IDs, and the patterns of its lines."""

from __future__ import annotations

import re

from .model import MODEL

UPSTREAMS: str = "upstreams"
TODO: str = "// TODO"
# Where the proposed answer starts in the text of a `// TODO` mark
PROPOSED: re.Pattern[str] = re.compile(r"\s*\bProposed:\s*")
# Who answers a `// TODO` mark, at the start of its text, e.g. `([Maxim]): `
WHO: re.Pattern[str] = re.compile(r"\(\[([^\]\[`]+)\]\):?\s*")
# The kind of its semantic problem, after who answers it, e.g. `gap: `; a word and a colon, a `ProblemKind` or not
KIND: re.Pattern[str] = re.compile(r"([A-Za-z_-]+):\s*")
# Whether every `// TODO` must have its kind (BR-23): not yet, while the specifications that exist have marks of before 0.32, with none
KIND_REQUIRED: bool = False
# Whether the checker accepts a `// TODO` that has its kind in an approved item, as a `todo:`, in place of the error of SpecificationItem-BR-12:
# transitional, while the semantic problems of the specifications that exist are found and answered; one with no kind is an error there
TODO_IN_APPROVED: bool = True
CONTENTS: str = "Contents"
# The section of the items of a Grouped folder in no group: `## Items` while it has no group, `## Ungrouped` once it has one
ITEMS: str = "Items"
UNGROUPED: str = "Ungrouped"
# The sections named after a collection field of an item in the same file: the UCRequirements of a use case, and the own rules of
# a ModelElement, a `###` item each
REQUIREMENTS: str = "Requirements"
# The index of every folder of a specification: `_index.md` since 0.21, or the name that `index:` of `.specshub/hub.yml` gives; `README.md`
# before 0.21. The checker renames the one of them that is not the index of the hub to it
DEFAULT_INDEX: str = "_index.md"
LEGACY_INDEX: str = "README.md"
# The command that fixes a specification, which the messages name; in the docs, SKILL.md alone names it
FIX_COMMAND: str = "uspecs.py fix"
INDEX_NAMES: tuple[str, str] = (DEFAULT_INDEX, LEGACY_INDEX)
_index: list[str] = [DEFAULT_INDEX]


def index_name() -> str:
    """The name of the index of every folder of the specifications checked, `_index.md` unless the hub names another, see `set_index`."""
    return _index[0]


def set_index(name: str) -> None:
    """Name the index of every folder, as `index:` of `.specshub/hub.yml` of the hub does, before anything is loaded."""
    _index[0] = name


def index_missing() -> str:
    """The message of BR-11 for a folder with no index, with the hint of the checker when the folder may hold the other name."""
    others: list[str] = [name for name in INDEX_NAMES if name != index_name()]
    return f"every folder has an `{index_name()}`, its index" + (f"; `{FIX_COMMAND}` renames a `{others[0]}` to it" if others else "")



RULES: str = "Rules"
# The section of the entity grants of an AccessRule, and that of the channel grants of a Channel, a `###` item each; `## Grants`, before 0.19
ENTITY_GRANTS: str = "Entity grants"
CHANNEL_GRANTS: str = "Channel grants"
OLD_GRANTS: str = "Grants"
# The fields that a Channel had before its channel grants, which say who uses it since 0.19
CHANNEL_ACTORS: frozenset[str] = frozenset({"actors", "roles"})
# The order in which a `## contents` section lists what sits next to its index; anything else follows, by name
CONTENTS_ORDER: list[str] = [
    "origins", "goals", "actors", "channels", "variations", "model", "knowledge", "normative", "journeys", "contexts", "uc", "verification", "design", "ds", "ic",
]
# The one dot-file of a specification, which the checker writes and never reads (BR-12, BR-18)
OVERVIEW: str = ".overview.md"

# The enum types, and the fields of each kind with their types, the required ones, and the derived ones, are read from
# the MetaModel, see `load_model` in model.py: ENUMS, FIELDS, REQUIRED, and DERIVED
# The kinds of TraceableItem that are statements or use cases, whose indexes show their status; every item has a status, see `status_of`
STATUS: str = "status"
# The statuses from the most decided: an item references items of its own status or of a more decided one (SpecificationItem-BR-13)
DECIDED: dict[str, int] = {"approved": 0, "proposed": 1, "deferred": 2, "rejected": 3}
# The flags of a Scenario, its `progress`, each a tag after its status (Scenario-BR-7)
FLAGS: tuple[str, ...] = ("implemented", "verified")
STATUS_KINDS: frozenset[str] = frozenset(
    {
        "ProductGoal", "ProductNonGoal", "BusinessRule", "ProductRequirement", "UCRequirement", "AccessRule", "EntityGrant", "ChannelGrant", "Knowledge", "UC",
    }
)
UC_PARTS: frozenset[str] = frozenset({"Path", "ActionStep", "ReferenceStep"})
# How the overview words the status of a Knowledge item
KNOWLEDGE_WORDS: dict[str, str] = {"proposed": "assumed", "approved": "confirmed", "rejected": "refuted"}
# The kinds whose items are a statement: a short name in the title, and the statement as the description
STATED: frozenset[str] = STATUS_KINDS - {"UC", "EntityGrant", "ChannelGrant"}
# An Actor whose ID is one plain word, such as `Mailer`, needs no name
NAME_REQUIRED: frozenset[str] = frozenset({"Role", "RoleGroup", "ExternalSystem", "UC", "EntityGrant", "ChannelGrant"}) | STATED

PREFIXES: dict[str, str] = {
    "UC": "UC",
    "BusinessRule": "BR",
    "ProductRequirement": "R",
    "AccessRule": "AR",
    "ProductGoal": "G",
    "ProductNonGoal": "NG",
    "Knowledge": "KB",
    "Scenario": "SC",
    "Review": "RV",
}
ORIGINS: frozenset[str] = frozenset({"Stakeholder", "ExternalSpec"})
# An actor or an origin whose `type` is missing or wrong keeps the abstract kind, so that the links to it still resolve
TRACEABLE: frozenset[str] = frozenset(PREFIXES) | ORIGINS | {"Origin", "UCRequirement", "EntityGrant", "ChannelGrant", "Path", "ActionStep", "ReferenceStep"}
ACTORS: frozenset[str] = frozenset({"Role", "RoleGroup", "ExternalSystem"})
# The kinds of actor that act as a Role: a Role, and a RoleGroup, which stands for each of its members
ROLES: frozenset[str] = frozenset({"Role", "RoleGroup"})
LANGUAGE: frozenset[str] = ACTORS | {"Actor", "ModelElement", "Context", "Channel", "Variation"}
# The bases of the classes that the `_index.md` of a channel design and of a design system says in `- type:` (BR-24), and the classes that the fix
# command writes in the files of the design of 0.21, which had none
CHANNEL_DESIGN: str = "ChannelDesign"
DESIGN_SYSTEM: str = "InteractionDesignSystem"
DEFAULT_CHANNEL_DESIGN: str = "UIChannelDesign"
DEFAULT_DESIGN_SYSTEM: str = "HTMLDesignSystem"
# The concrete classes of the items of the design, an interaction context and a component, each told by the class of the design system of its channel
IC_KINDS: frozenset[str] = frozenset(MODEL.concrete("InteractionContext"))
COMPONENT_KINDS: frozenset[str] = frozenset(MODEL.concrete("InteractionDesignComponent"))
# The items of the design of the product, named and linked in backticks as LanguageItems are, but always by their qualified ID, and traced
DESIGN: frozenset[str] = IC_KINDS | COMPONENT_KINDS
# The kinds whose items are linked in backticks
NAMED: frozenset[str] = LANGUAGE | DESIGN
# The kinds that an approved item of needs a VerificationCase, BR-5; a ChannelGrant too, when it has a `when`
VERIFIED: frozenset[str] = frozenset({"ProductRequirement", "UCRequirement", "EntityGrant"})
# The operations of a request, which the lines of an AccessRule govern, read from the outcomes of the step of the System that answers it
OPERATIONS: dict[str | None, str] = {None: "change", "new": "create", "deleted": "delete"}

# The field in which a file says its type, the name of an element of the MetaModel, where its folder does not (BR-24)
TYPE: str = "type"
# The folders of the root whose items are of several kinds, told by their `type`: the abstract kind, and its types
TYPED: dict[str, tuple[str, tuple[str, ...]]] = {"origins": ("Origin", ("Stakeholder", "ExternalSpec")), "actors": ("Actor", ("Role", "RoleGroup", "ExternalSystem"))}
# The types of a ModelElement, whose fields are those of the element of its type
ELEMENT_TYPES: tuple[str, ...] = ("Lookup", "EntityGroup", "Entity", "Enum", "SimpleType", "ValueObject")
# The folders of the root whose items are told by the prefixes of their IDs, of several kinds, or of one, `knowledge/`; `verification/` also holds
# `.feature` files
PREFIXED: dict[str, dict[str, str]] = {
    "goals": {"G": "ProductGoal", "NG": "ProductNonGoal"},
    "knowledge": {"KB": "Knowledge"},
    "normative": {"BR": "BusinessRule", "R": "ProductRequirement", "AR": "AccessRule"},
    "verification": {"RV": "Review"},
}
# The heading of a group of a Grouped folder in its index, `## Name: description`, a `###` within one, or a `####` within a `###` (Group-BR-2)
# The deepest level of the header of a group (Group-BR-1)
GROUP_LEVELS: int = 4
GROUP_HEADING: re.Pattern[str] = re.compile(r"(\S.*?): (\S.*)")
# What the Type column of the index of a folder of several kinds says of each kind, and of a `.feature` file
TYPE_WORDS: dict[str, str] = {
    "ProductGoal": "Goal",
    "ProductNonGoal": "Non-goal",
    "Stakeholder": "Stakeholder",
    "ExternalSpec": "Spec",
    "Role": "Role",
    "RoleGroup": "Role group",
    "ExternalSystem": "System",
    "BusinessRule": "Rule",
    "ProductRequirement": "Requirement",
    "AccessRule": "Access rule",
    "Knowledge": "Knowledge",
    "Review": "Review",
    "Feature": "Feature",
}
# Past this many items, a folder holds more files than the page of a folder of GitHub lists; the checker notes it, and the folder can grow on (Grouped)
MANY_ITEMS: int = 1000
# The glossary of a specification, optional, beside its root index: the important terms that its model does not define, a `##` per section,
# `Product` or the ID of a context, and a `###` per term, which are no items, see model/Glossary.md
GLOSSARY: str = "glossary.md"
# The ProductDeliverables of a product, its C2 view: what it runs on, beside its design
DELIVERABLES: str = "deliverables.md"
# The own rule set of a product, in a hub, see LibrarySpecification
SPEC_RULES: str = "spec-rules"
GLOSSARY_TITLE: str = "Glossary"
GLOSSARY_PRODUCT: str = "Product"
GLOSSARY_SENTENCE: str = "The important terms of the specification that its model does not define, by the context they belong to."
# What `## Contents` says of a glossary that takes the glossary of an ExternalSpec whole, see model/Glossary.md, Glossary-BR-3
GLOSSARY_TAKEN_SENTENCE: str = "The important terms of the specification that its model does not define, taken whole from the glossary of an ExternalSpec."
ROOT_ENTRIES: frozenset[str] = frozenset(PREFIXED) | frozenset(TYPED) | {GLOSSARY, "channels", "variations", "model", "journeys", "contexts", "design", DELIVERABLES, SPEC_RULES}
# The design: `design/`, its design systems, a folder each in `ds/`, and its `channels/`; in the folder of a channel, its navigation map, the extension
# of its design system, `ds/`, and its interaction contexts in `ic/` with their pages, which the checker writes; the design systems of the Library are
# in `design-systems/` of its folder
DESIGN_FOLDER: str = "design"
CHANNELS: str = "channels"
DS: str = "ds"
IC: str = "ic"
LIBRARY_SYSTEMS: str = "design-systems"
# The origins of the Library, `origins/`, which its design systems come from, each qualified as `library/<ID>`
LIBRARY_ORIGINS: str = "origins"
LIBRARY_QUALIFIER: str = "library"
# A link to an origin of the Library, `[library/<ID>]`, as a component of one of its design systems names it
LIBRARY_LABEL: re.Pattern[str] = re.compile(rf"\[({LIBRARY_QUALIFIER}/[^\]/]+)\]")
# The fields of the `_index.md` of a design system and of a channel design, read from the MetaModel by their class; the extension of a channel has
# its frame alone
FRAME: str = "frame"
THEMES: str = "themes"
LAYOUTS: str = "layouts"
START_FIELD: str = "start"
TOKENS: str = "tokens.resolver.json"
TOKENS_CSS: str = "tokens.css"
# The bundles of a design system, which `uspecs.py fix` writes from the parts in `components/`: `<Name>.css` and `<Name>.js` beside
# `<Name>.md` of each component, and what the components share, `_shared.css` and `_shared.js` in `components/`, first in each bundle
STYLES: str = "components.css"
SCRIPTS: str = "components.js"
SHARED_PART: str = "_shared"
PART_SUFFIXES: tuple[str, str] = (".css", ".js")
ASSETS: str = "assets.css"
# The folder of the viewer of the pages of the anatomy in each design system that a UI channel draws with, `<name>/.anatomy/`, which the checker writes
# for readers and never reads, as it never reads `.overview.md`, and which the pages link; `.specshub/` before 0.24, the name of the folder of a hub since
ANATOMY_FOLDER: str = ".anatomy"
VIEWER_CSS: str = "anatomy.css"
VIEWER_JS: str = "anatomy.js"
# The coverage of a product, `.coverage.md`, and the folder of the proposals to improve the model beside it, which the agent writes; the checker
# reads nothing of them (BR-12), and `fix` looks for a coverage only to find where its proposals go
PROPOSALS_FOLDER: str = ".proposals"
COVERAGE: str = ".coverage.md"
COMPONENTS: str = "components"
NAVIGATION: str = "index.html"
# The files of a design system, with what `## Contents` says of each; `tokens.css` and the bundles are written by the checker, and `assets.css`
# is optional; a design system with no components has no bundles
DS_FILES: dict[str, str] = {
    ASSETS: "The fonts and the images of the components, such as the icon font, with the names of its glyphs, and the logo of an app, embedded as data URIs, or a font linked where it is published.",
    TOKENS: "The tokens, in the Design Tokens Format, with the values of each profile.",
    TOKENS_CSS: "The tokens as CSS custom properties, a set per profile, written by the checker.",
    STYLES: "The styles of the components, by their tags, with values from the tokens only, written by the checker from the parts in components/.",
    SCRIPTS: "The custom element of each component, a classic script, written by the checker from the parts in components/.",
}
# The files of the extension of a channel, which takes the tokens of the design system it extends
CHANNEL_DS_FILES: dict[str, str] = {name: held for name, held in DS_FILES.items() if name not in (TOKENS, TOKENS_CSS)}
# What the anatomy pages say of the navigation map of a channel, in `## Contents` of its index
NAVIGATION_SENTENCE: str = "The navigation map of the channel: where it starts, and where each interaction context leads, written by the checker."
# A custom element in a drawing, its name and the start of its tag; the tag of a component; a start of a channel design; a part of an interaction context
CUSTOM_ELEMENT: re.Pattern[str] = re.compile(r"<([a-z][a-z0-9]*(?:-[a-z0-9]+)+)(?=[\s/>])")
# A custom element in a drawing with the attribute `title`, which the browser shows as a tooltip over all of it
TITLED_ELEMENT: re.Pattern[str] = re.compile(r"<([a-z][a-z0-9]*(?:-[a-z0-9]+)+)(?=[\s/>])[^>]*?\stitle\s*=")
TAG: re.Pattern[str] = re.compile(r"`([a-z][a-z0-9]*(?:-[a-z0-9]+)+)`")
START: re.Pattern[str] = re.compile(r"\[`([^`\]]+)`\](?:, when (.+))?")
PART: re.Pattern[str] = re.compile(r"\[`([^`\]]+)`\]: (.+)")
# The icons that an element names, `icon="…"`, one or more names separated by spaces, written whole in a drawing or in a script; and the name of a
# glyph of an icon font in `assets.css`, a custom property with its code point in hexadecimal, e.g. `--icon-plus: e938;`
ICON_ATTRIBUTE: re.Pattern[str] = re.compile(r'\sicon="([A-Za-z0-9_-]+(?: [A-Za-z0-9_-]+)*)"')
ICON_PROPERTY: re.Pattern[str] = re.compile(r"--icon-([A-Za-z0-9_-]+)\s*:\s*([^;}]*)[;}]")
CODE_POINT: re.Pattern[str] = re.compile(r"[0-9a-fA-F]{1,6}")
SHOWS: str = "; shows "
# What a part shows: links to Entities or ValueObjects, each with a field after a dot, or two or more in parentheses after a dot
SHOWN: re.Pattern[str] = re.compile(r"\[`([^`\]]+)`\]\.(?:([a-z][a-z0-9_]*)|\(([a-z][a-z0-9_]*(?:, [a-z][a-z0-9_]*)+)\))")
SHOWN_LIST: re.Pattern[str] = re.compile(rf"{SHOWN.pattern}(?:, {SHOWN.pattern})*")
# The section of the index of a folder of several kinds that lists each kind, in this order, its field in the MetaModel in words, capitalized
SECTIONS: dict[str, str] = {
    "ProductGoal": "Goals",
    "ProductNonGoal": "Non-goals",
    "Stakeholder": "Stakeholders",
    "ExternalSpec": "Specs",
    "Role": "Roles",
    "RoleGroup": "Role groups",
    "ExternalSystem": "Systems",
    "BusinessRule": "Rules",
    "ProductRequirement": "Requirements",
    "AccessRule": "Access rules",
    "Knowledge": "Knowledge",
    "Review": "Reviews",
}
# The sections of a index that the checker writes
GENERATED: frozenset[str] = frozenset({CONTENTS, ITEMS, UNGROUPED, *SECTIONS.values()})
# The same sections as the checker wrote them before, the field names in lowercase, which the checker rewrites
LEGACY: frozenset[str] = frozenset(
    {"contents", "items", "goals", "nongoals", "stakeholders", "specs", "roles", "systems", "rules", "requirements", "knowledge", "architecture", "ui_ux", "reviews"}
)
# The fields of an element under the names they had before, which the checker renames; the `roles` and `actors` of a Channel are its channel grants
RENAMED_FIELDS: dict[str, dict[str, str]] = {}
# The sentence that the checker writes right after the title of the index of a folder of a fixed kind that says nothing of what it holds, from the
# description of the element (BR-28): a folder of the root by its name, a folder of a context after `context `; a subfolder has none, its author writes it
DESCRIPTIONS: dict[str, str] = {
    "origins": "Who or what the items of the product come from, its Stakeholders and ExternalSpecs.",
    "goals": "A goal is an outcome that the product commits to, and a non-goal one that it does not.",
    "actors": "An actor is someone or something that acts in the use cases of the product: a Role, which people play, or an external system.",
    "channels": "A channel is a medium that the product provides, through which a person or another system reaches it, such as an app, a web page, or an API.",
    "variations": "A variation is a dimension along which the product behaves differently, such as the market of a location; its variants are its values, and each item says in which of them it holds.",
    "model": "The value types that two or more contexts of the product use alike.",
    "knowledge": "Knowledge is a fact that the product relies on but does not enforce, confirmed or only assumed.",
    "normative": "A business rule is a rule of the business that the product enforces, and a requirement is what the product must do.",
    "journeys": "A journey is a use case whose steps reach more than one context, each step a use case of its own.",
    "contexts": "A context is an area of the business with its own language, in which each term has one meaning; it owns its model and its use cases.",
    "verification": "The Scenarios of the requirements of the product, and the Reviews of what no Scenario tests.",
    "context model": "The terms of the language of this context, which its use cases act on.",
    "context uc": "The use cases of this context, each with what can go wrong.",
    "context verification": "The Scenarios of the use cases of this context.",
    "design": "How the product works, apart from what it does: its design systems, and the design of each of its channels.",
    "design channels": "The design of each channel of the product, a folder named by the channel, in the groups of its channels.",
    "design ds": "What the channels that draw with this design system share: their foundations, their tokens, with the values of each channel, and their components.",
    "design components": "A component is a reusable part of the screens of the channels, drawn by a custom element and styled from the tokens.",
    "design channel": "The design of this channel, the design system it draws with, and its interaction contexts, with its navigation map.",
    "design channel ds": "The extension of the design system of this channel: the components that this channel alone draws, and its frame.",
    "design ic": "An interaction context is a place where a person does a set of related tasks, drawn with its anatomy.",
}
# The sentences of the skill that the checker wrote before, which it replaces with those of DESCRIPTIONS that define the terms, and no sentence an author wrote
LEGACY_DESCRIPTIONS: dict[str, str] = {
    "What the product is for, and what it is not for.": DESCRIPTIONS["goals"],
    "The Roles that use the product, and the ExternalSystems that act in its use cases.": DESCRIPTIONS["actors"],
    "The media that the product provides, through which its Actors reach it.": DESCRIPTIONS["channels"],
    "The media that the product provides, through which its Roles reach it.": DESCRIPTIONS["channels"],
    "The dimensions along which the product behaves differently, with their variants and groups.": DESCRIPTIONS["variations"],
    "The business rules, the requirements, and the facts of the whole product.": DESCRIPTIONS["normative"],
    "A business rule is a rule of the business that the product enforces, a requirement is what the product must do, and knowledge is a fact that it relies on but does not enforce.": DESCRIPTIONS["normative"],
    "The use cases of the product whose steps reach more than one context.": DESCRIPTIONS["journeys"],
    "The contexts of the product, each with its own model and its own language.": DESCRIPTIONS["contexts"],
    "What the channels of kind `ui` share: their foundations, their tokens, with the values of each channel, and their components.": DESCRIPTIONS["design ds"],
    "The shell of this channel and its interaction contexts, each a place where a person does a set of related tasks, with its anatomy.": DESCRIPTIONS["design channel"],
    "How the product works, apart from what it does: the design of its channels.": DESCRIPTIONS["design"],
    "The design of each channel of the product, a folder named by the channel, and the design system that the channels of kind `ui` share, `ds/`.": DESCRIPTIONS["design channels"],
    "How the product works, apart from what it does: the design system of its channels, and the design of each.": DESCRIPTIONS["design"],
    "The design of each channel of the product, a folder named by the channel.": DESCRIPTIONS["design channels"],
    "What the channels of kind `ui` share: their foundations, their tokens, with the values of each channel, and the components they share.": DESCRIPTIONS["design ds"],
    "The shell of this channel, its design system, and its interaction contexts, with its navigation map.": DESCRIPTIONS["design channel"],
    "The components of this channel, which its interaction contexts draw with those of the shared design system.": DESCRIPTIONS["design channel ds"],
}
# What `## Contents` says of the overview, which has no description of its own
OVERVIEW_SENTENCE: str = "The whole specification on one page, written from its files."

PASCAL: re.Pattern[str] = re.compile(r"[A-Z][A-Za-z0-9]*")
LOWER_KEBAB: re.Pattern[str] = re.compile(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*")
UPPER_KEBAB: re.Pattern[str] = re.compile(r"[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)*")
PLAIN_WORD: re.Pattern[str] = re.compile(r"[A-Z][a-z0-9]*")

STEP: re.Pattern[str] = re.compile(r"(\d+)\. (.*)")
REFERENCE_STEP: re.Pattern[str] = re.compile(r"\[(UC-[^\]]+)\] (.+)")
EXTENSION: re.Pattern[str] = re.compile(r"((?:\d+|\*)(?:[a-z]\d+)*[a-z])\. (.+)")
# A field, `name: type`; with nothing after the colon, or words only, when an inline ValueObject is under it
ATTRIBUTE: re.Pattern[str] = re.compile(r"([a-z][a-z0-9_]*)([?+*]?):(?: (.*))?")
# A built-in type at the start of the type of a field, or of the format of a simple type, e.g. `string(40)`, `image(2 MB)`, `one of `
BUILT_IN: re.Pattern[str] = re.compile(
    r"(?:(?:string|text)\(\d+\)|(?:image|file)\(\d+(?:\.\d+)? ?(?:KB|MB|GB)\)|integer|decimal|bool|datetime|date|time|duration|one of(?= \S))(?=$|[,;\s])"
)
# The link that a text starts with
FIRST_LABEL: re.Pattern[str] = re.compile(r"\[(`[^`\]]+`)\]")
# The links that a type starts with, one or several joined by `|`
LEADING_LABELS: re.Pattern[str] = re.compile(r"\[`[^`\]]+`\](?: \| \[`[^`\]]+`\])*")
TRANSITION: re.Pattern[str] = re.compile(r"([A-Z][A-Za-z0-9]*) -> ([A-Z][A-Za-z0-9]*)(?:: (.+))?")
# The lifecycle of an Entity, `transitions of status`, with the field it moves, and the name of that field of Entity in the MetaModel
TRANSITIONS_OF: re.Pattern[str] = re.compile(r"transitions of ([a-z_]+)")
LIFECYCLE: str = "transitions of <field>"
# A field computed by a rule, `computed by [Order-BR-1]` in the words after its type, with the label of the rule
COMPUTED_BY: re.Pattern[str] = re.compile(r"\bcomputed by \[([^\]`]+)\]")
# The bullet under a decision table that reads it by its first row; without it, rows that overlap give the same outcome
FIRST_ROW: str = "The first row that matches gives the outcome"
# The header of a column of a decision table: a condition, a field of an element, its path after the element, e.g. `` `lines.payment` of the [`Bill`] ``,
# or an outcome, the same after `→`
TABLE_HEAD: re.Pattern[str] = re.compile(r"(→ )?`([a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]*)*)` of the \[(`[^`\]]+`)\]")
# A cell of a decision table: `-` for any value; over a collection, `all`, `any`, or `none`, then values; otherwise values, or `not` before them
CELL_ANY: str = "-"
CELL_QUANTIFIED: re.Pattern[str] = re.compile(r"(all|any|none) (`[A-Za-z][A-Za-z0-9]*`(?: or `[A-Za-z][A-Za-z0-9]*`)*)")
CELL_VALUES: re.Pattern[str] = re.compile(r"(not )?(`[A-Za-z][A-Za-z0-9]*`(?: or `[A-Za-z][A-Za-z0-9]*`)*)")
# At most this many cases of a decision table are tried, the combinations of the values of its columns
MAX_CASES: int = 4096
# The `- outcomes:` sub-bullet of a step, its form, and one outcome in it: `new` or `deleted`, if it creates or deletes, a link to an Entity, then its
# field after a dot, or two or more in parentheses after a dot, then its state in backticks
SUB_BULLET: re.Pattern[str] = re.compile(r"\s+- (.*)")
OUTCOMES: re.Pattern[str] = re.compile(r"outcomes:(?: (.*))?")
OUTCOME: re.Pattern[str] = re.compile(
    r"(?:(new|deleted) )?\[`([^`\]]+)`\](?:\.([a-z][a-z0-9_]*)|\.\(([a-z][a-z0-9_]*(?:, [a-z][a-z0-9_]*)+)\))?(?: `([A-Za-z][A-Za-z0-9]*)`)?"
)
# A part of the scope of a grant: a link to a context, an EntityGroup, or an Entity, then a field of the Entity after a dot, or two or more in
# parentheses after a dot; and the scope, `all` or such parts separated by commas
ENTITY_REF: re.Pattern[str] = re.compile(r"\[`([^`\]]+)`\](?:\.([a-z][a-z0-9_]*)|\.\(([a-z][a-z0-9_]*(?:, [a-z][a-z0-9_]*)+)\))?")
ENTITY_REFS: re.Pattern[str] = re.compile(rf"all|{ENTITY_REF.pattern}(?:, {ENTITY_REF.pattern})*")
# The scope of a grant that covers every Entity of the product
ALL: str = "all"
OUTCOME_LIST: re.Pattern[str] = re.compile(rf"{OUTCOME.pattern}(?:, {OUTCOME.pattern})*")
# A word in backticks that is not a link, such as a state in "The [`Bill`] is `Paid`"
STATE_WORD: re.Pattern[str] = re.compile(r"(?<!\[)`([A-Za-z][A-Za-z0-9]*)`(?!\])")
# A condition on one field of an element (UseCase-BR-15): `all of`, `any of`, or `none of` before a path through a collection; the link of
# the element; the path of the field after a dot; `is`, `is not`, or, for a field of several values, `has` or `has no`; and its values in
# backticks joined by `or`, such as "[`Article`].available is `false`", "[`Staff`].permissions has no `Refund`", or
# "all of [`Bill`].lines.payment is `Paid`"
CONDITION: re.Pattern[str] = re.compile(
    r"(?:(all|any|none) of )?\[(`[^`\]]+`)\]\.([a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]*)*) (is not|is|has no|has) "
    r"(`[A-Za-z][A-Za-z0-9]*`(?: or `[A-Za-z][A-Za-z0-9]*`)*)"
)
# The field that scopes an item to a setting, a list of conditions that all hold (SpecificationItem-BR-14)
APPLIES_WHEN: str = "applies_when"
# The condition of a grant, in the form of a condition of `applies_when`; of a component, the situation that calls for it, plain text
WHEN: str = "when"
# A `when` of an agent rule that names no work, and one of a component that opens with always, or that is every situation, so that nothing could be
# picked by it
VAGUE_WHEN: frozenset[str] = frozenset({"always", "any change", "every change", "anything", "all"})
VAGUE_SITUATION: re.Pattern[str] = re.compile(r"always\b|(?:(?:in |on |at )?(?:any|every|all) (?:situations?|screens?|times?|changes?)|anything|all|(?:when |it is )?needed)$")
# The System, named in a step
SYSTEM: re.Pattern[str] = re.compile(r"\bSystem\b")
# The fields of a use case that name states
STATE_FIELDS: tuple[str, ...] = ("precondition", "success_guarantee", "minimal_guarantee")
# The field of a Context with the elements of its model that other contexts may link
EXPOSES: str = "exposes"
# A context that more than this many other contexts link is a foundation context, with diagrams of its own in the context map
FOUNDATION: int = 4
# The style of the arrows of mutually dependent contexts in the context map: red, which reads in a light theme and in a dark one
MUTUAL_STYLE: str = "stroke:#d73a49,stroke-width:2px"
# The field that scopes an item to variants, and the forms of a Variation: a variant, a sub-bullet of `variants`, with words if any; a
# group, a sub-bullet of `groups`, with the variants it lists; and one part of `applies_in`, a linked variation then its values in backticks
APPLIES_IN: str = "applies_in"
VARIANT: re.Pattern[str] = re.compile(r"([A-Z][A-Za-z0-9]*)(?:: (.+))?")
GROUP: re.Pattern[str] = re.compile(r"([A-Z][A-Za-z0-9]*): ([A-Z][A-Za-z0-9]*(?:, [A-Z][A-Za-z0-9]*)*)")
SCOPE: re.Pattern[str] = re.compile(r"\[`([^`\]]+)`\] (`[A-Za-z][A-Za-z0-9]*`(?:, `[A-Za-z][A-Za-z0-9]*`)*)")
SCOPE_VALUE: re.Pattern[str] = re.compile(r"`([A-Za-z][A-Za-z0-9]*)`")
# What `uspecs.py metamodel` prints for each kind of item to write: the elements of the MetaModel, with those they extend, and the parts of format.md, by their
# headings; every kind gets SpecificationItem and the parts of every item
MODEL_MAP: dict[str, tuple[list[str], list[str]]] = {
    "SpecificationsHub": (["SpecificationsHub", "Specification"], ["Root"]),
    "ProductSpecification": (["ProductSpecification"], ["Files"]),
    "Stakeholder": (["Stakeholder"], ["Items"]),
    "ExternalSpec": (["ExternalSpec", "Upstream"], ["Items"]),
    "ProductGoal": (["ProductGoal", "ProductNonGoal"], ["Items"]),
    "ProductNonGoal": (["ProductNonGoal", "ProductGoal"], ["Items"]),
    "Role": (["Role", "RoleGroup", "Channel"], ["Items"]),
    "RoleGroup": (["RoleGroup", "Role"], ["Items"]),
    "ExternalSystem": (["ExternalSystem", "Channel"], ["Items"]),
    "Channel": (["Channel", "ChannelGrant", "Role", "ExternalSystem"], ["Items"]),
    "Variation": (["Variation"], ["Variations"]),
    "Context": (["Context", "Model"], ["Files", "Model elements"]),
    "ModelElement": (["ModelElement", "Lookup", "EntityGroup", "Entity", "ValueObject", "Enum", "SimpleType", "Attribute", "Transition", "BuiltInTypes"], ["Model elements"]),
    "UseCase": (["UseCase", "Path", "Step", "ActionStep", "ReferenceStep", "Outcome", "UCRequirement", "EntityGrant", "Upstream"], ["Use cases", "Upstreams", "Settings"]),
    "BusinessRule": (["BusinessRule", "Upstream"], ["Items", "Settings"]),
    "ProductRequirement": (["ProductRequirement", "Upstream"], ["Items", "Settings"]),
    "AccessRule": (["AccessRule", "EntityGrant", "EntityGroup", "RoleGroup", "Upstream"], ["Items"]),
    "Knowledge": (["Knowledge", "Upstream"], ["Items"]),
    "Scenario": (["Scenario", "Feature", "Upstream"], ["Scenarios"]),
    "Feature": (["Feature", "Scenario"], ["Scenarios"]),
    "Review": (["Review", "Upstream"], ["Reviews"]),
    "Coverage": ([], ["Coverage"]),
    "Glossary": (["Glossary", "Term"], ["Glossary"]),
    "Term": (["Term", "Glossary"], ["Glossary"]),
    "ProductDesign": (["ProductDesign", "ChannelDesign", "UIChannelDesign", "DesignItem", "Channel", "InteractionDesignSystem"], ["Files", "Design"]),
    "ChannelDesign": (["ChannelDesign", "UIChannelDesign", "InteractionDesignSystem", "InteractionContext"], ["Design"]),
    "UIChannelDesign": (["UIChannelDesign", "ChannelDesign", "UIDesignSystem", "UIInteractionContext"], ["Design"]),
    "InteractionDesignSystem": (["InteractionDesignSystem", "UIDesignSystem", "HTMLDesignSystem", "Token", "InteractionDesignComponent", "DesignItem"], ["Design"]),
    "HTMLDesignSystem": (["HTMLDesignSystem", "UIDesignSystem", "InteractionDesignSystem", "Token", "HTMLComponent"], ["Design"]),
    "HTMLComponent": (["HTMLComponent", "UIComponent", "InteractionDesignComponent", "DesignItem", "HTMLDesignSystem", "Upstream"], ["Design"]),
    "HTMLInteractionContext": (["HTMLInteractionContext", "UIInteractionContext", "InteractionContext", "Part", "DesignItem", "HTMLComponent", "Upstream"], ["Design"]),
    "Deliverable": (["Deliverable", "ProductDeliverables"], ["Root", "Deliverables"]),
    "ProductDeliverables": (["ProductDeliverables", "Deliverable"], ["Deliverables"]),
    "ProjectSpecification": (["ProjectSpecification", "Subsystem", "Issue"], ["Root", "Project specification"]),
    "Subsystem": (["Subsystem", "ProjectSpecification"], ["Project specification"]),
    "Issue": (["Issue", "ProjectSpecification"], ["Project specification"]),
    "LibrarySpecification": (["LibrarySpecification", "RuleSet", "Specification"], ["Library"]),
    "RuleSet": (["RuleSet", "AgentRule", "LibrarySpecification"], ["Library"]),
    "ProductSpecRule": (["ProductSpecRule", "AgentRule", "RuleSet"], ["Library"]),
    "ProjectSpecRule": (["ProjectSpecRule", "AgentRule", "RuleSet"], ["Library"]),
    "CodeRule": (["CodeRule", "AgentRule", "RuleSet"], ["Library"]),
}
MODEL_COMMON: tuple[list[str], list[str]] = (["SpecificationItem", "Grouped", "Group"], ["_index.md", "Links"])
