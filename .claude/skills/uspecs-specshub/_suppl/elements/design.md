# Elements: Design

The design of the channels: the design, its interaction contexts, components, parts, design systems, and tokens. See the [elements](README.md) for how they are compared.

## Design

The design of the channels, in `design/`: the elements below, from the [sources of the design](../industry/README.md), Constantine, IFML, Frost, and the DTCG. The terms are in the [glossary](../industry/glossary.md#terms-of-the-design).

### Definitions in the industry

- **Cockburn** and **Larman**: the use cases keep the user interface out, and the design of the user interface follows from them, as one of the spokes of Cockburn's hub and spoke
- **Constantine**: usage-centered design goes from the task cases, essential use cases, to a content model, the interaction contexts with their tools and materials, and a navigation map, then to the visual and interaction scheme
- **IFML**: a model of the front end, platform independent, bound to the domain model, and apart from layout, style, and look

### Differences with our approach

- **Where it lives**
  - Ours: in the specification of the product, `design/`, next to the PRD, which links nothing of it
  - Constantine and IFML: models of their own, apart from the requirements; IFML links a use case only through its actor, in its UML profile
- **What it holds**
  - Ours: the structure, the interaction contexts and their parts, and the look, the tokens and the styles of the components, in one place
  - IFML: the structure and the flows only; Frost: the look and the components, documented in a pattern library

### Caveats

1. Only a UI drawn in HTML has classes of design yet, UIChannelDesign, HTMLDesignSystem, HTMLComponent, and HTMLInteractionContext: an API and a command line will extend the abstract ones with their own
2. The technical design, such as the database, has no folder yet; `design/tech/` is kept for it

## InteractionContext

### Definitions in the industry

- **Constantine**: "an interaction context; a portion of a user interface within which a user can interact with a system; for example, a screen, dialog box, window, or the like"; "Each interaction context becomes a page, screen, dialogue, or other part of the actual user interface"
- **IFML**: the ViewContainer, "an element of the interface that aggregates other ViewContainers and/or ViewElements displaying content", which may be landmark, XOR, and default
- **Frost**: the page, a template with "real representative content in place"

### Differences with our approach

- **What it links**
  - Ours: the steps of use cases it supports, `supports`, and the fields its parts show, as links that the checker checks
  - Constantine: the task cases and the steps of a narrative, which a tool "would enable the designer to move between"; IFML: the domain model through its bindings, and no use case
- **Its drawing**
  - Ours: HTML of the components of the design system, with example content, which the anatomy draws; a named drawing for each situation in which the place shows otherwise, one shown at a time
  - Constantine: an abstract prototype, with no look; IFML: no drawing; Frost: the page, with real content
- **Nesting**
  - Ours: flat, one place per file, in one channel; its named drawings are of the same place, with one list of parts
  - IFML: view containers nest, and XOR containers show one of their children at a time

### Caveats

1. The name is long, and "context" alone names a bounded Context of the product; it is always written in full, InteractionContext-BR-3
2. A screen that shows two places side by side, on a tablet, and one at a time on a phone, is two interaction contexts, which the drawing cannot show side by side

## Frame and start

### Definitions in the industry

- **Constantine**: no frame of its own; the navigation architecture and the visual and interaction scheme, "a sort of abstract style guide", say what holds the contexts together
- **IFML**: the top view container of an application, often an XOR container whose default child is where it starts; the standard marks no start
- **Frost**: the template, "page-level objects that place components into a layout"

### Differences with our approach

- **Where it starts**
  - Ours: `start` of the channel design, the interaction contexts where the channel starts, each with its condition
  - IFML: the default child of an XOR container; Constantine: the navigation map, with no start of its own
- **Its themes and its layouts**
  - Ours: `themes` and `layouts`, named by the design system, contexts of its tokens; one drawing per interaction context, which the styles of its components arrange per layout by an attribute of the page, set by the kind of device or by a range of widths, which the page switches, not by the width of its window
  - IFML: the Context of the interface, whose dimensions Device and Position configure it at run time; Constantine: one content model, which the visual and interaction scheme renders per platform

### Caveats

1. The frame is one component, `frame` of the design system or of the extension of the channel, which every drawing of the channel wraps; a channel with two frames, such as a modal one, has none of its own yet
2. A layout that differs in its flow, not only in its arrangement, such as a quantity asked by a long press where a numpad is missing, is said in the words of the parts, not drawn

## Component

### Definitions in the industry

- **Frost**: the atom, the molecule, and the organism, by size; atoms are "basic HTML elements like form labels, inputs, buttons, and others that can't be broken down any further without ceasing to be functional"
- **IFML**: the ViewComponent, "an element of the user interface that displays content or accepts input"
- **Constantine**: the abstract tool and material, "one of a standard set of abstract tools and materials"

### Differences with our approach

- **Its rank**
  - Ours: one kind, whatever its size
  - Frost: three ranks, which he says are not rigid
- **Where it is drawn**
  - Ours: a custom element defined in its script part, `<Name>.js` beside its file, styled from the tokens in its style part, `<Name>.css`; the checker bundles the parts of a design system into `components.js` and `components.css`
  - The sources: no form of their own; Frost's pattern library shows each pattern with its code

### Caveats

1. Lineage, which patterns a pattern holds and where it is used, as Frost's pattern library shows it, is not written: the drawings of the interaction contexts say where a component is used

## Part

### Definitions in the industry

- **IFML**: the ViewComponentPart, which "may not live outside the context of a ViewComponent", and the binding of a component to the domain, "DataBinding represents the binding of the system with an instance of an element of the DomainModel"
- **Constantine**: the tools and materials of an interaction context, the materials named after "the object, class, data element, or the like being represented"

### Differences with our approach

- **What it says**
  - Ours: a component placed in an interaction context, what it does there, the steps it does, and the fields it shows
  - IFML: the bindings of a component, with a query and the attributes shown; no step of a use case

### Caveats

1. A part says which fields it shows, not how many records or in which order: a list that the product filters or sorts says it in words

## InteractionDesignSystem

### Definitions in the industry

- **Frost**: no definition of his own; "The cornerstones of good design systems are style guides, which document and organize design materials while providing guidelines, usage, and guardrails"
- **DTCG**: "Design tokens are indivisible pieces of a design system such as colors, spacing, typography scale."

### Differences with our approach

- **What it holds**
  - Ours: the foundations in words, the tokens, the styles, and the custom elements of the components, of a class, e.g. HTMLDesignSystem, which the channels that name it share; a product may have several, and take some of the Library; each channel extends the one it names with the components that it alone draws
  - Frost: a style guide and a pattern library, maintained as a product of its own
- **Shared or per channel**
  - Ours: a component of one channel is in the extension of that channel, and one of a role that two or more channels have, such as a button, in their design system, styled by the profile of each
  - Frost: the pattern library is shared, and its patterns go from atoms to templates; one per product family is common in practice, with no rule for where a pattern of one app goes

### Caveats

1. A product whose channels share no code may share few components: what its channels share is the tokens, and the components of a role they all have, drawn with the values of each

## Token

### Definitions in the industry

- **DTCG**: "The single source of truth to name and store a design decision, distributed so teams can use it across design tools and coding languages."; its format: "A (Design) Token is information associated with a human readable name, at minimum a name/value pair."
- **Frost**: none in the book; his post of 2013 counted colour palettes and fonts as atoms

### Differences with our approach

- **Its values per channel**
  - Ours: a profile per UI channel that draws with the design system, a context of the modifier `profile` of the Resolver module, and a context per theme and per layout of the modifiers `theme` and `layout`, in one bundled file
  - DTCG: the Resolver module, with sets and modifiers in any number; a value per mode on the token itself was proposed twice and not adopted
- **A theme per channel**
  - Ours: a value of a theme holds in every channel that has that theme; two channels whose dark values differ would need contexts of their own
  - DTCG: modifiers are orthogonal by design, and a context may list several sources, e.g. a light high-contrast one

### Caveats

1. The tools that write CSS from tokens, such as Style Dictionary, do not read the Resolver module yet; the checker writes `tokens.css` itself
2. The format does not say whether a later context keeps the `$description` of a token it redeclares; a profile gives `$value` only, and the base keeps the rest
