# Shop

The example of the skill, a uspecs workspace: the specifications of two products, the deliverables they run on, and the software projects that build them, whose code is in `code/`, a few files that stand for it.

- Products: [ordering](specs/products/ordering/_index.md), a part of an ordering PRD, and [kitchen](specs/products/kitchen/_index.md), the screen where the cook prepares the orders
- Deliverables: [ordering-server](specs/deliverables/ordering-server.md), which both products run on, each listing it in its `deliverables.md`, and [kitchen-display](specs/deliverables/kitchen-display.md), which only the kitchen runs on
- Projects: [ordering-backend](specs/projects/ordering-backend/ordering-backend.md), in `code/backend/`, and [kitchen-web](specs/projects/kitchen-web/kitchen-web.md), in `code/kitchen/`

A deliverable names no product, so the server shared by the two is one file, and a product changes what it runs on without touching the other.

- `.uspecs/specshub.yml`: the version of the format, and the folders of the specifications
- `specs/products/`: the product specifications
- `specs/deliverables/`: the deliverables, each with the projects it is built from
- `specs/projects/`: the project specifications
- `code/`: the code of the projects; a workspace with repositories of its own lists them in `.uspecs/repos.yml` and mounts them in `.repos/`

Check it from the root of the skill: `uv run scripts/uspecs.py examples/shop`.
