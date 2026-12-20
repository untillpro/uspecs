# Part

A component placed in an [HTMLInteractionContext](HTMLInteractionContext.md), an [HTMLComponent](HTMLComponent.md): a bullet of its `## Parts`, the link to the component, then `: ` and what it does there, the steps of use cases it does, and the fields of the model it shows, e.g. ``- [`TableQR/BillLines`]: the lines of the bill, [UC-TAB-2-2]; shows [`BillLine`].(article, quantity, price)``. It is the second half of the tip of the part in the anatomy, the first being the description of its component.

## Fields

| Field                  | Written | Meaning                                                                                                                                              |
| ---------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `component: HTMLComponent`   | link    | The component it places, linked first                                                                                                                |
| `does`                 | step    | What it does in the interaction context, in words, after `: `                                                                                        |
| `steps: ActionStep*`   | link    | The steps it does, linked by their IDs after its words                                                                                               |
| `shows`                | step    | The fields it shows, after `; shows `: each a link to an Entity or a ValueObject, then a field after a dot, or two or more in parentheses after a dot |

## Rules

### Part-BR-1: It is a bullet: its component, what it does, and the fields it shows

A part is a bullet of `## Parts`: the link to its component, then `: ` and what it does, its steps, and, if it shows fields, `; shows ` and the elements with their fields, separated by commas.

- checked_by: tool
- violation: `` - BillLines shows the lines ``; `` - [`TableQR/BillLines`]: the lines; shows the article ``
- fix: `` - [`TableQR/BillLines`]: the lines of the bill; shows [`BillLine`].(article, quantity) ``

### Part-BR-2: Its steps are among those that its interaction context supports

The steps that a part links are among the `supports` of its interaction context.

- checked_by: tool
- violation: `[UC-TAB-3-4]` in a part of `TableQR/Bill`, whose `supports` does not hold it
- fix: `UC-TAB-3-4` in the `supports` of `TableQR/Bill`, or the step out of the part

### Part-BR-3: Each field it shows is a field of its element

Each field that a part shows is a field of the Entity or the ValueObject that it follows.

- checked_by: tool
- violation: `shows [`BillLine`].colour`, where `BillLine` has no field `colour`
- fix: a field of `BillLine`, or the field added to it first, as the PRD says

### Part-BR-4: It opens with what it does

What a part does there opens with a clause of about 150 characters, 200 at most, up to its first `.`, `;`, or `:` outside backticks, before its details, as the description of a component does ([InteractionDesignComponent-BR-2](InteractionDesignComponent.md#interactiondesigncomponent-br-2-it-opens-with-what-it-is)): the tip of the part shows that clause alone, and the list of the parts the whole.

- checked_by: tool
- violation: `` [`Window/PageSection`]: a section of the page of an item, Fields, Rules, Entity grants, Channel grants, Drawing, Parts, ... ``
- fix: `` [`Window/PageSection`]: a section of the page of an item: Fields, Rules, Entity grants, ... ``
