---
specshub: "0.22"
---

# uspecs

uspecs, the system of the specifications of products and of the software projects that implement them, in SpecsHub. For now its specification describes its viewer, uspecsui, a desktop app, restated in SpecsHub from its code and its READMEs at `a5b2c3c`, which is `0.7.0`, its design too, and from the decisions of its author; what is only planned is proposed; the skill that writes and checks the specifications, published by the plugin uspecs3, is not described yet. Start with the [overview](.overview.md).

- purpose: Specifications that the [`Analyst`]s who design what a system does write with coding agents, and that tools check; its viewer reads the model of a specification, not its files, and shows its items by context and by type, each with what it links and what links it, live as people and agents write it; later an ADE, with coding agents beside the specification
- background: A specification is hundreds of linked Markdown files, which GitHub shows file by file, with no view of its model; uspecsui is the prototype of the viewer of uspecs
- benchmarks: VS Code, for the workbench, its tabs, its history, and its Manage menu; Orca, for its search, and for its terminals, its coding agents, and its voice input; the modeling tools of systems analysts, such as Enterprise Architect and Capella, for a browser of elements by type and relation

## Contents

- [Overview](.overview.md): the whole specification on one page, written from its files
- [Glossary](glossary.md): the important terms of the specification that its model does not define, taken whole from the glossary of an ExternalSpec
- [Origins](origins/_index.md): who or what the items of the product come from: its Specs, the READMEs of uspecsui and of its package, checked against its code, then its code, for what only the code says, such as a limit; and its Stakeholder, for what is decided and not built yet
- [Goals and non-goals](goals/_index.md): A goal is an outcome that the product commits to, and a non-goal one that it does not
- [Actors](actors/_index.md): an actor is someone or something that acts in the use cases of the product: a Role, which people play, or an external system
- [Channels](channels/_index.md): A channel is a medium that the product provides, through which a person or another system reaches it, such as an app, a web page, or an API
- [Knowledge](knowledge/_index.md): knowledge is a fact that the product relies on but does not enforce, confirmed or only assumed
- [Rules and requirements](normative/_index.md): A business rule is a rule of the business that the product enforces, and a requirement is what the product must do
- [Contexts](contexts/_index.md): A context is an area of the business with its own language, in which each term has one meaning; it owns its model and its use cases
- [Verification](verification/_index.md): the Scenarios of the requirements of the product, and the Reviews of what no Scenario tests
- [Design](design/_index.md): how the product works, apart from what it does: the design of its window, which draws with the design system `uspecs` of the Library, its foundations and its tokens, and with the components of the window, `channels/Window/ds/`

[`Analyst`]: actors/Analyst.md
