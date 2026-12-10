# Step

One line of a path. It is abstract: every step is an [ActionStep](ActionStep.md) or a [ReferenceStep](ReferenceStep.md). An ActionStep acts in the home context of its use case, and only a ReferenceStep reaches another context. Its ID is the ID of its use case, `-`, and its label, which starts with a digit, or with `*` in an extension that can happen at any step, e.g. `UC-12-1`, `UC-12-2a1`, `UC-12-*a1`; it skips its path, so a step of the main success scenario is `UC-12-1`, not `UC-12-main-1`.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field              | Written | Meaning                    |
| ------------------ | ------- | -------------------------- |
| `status` (derived) | -       | The status of its use case |
