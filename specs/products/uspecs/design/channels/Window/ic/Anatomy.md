# Anatomy

A page that `check.py --fix` writes, the anatomy of an interaction context or the navigation map of a channel, in a window of uspecsui of its own beside the main one, where the analyst names the parts of a drawing under the mouse, and pins one by a click; opened by the buttons of the pages of the interaction context, of a component that it places, of the shell of its channel, and of the folder of its design, one window per page, and loaded again as a file of the design changes.

- upstreams:
  - [USPECSUI]
    - part: src/anatomy.rs
- status: approved

## Drawing

```html
<win-frame product="shop" questions="1" problems="0" stats="42 items · 0 problems · 1 TODO · 31 files, 31 read in 12 ms">
  <win-worksets sets="Checkout; Kitchen" count="2"></win-worksets>
  <win-spec-search></win-spec-search>
  <win-spec-tree product="shop" count="42" selected="Checkout" rows="0 | v | Design | | 6; 1 | v | Channels | | 4; 2 | v | Web | | 4; 3 | v | Interaction contexts | | 2; 4 | IC | Checkout | | proposed; 4 | IC | Menu | | proposed; 3 | SHL | Shell | | proposed"></win-spec-tree>
  <win-editor-tabs tabs="PRD | shop; IC | Web/Checkout" active="Web/Checkout" crumbs="shop; Design; Channels; Web; Interaction contexts; Web/Checkout"></win-editor-tabs>
  <win-item-header kind="IC" kind-name="Interaction context" place="CH | Web" product="shop" file="design/channels/Web/ic/Checkout.md:1" item="Web/Checkout" status="proposed" description="Where the guest checks the order and pays it."></win-item-header>
  <win-page-sections sections="Drawing | 2; Parts | 2; Links | 2"></win-page-sections>
  <win-page-section heading="Drawing" count="2">
    <win-drawing drawings="Open; Paid" drawing="Paid" themes="light; dark" zoom="64" from="design/ds and design/channels/Web/ds, profile Web"></win-drawing>
  </win-page-section>
  <win-page-window caption="Web/Checkout · anatomy · uspecsui" channel="Web" switches="Paid; Open; light; dark" heading="Checkout" part="Web/OrderLines" tip="The lines of an order, each with its quantity and its price; the lines of the order, UC-1-2"></win-page-window>
</win-frame>
```

## Parts

- [`Window/Worksets`]: the bar of the tree, over it
- [`Window/SpecSearch`]: the search of the tree, empty
- [`Window/SpecTree`]: the tree, open down to the interaction context
- [`Window/EditorTabs`]: the tab of the interaction context
- [`Window/ItemHeader`]: the head of the page of the interaction context
- [`Window/PageSections`]: the bar of the sections of the page, Drawing marked
- [`Window/PageSection`]: the section Drawing, its first
- [`Window/Drawing`]: its drawing, with the button Anatomy in the bar over it, which opens the window at the named drawing shown
- [`Window/PageWindow`]: the anatomy of the interaction context, at the drawing that the button named, its parts named under the mouse, one pinned with its tip

[USPECSUI]: ../../../../origins/USPECSUI.md
