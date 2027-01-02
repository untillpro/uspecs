# Modification

What a plan does to one component of the code, or to one file that belongs to none, said before it is written, so that whoever reads the plan sees what will be different, not a list of names.

- status: approved
- type: ValueObject
- fields:
  - impact: one of `New`, `Updated`, `Moved`, `Removed`
  - type: one of `component`, `file`
  - id: string(255), the name of the component, e.g. `GiftCards`, or the path of the file in its project, e.g. `go.mod`
  - spec_path?: string(2000), where the specification of its project describes the component, e.g. `subsystems/payments.md`, the path of the file from the folder of that specification, with its line; of a new component, where it will be, of one moved, the new one, and of one removed, where it was; none of a `file`
  - what?: text(1000), what changes, in a few words; of what is moved, where it was, and of what is removed, what replaces it, if anything; none when the name of a new component says it all
  - done: bool, true once it is written
