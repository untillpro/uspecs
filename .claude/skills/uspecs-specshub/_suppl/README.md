# Supplement

The skill for people: pages that help a person read SpecsHub, which the agent never needs. [SKILL.md](../SKILL.md) does not link this folder, so an agent does not load it.

Each folder here has a `README.md` that links all its files and folders; `uspecs.py skill` checks it.

- [The MetaModel, for people](metamodel.md): the structure of a specification, the elements that the others extend, a copy of Tracing, and the class diagrams of the MetaModel; written by `uspecs.py skill --fix`
- [Elements and the industry](elements/README.md): each element of the MetaModel next to its definitions in the industry, the differences, and the caveats
- [Rules and the industry](rules.md): the same for the terms of the MetaModel and the rules across its elements
- [industry/](industry/README.md): summaries of the published sources the two pages draw on, Cockburn, Wiegers, Larman, the RUP, SysML, arc42, and Adzic, with a glossary of five terms across them
