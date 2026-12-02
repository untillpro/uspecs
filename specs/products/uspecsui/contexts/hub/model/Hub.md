# Hub

The folder of products that a window opens, and the products in it, which the window shows one at a time: the folder opened, its `products/`, or its `specs/products/`; or one product, a hub of one.

- status: approved
- type: Entity
- identity: its folder, found from the folder opened; what the window keeps of it between runs is kept by its repo and its path in it, so that the root of a repo, its `specs/`, and its `specs/products/` open one hub
- fields:
  - products+: [`Product`], in the order of their names

## Rules

### Hub-BR-1: Its products

The products of a hub are the folder opened, when it is a product; else its subfolders that are products; else those of its `products/`, as a repo of specifications has them, or, when that holds none, those of its `specs/products/`, as a repo of code has them beside its code; a folder that holds none opens as it is.

- upstreams:
  - [USPECSUI]
    - part: README.md, A spec hub; src/hub.rs
  - [Maxim]
- status: approved

[`Product`]: Product.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
