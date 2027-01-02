# AgenticCheck: Agentic check

A check that the coding agent makes, as no tool can: that the change respects one rule, of SpecsHub, of the Library, or of the product, or one related item of any other kind, which it leaves as it is, e.g. an entity, a channel, or a use case, or a whole specification, e.g. a project that takes a rule set of the Library that changes; chosen before the work, so that whoever reads the plan sees what was looked at, and what was not.

- status: approved
- type: ValueObject
- fields:
  - type: string(255), the name of its element in the format, in kebab-case, e.g. `business-rule`; `specshub-rule` of a rule of SpecsHub, as a product has rules with the same IDs; or `library`, `deliverable`, `product`, or `project` of a whole specification
  - id?: string(255), none while a new item has no ID yet; its qualified ID, with its product or its project before it, e.g. `shop:BR-6`; of a rule of SpecsHub or of the Library its ID alone, e.g. `UseCase-BR-14` or `security/CR-1`; or the ID of a whole specification, e.g. `shop-api`, none of `library`
  - name?: string(255), e.g. "No guest is charged twice"; none when its ID is its name
  - spec_path?: string(2000), the path of its file from the folder of its specification, with `library/` before it when it is of the Library; none of a whole specification, nor of a rule of SpecsHub
  - apply: text(1000), what in the change brings it in, and what to look at there, e.g. "`shop:UC-4`, a use case that changes", or "the balance of the card is taken once, however often the guest taps Pay"
  - result: one of `Open`, `Kept`: `Open` until the coding agent finds that the change respects it, and again once the change goes on
  - summary?: text(1000), what was wrong, and how it was corrected; none when nothing was
