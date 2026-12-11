# UC-7: Switch the product shown

- upstreams:
  - [G-1]
  - [USPECSUI]
    - part: README.md, The tree starts with the row Specifications Hub
- status: rejected
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The hub has two products or more
- success_guarantee: The tree and the editor show the other [`Product`]
- minimal_guarantee: Each page is in one [`Tab`] at most

## main

1. [`Analyst`] picks another [`Product`] in the switch of the heading Products of the tree
2. System shows the [`Tab`] last active in it; else the page that the [`Tree`] last left in it, at its scroll position, or its Product page, in the preview tab ([Tab-BR-1], [R-2])
   - outcomes: [`Tab`]

- ending: success

The tree shows the hub whole, a row per product under the section Products, so that no product is shown alone and no switch is needed: pick the product, [UC-4](UC-4.md).

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Product`]: ../../hub/model/Product.md
[`Tab`]: ../model/Tab.md
[`Tree`]: ../model/Tree.md
[Tab-BR-1]: ../model/Tab.md#tab-br-1-one-tab-per-page
[R-2]: ../../../normative/R-2.md
