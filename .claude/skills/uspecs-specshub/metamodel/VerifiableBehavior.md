# VerifiableBehavior

The parts of a use case that a VerificationCase verifies: its [Paths](Path.md) and their [Steps](Step.md), every Behavior but a [UseCase](UseCase.md). No VerificationCase names a use case whole: it is verified when each of its parts is, see [Verified](../glossary.md#verified), and a use case with no Scenario writes its `progress` itself, for the whole of it. It is a group of [Tracing](TraceableItem.md#tracing), its subgraph VerifiableBehavior inside Behavior, and no type: no item is a VerifiableBehavior, and no field is typed with it.
