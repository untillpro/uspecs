# DesignSystem

A design system of the Library, a folder of `design-systems/`, which a product takes by `- ds:` of its design: its foundations, its tokens, and its components, each a file of its `components/`; not a design system of a product, which is a [`Group`] of its design, nor a [`Component`] of the code of a project.

- status: approved
- type: Entity
- identity: its name, within the Library
- owner: [`Library`]
- fields:
  - name: string(255), the name of its folder, e.g. `brand`
  - description: text(2000), what its `_index.md` says of it after its title
  - themes*: string(64), the themes that its `_index.md` names, e.g. `light`
  - layouts*: string(64), the layouts that its `_index.md` names
  - profiles*: string(64), the profiles of its tokens, one per channel that draws with it, e.g. `Web`
  - sections*: the `##` sections of its `_index.md`, but Rules, as its page shows them
    - heading: string(255)
    - text: text(10000)
  - takers*: [`Product`], the products whose design names it in `- ds:`
  - components*: one per file of its `components/`, by name, case aside, each keyed by `library/design-systems/<system>/<Name>`, e.g. `library/design-systems/brand/Button`, with a page and a row of the tree of its own
    - name: string(255), its ID, e.g. `Button`
    - title: string(255), e.g. `Button`
    - tag: string(64), the name of its custom element, e.g. `brand-button`
    - description: text(2000), what it is
    - when?: text(2000), when to choose it, e.g. `the state of an order must be seen at a glance`
    - groups*: string(255), the groups that hold it, from the outermost, a subfolder of `components/` by the title of its index, then the `##`, `###`, and `####` headers of the index of its folder, e.g. `Buttons`, none when it is in no group
    - status: one of `Proposed`, `Approved`, `Deferred`, `Rejected`

[`Group`]: Group.md
[`Component`]: Component.md
[`Library`]: Library.md
[`Product`]: Product.md
