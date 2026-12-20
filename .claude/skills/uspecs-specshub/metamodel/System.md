# System

The product, as the actor of a step, e.g. "System closes the [`Bill`]". It is built in: it has one instance, written `System`, with no file and no link. It has no needs, and is never the primary actor of a use case. In a step it stands for our side, the home context of the use case; a step of an ExternalSystem never names it, since the channel that the step names stands for our side, see [ActionStep-BR-7](ActionStep.md#actionstep-br-7-its-actors-are-one-of-the-combinations-allowed).

- extends: [Actor](Actor.md)
