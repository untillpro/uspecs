# AccessRule

A rule of access, at product level: what actors may do with the data of the product, written as entity grants, each a mask over who, what, and how, see [EntityGrant](EntityGrant.md), e.g. `AR-1` "Kiosk guests", with a grant `AR-1-1` over the context `ordering`. A Role that an entity grant names may do only what its entity grants cover; a Role that no entity grant names is unrestricted within its use cases. It is in `normative/`, as a rule often spans several contexts, which its grants name. It may name the BusinessRule that it enforces, and a ProductGoal, as upstreams, and a Scenario may verify it whole, where one mostly tests a grant; with none, it writes its `progress` once someone checked it against the roles of the code.

Who may perform a use case at all is its primary actor, see [UseCase](UseCase.md), on the channels that it may use, which the channel grants of each channel say, see [ChannelGrant](ChannelGrant.md); the entity grants say what a restricted actor may do within it, by Role, or by the data that the record of a person holds, such as a permission. The scope of a Role, such as a venue, is in its description and in the Entities, and needs no access rule.

- extends: [TraceableItem](TraceableItem.md)

## Fields

| Field                          | Written | Meaning                                                                                         |
| ------------------------------ | ------- | ----------------------------------------------------------------------------------------------- |
| `entity_grants: EntityGrant+`  | section | Its entity grants, under `## Entity grants`, each a `###` item, see [EntityGrant](EntityGrant.md) |
| `progress: Progress` (optional) | bullet | How far it is, written by hand while no Scenario verifies it: `implemented`, once it is built, then `verified` in its place, once someone saw it hold on the real product; none before, see [TraceableItem-BR-5](TraceableItem.md#traceableitem-br-5-it-writes-its-progress-only-while-it-is-approved-and-no-scenario-verifies-it) |

## Rules

### AccessRule-BR-1: It holds one or more entity grants, each with its ID and a number

Its file holds `## Entity grants`, with one or more entity grants, each a `###` item whose ID is the ID of the rule, `-`, and a number, e.g. `AR-1-1`.

- checked_by: tool
- violation: `# AR-1: Kiosk guests` with no `## Entity grants`; `## Grants`; `### G1: The orders of the table`
- fix: `## Entity grants` with `### AR-1-1: The orders of the table`
