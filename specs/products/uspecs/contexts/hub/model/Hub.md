# Hub

The specifications that a window opens, shown whole: its products, its Library, its deliverables, and its projects, as `specshub.yml` of a uspecs workspace names them; or a folder of products, or one product, a hub of its products alone.

- status: approved
- type: Entity
- identity: its folder, found from the folder opened; what the window keeps of it between runs is kept by its repo and its path in it, so that the root of a repo, its `specs/`, and its `specs/products/` open one hub
- fields:
  - name: string(255), the name of the folder of its repository, which the line of the hub in the tree shows
  - products*: [`Product`], in the order of their names
  - library?: [`Library`], what its products and projects share, always one in a workspace
  - deliverables*: [`Deliverable`], in the order of their IDs
  - projects*: [`Project`], in the order of their IDs

## Rules

### Hub-BR-1: Its products

The products of a hub are the folder opened, when it is a product; else its subfolders that are products; else those of its `products/`, as a repo of specifications has them, or, when that holds none, those of its `specs/products/`, as a repo of code has them beside its code; a folder that holds none opens as it is.

- upstreams:
  - [USPECSUI]
    - part: README.md, A specifications hub; src/hub.rs
  - [Maxim]
- status: approved

### Hub-BR-2: A workspace

A folder with `.uspecs/specshub.yml` at its root, or under one, is a uspecs workspace, and its hub holds what `specshub.yml` names: the products of `products:`, the deliverables of `deliverables:`, the projects of `projects:`, and the Library of `library:`, or of `specs/library` when it names none, as `uspecs.py` reads them, each read and checked, its problems those that `uspecs.py` reports; Hub-BR-1 finds the products of a folder that is no workspace, which has no Library, no deliverables, and no projects.

- upstreams:
  - [Maxim]
- status: approved

The tree shows the Library of a workspace whatever its folder holds, so that what it is for is seen from the first hub: an empty folder, or none, is a Library with its kinds and their defaults, empty.

[`Product`]: Product.md
[`Library`]: Library.md
[`Deliverable`]: Deliverable.md
[`Project`]: Project.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
