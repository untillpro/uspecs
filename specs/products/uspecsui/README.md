---
specshub: 0.15
---

# uspecsui

uspecsui, a desktop viewer of specshub specifications, restated in specshub from its code and its READMEs at `1be0c5a`, which is `0.7.0`, its design too, and from the decisions of its author; what is only planned is proposed. Start with the [overview](.overview.md).

- purpose: A viewer of specshub specifications for the [`Analyst`]s who design what a system does: it reads the model of a specification, not its files, and shows its items by context and by type, each with what it links and what links it, live as people and agents write it; later an ADE, with coding agents beside the specification
- background: A specification is hundreds of linked Markdown files, which GitHub shows file by file, with no view of its model; uspecsui is the prototype of the viewer of uspecs, the system of specifications in the specshub format
- benchmarks: VS Code, for the workbench, its tabs, its history, and its Manage menu; Orca, for its search, and for its terminals, its coding agents, and its voice input; the modeling tools of systems analysts, such as Enterprise Architect and Capella, for a browser of elements by type and relation

## Contents

- [Overview](.overview.md): the whole specification on one page, written from its files
- [Origins](origins/README.md): who or what the items of the product come from: its Specs, the READMEs of uspecsui and of its package, checked against its code, then its code, for what only the code says, such as a limit; and its Stakeholder, for what is decided and not built yet
- [Goals and non-goals](goals/README.md): A goal is an outcome that the product commits to, and a non-goal one that it does not
- [Actors](actors/README.md): an actor is someone or something that acts in the use cases of the product: a Role, which people play, or an external system
- [Channels](channels/README.md): A channel is a medium that the product provides, through which a person or another system reaches it, such as an app, a web page, or an API
- [Rules, requirements, and knowledge](normative/README.md): A business rule is a rule of the business that the product enforces, a requirement is what the product must do, and knowledge is a fact that it relies on but does not enforce
- [Constraints](constraints/README.md): A constraint is a restriction on how the product is designed or built, or on how its screens look and behave, rather than a behaviour of it
- [Contexts](contexts/README.md): A context is an area of the business with its own language, in which each term has one meaning; it owns its model and its use cases
- [Verification](verification/README.md): the Scenarios of the requirements of the product, and the Reviews of what no Scenario tests
- [Design](design/README.md): how the product works, apart from what it does: the design system of its window, and the design of the window

[`Analyst`]: actors/Analyst.md
