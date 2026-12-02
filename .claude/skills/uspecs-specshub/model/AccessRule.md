# AccessRule

A rule of access, at product level: what actors may do with the data of the product, written as grants, each a mask over who, what, and how, see [Grant](Grant.md), e.g. `AR-1` "Kiosk guests", with a grant `AR-1-1` over the context `ordering`. A Role that a grant names may do only what its grants cover; a Role that no grant names is unrestricted within its use cases. It is in `normative/`, as a rule often spans several contexts, which its grants name.

Who may perform a use case at all is its primary actor, see [UseCase](UseCase.md); the grants say what a restricted actor may do within it, by Role, or by the data that the record of a person holds, such as a permission. The scope of a Role, such as a venue, is in its description and in the Entities, and needs no access rule.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field            | Written | Meaning                                                                       |
| ---------------- | ------- | ----------------------------------------------------------------------------- |
| `grants: Grant+` | section | Its grants, under `## Grants`, each a `###` item, see [Grant](Grant.md)      |

## Rules

### AccessRule-BR-1: Its grants

Its file holds `## Grants`, with one or more grants, each a `###` item whose ID is the ID of the rule, `-`, and a number, e.g. `AR-1-1`.

- checked_by: tool
- violation: `# AR-1: Kiosk guests` with no `## Grants`; `### G1: The orders of the table`
- fix: `## Grants` with `### AR-1-1: The orders of the table`
