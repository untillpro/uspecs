# Format: Design

The design of the channels: the design systems they draw with, and the design of each channel, with its interaction contexts. See the [format](../format.md) for the other parts.

## Design

How the product works, apart from what it does, is `design/`, after the folders of the PRD ([ProductDesign](../metamodel/ProductDesign.md)), and the PRD links nothing of it ([ProductDesign-BR-1](../metamodel/ProductDesign.md#productdesign-br-1-the-prd-links-no-design)). It holds the design systems of the product, a folder each in `ds/`, `ds/<name>/`, and `channels/`, a folder per channel that has a design, named by the ID of its Channel ([ChannelDesign-BR-1](../metamodel/ChannelDesign.md#channeldesign-br-1-its-folder-is-named-by-the-id-of-its-channel)), flat, whatever the groups of the channels. In a hub, the product may also take design systems of the [Library](hub.md#library), which it lists in the body of `design/_index.md`, `- ds: <name>, <name>`, as the products of the example do with `shop`; its own are its folders, listed nowhere; a name names one design system, of the product or of the Library, and no channel ([ProductDesign-BR-2](../metamodel/ProductDesign.md#productdesign-br-2-ds-names-the-design-systems-of-the-library-that-it-takes), [ProductDesign-BR-3](../metamodel/ProductDesign.md#productdesign-br-3-the-name-of-a-design-system-is-that-of-no-other-and-of-no-channel)). See the [example](../examples/shop/specs/products/ordering/design/_index.md).

```text
design/
  _index.md                 what it holds, `- ds: <name>, <name>` when it takes design systems of the Library, and `## Contents`
  ds/                       no index of its own
    web/                    a design system of the product, an HTMLDesignSystem
      _index.md             what it holds, `- type: HTMLDesignSystem`, its themes, its layouts, and its frame, if any, the foundations as its body, and `## Contents`
      assets.css            optional: the fonts and the images of its components, embedded as data URIs, or a font linked where it is published, and the names of the icons
      tokens.resolver.json  the Tokens, with a profile per channel that draws with it
      tokens.css            written by the checker
      components.css        written by the checker from the parts in components/: the styles of its components
      components.js         written by the checker from the parts in components/: the custom elements of its components, a classic script
      components/
        _index.md           index of the Components
        _shared.css         optional: the styles that its components share
        _shared.js          optional: what the scripts of its components share, such as helpers
        PrimaryButton.md    an HTMLComponent
        PrimaryButton.css   its styles, by its tag, from the tokens only, if it has any
        PrimaryButton.js    its custom element
      .anatomy/            written by the checker from the skill, and never read: anatomy.css and anatomy.js, the viewer that the pages link
  channels/
    _index.md               what it holds, then the channels that have a design, in the groups of `channels/_index.md`, written by the checker
    TableQR/
      _index.md             what the channel is and how it shows, `- type: UIChannelDesign`, `- ds: web`, `- themes:` and `- layouts:`, if not all of the design system, `- start:`, and `## Contents`
      index.html            written by the checker: the navigation map of the channel
      ds/                   the extension of its design system, optional
        _index.md           what it holds, its frame, if any, and `## Contents`
        assets.css          optional, as in a design system
        components.css      written by the checker from the parts in components/: the styles of its components
        components.js       written by the checker from the parts in components/: the custom elements of its components, which load after those of the design system
        components/
          _index.md         index of the Components
          BillLines.md      an HTMLComponent of the channel
          BillLines.css     its styles
          BillLines.js      its custom element
      ic/
        _index.md           index of the interaction contexts, each with its anatomy
        Bill.md             an HTMLInteractionContext
        Bill.html           written by the checker: its anatomy
```

## Typed by class

The design is typed by class: the MetaModel has an abstract element for what every medium shares, e.g. [ChannelDesign](../metamodel/ChannelDesign.md), [InteractionDesignSystem](../metamodel/InteractionDesignSystem.md), [InteractionDesignComponent](../metamodel/InteractionDesignComponent.md), and [InteractionContext](../metamodel/InteractionContext.md), and concrete classes that extend them for one medium, today a UI drawn in HTML: [UIChannelDesign](../metamodel/UIChannelDesign.md), [HTMLDesignSystem](../metamodel/HTMLDesignSystem.md), [HTMLComponent](../metamodel/HTMLComponent.md), and [HTMLInteractionContext](../metamodel/HTMLInteractionContext.md). A medium of its own, such as an API, gets its own classes, and a channel with no class for its medium has no design yet.

- The `_index.md` of each channel design and of each design system, of the product or of the Library, says its class in `- type:`, after its description, and nowhere else: a concrete class of the MetaModel that extends ChannelDesign, or InteractionDesignSystem; an unknown class, an abstract one, or one of the wrong base is an error ([BR-24](../rules/BR-24.md))
- A channel design names the one design system it draws with, `- ds: <name>`, of a class that fits its own, e.g. a [UIDesignSystem](../metamodel/UIDesignSystem.md) for a UIChannelDesign ([ChannelDesign-BR-2](../metamodel/ChannelDesign.md#channeldesign-br-2-ds-names-one-design-system-that-fits-it)); its `ds/` extends it, with more components, and the frame of a UI channel, of its class, with no `type` and no tokens of its own ([ChannelDesign-BR-4](../metamodel/ChannelDesign.md#channeldesign-br-4-its-extension-extends-one-design-system))
- The class of the items is never written: a component is of the class that its design system holds, e.g. an HTMLComponent in an HTMLDesignSystem, and an interaction context of the class that the design system of its channel supports, e.g. an HTMLInteractionContext, `supports` of the design system in the MetaModel; a drawing draws with the components of the design system of its channel and of its extension alone

```markdown
# TableQR

One column on the guest's phone: the venue and the table at the top, the interaction context in the middle, and the button of the bill at the bottom, which opens the bill from anywhere.

- type: UIChannelDesign
- ds: shop
- start:
  - [`TableQR/Menu`], when the guest scans the QR code on the table
```

## Items

- A DesignItem, an interaction context or a component, is named by a PascalCase ID, linked by its qualified ID in backticks, its channel or the name of its design system, then `/` and its ID, e.g. `` [`TableQR/Bill`] ``, `` [`TableQR/BillLines`] ``, `` [`shop/PrimaryButton`] ``; the interaction contexts of a channel and the components of its extension share its namespace, so the component of its frame is `Frame`; its upstreams are the Origins it comes from ([DesignItem](../metamodel/DesignItem.md))
- A component is in the extension of the one channel that draws it, or in a design system when it is of a role that two or more channels have ([InteractionDesignComponent-BR-1](../metamodel/InteractionDesignComponent.md#interactiondesigncomponent-br-1-a-component-of-one-channel-is-in-its-extension-a-shared-one-in-the-design-system)); it says what it is in its description, opening with what it is ([InteractionDesignComponent-BR-2](../metamodel/InteractionDesignComponent.md#interactiondesigncomponent-br-2-it-opens-with-what-it-is)), its `when`, the situation that calls for it, plain text on one line, never the same as that of another component that its channel can draw with ([InteractionDesignComponent-BR-3](../metamodel/InteractionDesignComponent.md#interactiondesigncomponent-br-3-it-says-when-to-choose-it)), which the index of `components/` shows in its column When, so that a component is picked from the index alone ([InteractionDesignComponent-BR-4](../metamodel/InteractionDesignComponent.md#interactiondesigncomponent-br-4-its-when-is-enough-to-choose-by)), and an HTMLComponent its `tag`, the name of its custom element in backticks ([HTMLComponent-BR-1](../metamodel/HTMLComponent.md#htmlcomponent-br-1-its-tag-is-the-name-of-a-custom-element-and-unique)), which starts with a short name of its channel, the same for all the components of an extension, e.g. `tqr-`, and with none in a design system ([HTMLComponent-BR-2](../metamodel/HTMLComponent.md#htmlcomponent-br-2-the-tag-of-a-component-of-an-extension-starts-with-the-short-name-of-its-channel)); `uses` names the components that its script draws inside it, such as a button that it places ([HTMLComponent-BR-3](../metamodel/HTMLComponent.md#htmlcomponent-br-3-uses-names-the-components-that-its-script-draws)):

  ```markdown
  # BillLines: Bill lines

  The lines of a bill, each article with its quantity, its price, and how many of its pieces are paid.

  - upstreams: [ProductManagement]
  - status: proposed
  - when: the guest checks what the table ordered, and what of it is still to pay
  - tag: `tqr-bill-lines`
  ```

- The styles and the script of a component are its parts, beside its file and named as it, `BillLines.css` and `BillLines.js`, and what its components share is in `_shared.css` and `_shared.js` of `components/`; the author edits the parts, and the checker writes from them the bundles that the pages load, `components.css` and `components.js`, `_shared` first, then each component by its name, never edited by hand ([HTMLDesignSystem-BR-5](../metamodel/HTMLDesignSystem.md#htmldesignsystem-br-5-the-bundles-are-written-from-the-parts)); the style part of a component selects it by its tag, and a component of the design system only inside it, `_shared.css` the components of its design system alike, and each takes every colour and size from the tokens, `var(--…)` ([HTMLDesignSystem-BR-1](../metamodel/HTMLDesignSystem.md#htmldesignsystem-br-1-a-style-selects-its-component-by-its-tag-and-takes-every-colour-and-size-from-the-tokens)); the script part of a component defines its custom element, and `_shared.js` none: a part is a piece of the one function that `components.js` wraps around them, with no wrapper of its own and no `import` or `export`, so that a page opened from a file loads it, and the scripts of an extension load after those of the design system and may use what it defines ([HTMLDesignSystem-BR-2](../metamodel/HTMLDesignSystem.md#htmldesignsystem-br-2-each-component-defines-its-custom-element-once)); `assets.css` names the glyphs of an icon font, `--icon-<name>` with its code point, and a drawing or a script draws an icon by its name, `icon="plus"` ([HTMLDesignSystem-BR-4](../metamodel/HTMLDesignSystem.md#htmldesignsystem-br-4-an-icon-is-drawn-by-a-name-of-its-assets))
- The tokens are in the design system alone, a resolver document of the Design Tokens Format, with a profile per UI channel that draws with it, see [Token](../metamodel/Token.md); a UI design system names its themes, `- themes: light, dark`, and its layouts by the kind of device or by a range of widths, `- layouts: tablet, phone`, the first of each its default, contexts of the tokens, a layout with the size of its screen after its name, if it has one, `<width>x<height>` in CSS pixels, e.g. `- layouts: phone 390x844, tablet 820x1180`, at which the drawings of the interaction contexts, the pages of their anatomy, and the frame of a channel drawn alone, empty, are drawn inside the plain outline of a device, one look for any layout, and never a component drawn alone; a UI channel design offers the themes and the layouts of its design system it names, `- themes: light` and `- layouts: tablet, phone`, names without sizes, its drawings opening in the first of each, or all of them with none ([UIChannelDesign-BR-2](../metamodel/UIChannelDesign.md#uichanneldesign-br-2-it-offers-themes-and-layouts-of-its-design-system)) ([UIDesignSystem-BR-2](../metamodel/UIDesignSystem.md#uidesignsystem-br-2-its-themes-and-its-layouts-are-in-the-tokens)); the style part of a component arranges it per layout by `[data-layout="phone"]`, so that an interaction context has one drawing, or several named ones
- The frame of a UI channel, what stays around its interaction contexts, is a component named once, `- frame:` of the design system it draws with or of its extension, a component of the one that names it, and each drawing of the channel is that one element, with the rest inside it ([UIDesignSystem-BR-1](../metamodel/UIDesignSystem.md#uidesignsystem-br-1-its-frame-frames-each-interaction-context)); a channel design says the layout and the navigation of its channel in its description, and where the channel starts, a sub-bullet per interaction context, with `, when` and its condition ([ChannelDesign-BR-3](../metamodel/ChannelDesign.md#channeldesign-br-3-it-says-where-its-channel-starts-in-start-or-in-its-description)); with no `start` while that place is not designed, its description names it
- An interaction context, a file of `ic/` of its channel, has the steps of use cases done in it, `supports`, the interaction contexts it leads to, `leads_to`, and is named in full ([InteractionContext](../metamodel/InteractionContext.md)); an HTMLInteractionContext has then `## Drawing`, one `html` block of the custom elements of the design system of its channel and of its extension, with example content, in the frame of the channel ([HTMLInteractionContext-BR-1](../metamodel/HTMLInteractionContext.md#htmlinteractioncontext-br-1-its-drawings-use-only-components-of-its-design-system)), or, for a place that shows otherwise in some situations, a named drawing for each, two or more, a `###` with its name and its `html` block, the first the one its page opens at ([HTMLInteractionContext-BR-3](../metamodel/HTMLInteractionContext.md#htmlinteractioncontext-br-3-it-has-one-drawing-or-several-named-ones)); its drawings show the text of the product as the product shows it; then `## Parts`, a Part per component that the drawings use, but the frame: the component, what it does, its steps, and `; shows ` and the fields it shows ([HTMLInteractionContext-BR-2](../metamodel/HTMLInteractionContext.md#htmlinteractioncontext-br-2-it-has-a-part-for-each-component-that-its-drawings-use), [Part](../metamodel/Part.md)); it has no script of its own:

  ````markdown
  # Bill

  Where the guest reads the bill of the table, live from the POS, adds a tip, and pays what is outstanding.

  - upstreams: [ProductManagement]
  - status: proposed
  - supports: [UC-TAB-2-1], [UC-TAB-2-2], [UC-TAB-3-2], [UC-TAB-3-3]
  - leads_to: [`TableQR/Menu`]

  ## Drawing

  ### Open

  ```html
  <tqr-frame venue="Café Lumen" table="12">
    <tqr-bill-lines lines="Flat white | 2 | 6.80 | " total="6.80" paid="0.00" outstanding="6.80"></tqr-bill-lines>
    <primary-button label="Pay 6.80"></primary-button>
  </tqr-frame>
  ```

  ### Partly paid by another guest

  ```html
  <tqr-frame venue="Café Lumen" table="12">
    <tqr-bill-lines lines="Flat white | 2 | 6.80 | 1 of 2 paid" total="6.80" paid="3.40" outstanding="3.40"></tqr-bill-lines>
    <primary-button label="Pay 3.40"></primary-button>
  </tqr-frame>
  ```

  ## Parts

  - [`TableQR/BillLines`]: the bill of the table, read live from the POS, [UC-TAB-2-2]; shows [`BillLine`].(article, quantity, price, paid_pieces)
  - [`shop/PrimaryButton`]: pays the full outstanding amount, [UC-TAB-3-2]
  ````

## Written by the checker

- `design/channels/_index.md`: below what its author writes, the channels that have a design, in the groups of `channels/_index.md`, a table each, its columns Channel, Type, and Design systems, the one it draws with, and `extended` when it has an extension
- `tokens.css` of each design system, from its tokens ([HTMLDesignSystem-BR-3](../metamodel/HTMLDesignSystem.md#htmldesignsystem-br-3-tokenscss-is-written-from-the-tokens)); the viewer of the anatomy from the skill, `.anatomy/anatomy.css` and `anatomy.js` of each design system that a UI channel draws with, which it never reads, see [Overview](product.md#overview); and in the folder of each UI channel, the anatomy of each interaction context, `ic/<ID>.html`, its drawing with each part named under the mouse, and a switch of the drawing, of the theme, and of the layout when it has several, opening in the layout of the channel, the drawing inside the outline of a device at the size of the layout when it gives one, a named drawing opened by its name after `#`, e.g. `Bill.html#Open`, and `index.html`, the navigation map; the pages open from a file, with no server, and load the design system of the channel, then its extension, then the viewer, by relative paths ([UIChannelDesign-BR-1](../metamodel/UIChannelDesign.md#uichanneldesign-br-1-its-anatomy-is-written-by-the-checker-from-the-files))
