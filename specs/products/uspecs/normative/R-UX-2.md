# R-UX-2: The look of the design system

The design system of uspecsui, the stylesheet `src/uspecsui.css` and the line icons of `src/icons.rs`, is the one source of its look: its tokens, its two looks, Warm and Code editor, each light or dark, its kind tiles, and its line icons. Its tokens are those of the design of this specification, in the design system `uspecs` of the Library, which the design of the window names, and which `scripts/tokens.mjs` writes into the stylesheet.

- upstreams:
  - [G-5]
  - [USPECSUI]
    - part: README.md, The look of its design system; src/uspecsui.css; src/icons.rs; scripts/tokens.mjs
- status: approved
- channels: [`Window`]

Every item is marked by its kind tile, before its ID in mono, in every row, tab, and link; a status is always a word and a colour, but in the tree, where it is a dot in that colour, the word its tooltip; the folders of a product have icons of their own. The layout of the app has no colour or face of its own.

[G-5]: ../goals/G-5.md
[USPECSUI]: ../origins/USPECSUI.md
[`Window`]: ../channels/Window.md
