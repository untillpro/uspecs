# Format: Design

The design of the channels: the design system that they share, and the shell and the interaction contexts of each channel. See the [format](../format.md) for the other parts.

## Design

How the product works, apart from what it does, is `design/`, after the folders of the PRD ([Design](../metamodel/Design.md)), and the PRD links nothing of it ([Design-BR-1](../metamodel/Design.md#design-br-1-the-prd-links-no-design)). It holds the design system that the channels share, `ds/`, and `channels/`, a folder per channel, named by the ID of a Channel of kind `ui` ([ChannelDesign-BR-1](../metamodel/ChannelDesign.md#channeldesign-br-1-named-by-its-channel)), with its own design system, `ds/`, and its interaction contexts, `ic/` ([UIDesign](../metamodel/UIDesign.md)); each Channel says its `kind`, `ui`, `api`, or `cli`, and only `ui` has a design yet. In a workspace, the shared design system may be one of the [Library](hub.md#library), which the product names once, `- ds: <name>` in the body of `design/_index.md`, and the product then has no `ds/`, as the products of the example do with `shop` ([Design-BR-2](../metamodel/Design.md#design-br-2-it-names-a-design-system-of-the-library-once)). See the [example](../examples/shop/specs/products/ordering/design/_index.md).

```text
design/
  _index.md                 what it holds, `- ds: <name>` when it names a design system of the Library, and `## Contents`
  ds/                       the shared design system, unless the product names one of the Library
    _index.md               the foundations as its body, after the sentence of what it holds, and `## Contents`
    assets.css              optional: the fonts and the images of its components, embedded as data URIs, or a font linked where it is published, and the names of the icons
    tokens.resolver.json    the Tokens, with a profile per channel of kind `ui`
    tokens.css              written by the checker
    components.css          written by the checker from the parts in components/: the styles of its components
    components.js           written by the checker from the parts in components/: the custom elements of its components, a classic script
    components/
      _index.md             index of the Components
      _shared.css           optional: the styles that its components share
      _shared.js            optional: what the scripts of its components share, such as helpers
      PrimaryButton.md      a DesignComponent that the channels share
      PrimaryButton.css     its styles, by its tag, from the tokens only, if it has any
      PrimaryButton.js      its custom element
    .specshub/              written by the checker from the skill, and never read: anatomy.css and anatomy.js, the viewer that the pages link
  channels/
    _index.md               what it holds, and `## Contents`
    TableQR/
      _index.md             index: the navigation map, its design system, its interaction contexts, and the Shell
      index.html            written by the checker: the navigation map of the channel
      Shell.md              the Shell
      ds/                   the design system of the channel, optional
        _index.md           what it holds, and `## Contents`
        assets.css          optional, as in the shared one
        components.css      written by the checker from the parts in components/: the styles of its components
        components.js       written by the checker from the parts in components/: the custom elements of its components, which load after the shared ones
        components/
          _index.md         index of the Components
          BillLines.md      a DesignComponent of the channel
          BillLines.css     its styles
          BillLines.js      its custom element
      ic/
        _index.md           index of the interaction contexts, each with its anatomy
        Bill.md             an InteractionContext
        Bill.html           written by the checker: its anatomy
```

- A DesignItem, a Shell, an InteractionContext, or a DesignComponent, is named by a PascalCase ID, linked by its qualified ID in backticks, its channel or `ds`, then `/` and its ID, e.g. `` [`TableQR/Bill`] ``, `` [`TableQR/BillLines`] ``, `` [`ds/PrimaryButton`] ``; the shell, the interaction contexts, and the components of a channel share its namespace, so the component of its frame is `Frame`; its upstreams are the Origins it comes from ([DesignItem](../metamodel/DesignItem.md))
- A DesignComponent is in the design system of the one channel that draws it, or in the shared one when it is of a role that two or more channels have ([DesignComponent-BR-3](../metamodel/DesignComponent.md#designcomponent-br-3-in-the-design-system-it-belongs-to)); it says what it is in its description, the first half of the tip of each part that places it, and its `tag`, the name of its custom element in backticks ([DesignComponent-BR-1](../metamodel/DesignComponent.md#designcomponent-br-1-its-tag)), which starts with a short name of its channel, the same for all its components, e.g. `tqr-`, and with none for a shared one ([DesignComponent-BR-2](../metamodel/DesignComponent.md#designcomponent-br-2-its-tag-names-its-channel)); `uses` names the components that its script draws inside it, such as a button that it places ([DesignComponent-BR-4](../metamodel/DesignComponent.md#designcomponent-br-4-the-components-it-draws)):

  ```markdown
  # BillLines: Bill lines

  The lines of a bill, each article with its quantity, its price, and how many of its pieces are paid.

  - upstreams: [ProductManagement]
  - status: proposed
  - tag: `tqr-bill-lines`
  ```

- The styles and the script of a component are its parts, beside its file and named as it, `BillLines.css` and `BillLines.js`, and what its components share is in `_shared.css` and `_shared.js` of `components/`; the author edits the parts, and the checker writes from them the bundles that the pages load, `components.css` and `components.js`, `_shared` first, then each component by its name, never edited by hand ([DesignSystem-BR-6](../metamodel/DesignSystem.md#designsystem-br-6-the-bundles-written-from-the-parts)); the style part of a component selects it by its tag, and a shared component only inside it, `_shared.css` the components of its design system alike, and each takes every colour and size from the tokens, `var(--…)` ([DesignSystem-BR-1](../metamodel/DesignSystem.md#designsystem-br-1-styles-from-the-tokens)); the script part of a component defines its custom element, and `_shared.js` none: a part is a piece of the one function that `components.js` wraps around them, with no wrapper of its own and no `import` or `export`, so that a page opened from a file loads it, and the scripts of a channel load after the shared one and may use what it defines ([DesignSystem-BR-2](../metamodel/DesignSystem.md#designsystem-br-2-a-custom-element-per-component)); the tokens, in the shared design system only, are a resolver document of the Design Tokens Format, with a profile per channel, and the themes and the layouts that the shells name, see [Token](../metamodel/Token.md); `assets.css` names the glyphs of an icon font, `--icon-<name>` with its code point, and a drawing or a script draws an icon by its name, `icon="plus"` ([DesignSystem-BR-4](../metamodel/DesignSystem.md#designsystem-br-4-icons-by-their-names))
- The Shell says the layout and the navigation of its channel in its description, the component of its frame, and where the channel starts, a sub-bullet per interaction context, with `, when` and its condition ([Shell-BR-1](../metamodel/Shell.md#shell-br-1-where-the-channel-starts)); with no `start` while that place is not designed, its description names it; `themes` names its themes, e.g. `light, dark`, and `layouts` its layouts by the kind of device or by a range of widths, e.g. `tablet, phone`, the first of each its default, contexts of the tokens ([Shell-BR-3](../metamodel/Shell.md#shell-br-3-its-themes-and-its-layouts-are-in-the-tokens)); the style part of a component arranges it per layout by `[data-layout="phone"]`, so that an interaction context has one drawing, or several named ones:

  ```markdown
  # Shell

  One column on the guest's phone: the venue and the table at the top, the interaction context in the middle, and the button of the bill at the bottom.

  - upstreams: [ProductManagement]
  - status: proposed
  - component: [`TableQR/Frame`]
  - start:
    - [`TableQR/Menu`], when the guest scans the QR code on the table
  - themes: light, dark
  ```

- An InteractionContext, a file of `ic/` of its channel, has the steps of use cases done in it, `supports`, the interaction contexts it leads to, `leads_to`, then `## Drawing`, one `html` block of the custom elements of the design system of its channel and of the shared one, with example content, in the component of the shell ([Shell-BR-2](../metamodel/Shell.md#shell-br-2-its-component-frames-each-interaction-context)), or, for a place that shows otherwise in some situations, a named drawing for each, two or more, a `###` with its name and its `html` block, the first the one its page opens at ([InteractionContext-BR-6](../metamodel/InteractionContext.md#interactioncontext-br-6-one-drawing-or-several-named-ones)); its drawings show the text of the product as the product shows it; then `## Parts`, a Part per component that the drawings use, but the shell's: the component, what it does, its steps, and `; shows ` and the fields it shows ([InteractionContext](../metamodel/InteractionContext.md), [Part](../metamodel/Part.md)); it has no script of its own:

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
  - [`ds/PrimaryButton`]: pays the full outstanding amount, [UC-TAB-3-2]
  ````

- The checker writes `tokens.css` from the tokens ([DesignSystem-BR-3](../metamodel/DesignSystem.md#designsystem-br-3-tokenscss-written-from-the-tokens)), the viewer of the anatomy from the skill, `design/ds/.specshub/anatomy.css` and `anatomy.js`, which it never reads, see [Overview](product.md#overview), and in the folder of each channel, the anatomy of each interaction context, `ic/<ID>.html`, its drawing with each part named under the mouse, and a switch of the drawing, of the theme, and of the layout when it has several, a named drawing opened by its name after `#`, e.g. `Bill.html#Open`, and `index.html`, the navigation map; the pages open from a file, with no server, and load the shared design system, then the one of the channel, then the viewer, by relative paths ([UIDesign-BR-2](../metamodel/UIDesign.md#uidesign-br-2-the-anatomy-written-from-the-files))
