# Hub

The specifications that a window opens, shown whole: its products, its Library, its deliverables, and its projects, as `.specshub/hub.yml` of a specifications hub names them; or a folder of products, or one product, a hub of its products alone.

- status: approved
- type: Entity
- identity: its folder, found from the folder opened; what the window keeps of it between runs is kept by its repo and its path in it, so that the root of a repo, its `specs/`, and its `specs/products/` open one hub
- fields:
  - name: string(255), the name of the folder of its repository, which the line of the hub in the tree shows
  - products*: [`Product`], in the order of their names
  - library?: [`Library`], what its products and projects share, always one in a specifications hub
  - deliverables*: [`Deliverable`], in the order of their IDs
  - projects*: [`Project`], in the order of their IDs
  - repositories*: [`Repository`], those that its projects are in, and those of `.specshub/repos.yml` with no project ([Repository-BR-2]), in the order of their names, case aside

## Rules

### Hub-BR-1: Its products

The products of a hub are the folder opened, when it is a product; else its subfolders that are products; else those of its `products/`, as a repo of specifications has them, or, when that holds none, those of its `specs/products/`, as a repo of code has them beside its code; a folder that holds none opens as it is. While the hub has no product, as a new specifications hub, or a folder of anything else, the editor shows, in place of the Product page of the first product ([UC-1]), one page that says that there is no product here, with the folder; the tree shows the Library and the projects, when the hub has them.

- upstreams:
  - [USPECSUI]
    - part: README.md, A specifications hub; src/hub.rs
  - [Maxim]
- status: approved

### Hub-BR-2: A specifications hub

A folder with `.specshub/hub.yml` at its root, or `.uspecs/specshub.yml` of a hub before 0.24 until `uspecs.py fix` moves it, or a folder under one, is in a specifications hub, and its hub holds what `hub.yml` names: the products of `products:`, the deliverables of `deliverables:`, the projects of `projects:`, and the Library of `library:`, or of `specs/library` when it names none, as `uspecs.py` reads them, each read and checked, its format errors those that `uspecs.py` reports; [Hub-BR-1] finds the products of a folder that is in no specifications hub, which has no Library, no deliverables, and no projects.

- upstreams:
  - [Maxim]
- status: approved

The tree shows the Library of a specifications hub whatever its folder holds, so that what it is for is seen from the first hub: an empty folder, or none, is a Library with its kinds and their defaults, empty.

[`Product`]: Product.md
[`Library`]: Library.md
[`Deliverable`]: Deliverable.md
[`Project`]: Project.md
[`Repository`]: Repository.md
[Repository-BR-2]: Repository.md#repository-br-2-the-repositories-of-a-hub
[UC-1]: ../uc/UC-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
[Hub-BR-1]: #hub-br-1-its-products
