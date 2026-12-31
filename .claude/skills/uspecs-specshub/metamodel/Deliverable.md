# Deliverable

What is delivered and runs, or is installed, as the container of C4 is, e.g. the web app of the guests, the server app, the mobile app of the staff, a desktop app, or a library released on its own that others take by its version. It is a file of the deliverables of the [SpecificationsHub](SpecificationsHub.md), `<ID>.md`, its ID in kebab-case, e.g. `specs/deliverables/order-server.md`, titled `# <ID>`; its description says what it is for. That file is its whole specification: it holds no items. A product runs on deliverables, its [ProductDeliverables](ProductDeliverables.md), and a deliverable is built from projects, its `built_from`, and may name the project that builds and releases it, its `built_by`; it names no product, [SpecificationsHub-BR-4](SpecificationsHub.md#specificationshub-br-4-each-level-links-the-one-under-it-alone).

A library used as source by another project, e.g. a shared folder that a web app builds in, is no deliverable: it is a project alone, in the `built_from` of the deliverable that builds it in. Not every project builds a deliverable: a DevOps project or a documentation project, e.g. `<repo>-devops`, is in no `built_from`, and is the `built_by` of the deliverables that it builds and releases.

- extends: [Specification](Specification.md)

## Fields

| Field                          | Written     | Meaning                                                                                                                                                                  |
| ------------------------------ | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `id`                           | title       | `# <ID>`, the name of its file, in kebab-case                                                                                                                            |
| `description`                  | description | What it is for, in a sentence or two                                                                                                                                     |
| `kind: DeliverableKind`        | bullet      | What kind it is, see [enum types](EnumTypes.md)                                                                                                                          |
| `delivered`                    | bullet      | How it reaches where it runs, e.g. a Docker image and its name, a store, a package and its registry, a release of a repository                                          |
| `built_from: ProjectSpecification+` | bullet | The projects it is built from, each linked, the one that holds its entry point first                                                                                    |
| `built_by: ProjectSpecification` (optional) | bullet | The project that builds and releases it, linked, e.g. its DevOps project, `<repo>-devops`, with the workflows that build it; none when a project of `built_from` builds itself |
| `builds` (optional)            | bullet      | The builds it comes in, e.g. its Windows and macOS builds, or the flavors of a mobile app; one deliverable all the same; not a Variation of a product, which is how the product behaves |

## Rules

### Deliverable-BR-1: Its file is `<ID>.md`, with its fields alone

Its file is `<ID>.md`, titled `# <ID>`, in kebab-case, with its description and its bullets `kind`, `delivered`, and `built_from`, and `built_by` and `builds` at most, and nothing after them; each project of `built_from` and `built_by` is linked, and is a project of the hub; `built_by` names one project.

- checked_by: tool
- violation: `- built_from: [order-backend](../projects/order-backend/order-backend.md), platform`, with no project `platform` in the hub; `- kind: server`
- fix: the project `platform` added to the hub and linked; `- kind: server_app`

### Deliverable-BR-2: A library is released

A deliverable of kind `library` is released on its own, with a version that others take; a library used as source is a project alone.

- checked_by: agent
- violation: `specs/deliverables/shared-ui.md`, a folder that the web app takes by a relative path
- fix: the file removed, and the project `shared-ui` in the `built_from` of the web app
