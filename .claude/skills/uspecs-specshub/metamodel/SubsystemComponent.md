# SubsystemComponent

A component of the code of a [Subsystem](Subsystem.md), as in C4: one unit of code with one responsibility behind one entry point, such as a module or a class with its helpers; a line of `## Components` of its subsystem, or of the file of its project for the [Architecture](Architecture.md), never a file of its own, its line in the form that [ProjectSpecification-BR-1](ProjectSpecification.md#projectspecification-br-1-its-file-is-ididmd-with-its-fields-and-its-sections-alone) checks, e.g. ``- Orders, `orders/`: takes an order and keeps its lines``. A part with parts of its own is a subsystem instead ([Subsystem-BR-7](Subsystem.md#subsystem-br-7-a-part-with-parts-of-its-own-is-a-subsystem)). Not the [InteractionDesignComponent](InteractionDesignComponent.md) of a design system.

## Fields

| Field         | Written | Meaning                                                                                                             |
| ------------- | ------- | ------------------------------------------------------------------------------------------------------------------- |
| `name`        | step    | Its name, first on its line, e.g. `Orders`; a node of the flows of its subsystem by that name; unique in its project ([Subsystem-BR-10](Subsystem.md#subsystem-br-10-the-name-of-a-part-is-unique-in-its-project))                       |
| `paths`       | step    | Its paths, after its name and a comma, each in backticks, from the root of the project, separated by commas, e.g. `` `orders/` `` |
| `description` | step    | What it does, after a colon, in about fifteen words, e.g. `takes an order and keeps its lines`                      |
| `spec_path` (derived) | - | The path of the file with its line, that of its subsystem or of its project, from the folder of the specification, e.g. `subsystems/payments.md`, see [Spec path](../glossary.md#spec-path) |

## Rules
