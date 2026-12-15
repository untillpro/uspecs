# Shop

The example of the skill, a hub: the specifications of two products, the deliverables they run on, and the software projects that build them, whose code is in `code/`, a few files that stand for it.

- Products: [ordering](specs/products/ordering/_index.md), a part of an ordering PRD, and [kitchen](specs/products/kitchen/_index.md), the screen where the cook prepares the orders
- Deliverables: [ordering-server](specs/deliverables/ordering-server.md), which both products run on, each listing it in its `deliverables.md`, and [kitchen-display](specs/deliverables/kitchen-display.md), which only the kitchen runs on
- Projects: [ordering-backend](specs/projects/ordering-backend/ordering-backend.md), in `code/backend/`, and [kitchen-web](specs/projects/kitchen-web/kitchen-web.md), in `code/kitchen/`

The Scenarios of the example are flagged to show each state: placing an order at a table is verified, checking the bill partly implemented, as one of its two Scenarios is, settling it not at all, and the use case of the kitchen implemented.

A deliverable names no product, so the server shared by the two is one file, and a product changes what it runs on without touching the other.

- `.specshub/hub.yml`: the version of the format, and the folders of the specifications
- `specs/products/`: the product specifications
- `specs/deliverables/`: the deliverables, each with the projects it is built from
- `specs/projects/`: the project specifications
- `code/`: the code of the projects; a hub with repositories of its own lists them in `.specshub/repos.yml` and mounts them in `.repos/`

Check it from the root of the skill: `uv run scripts/uspecs.py examples/shop`.
