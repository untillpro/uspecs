# Issue: Code issue

A known problem of the code of a [`Project`], a file of its `issues/`, `I-<n>.md`, as the format writes it: its ID and what is wrong in its title, then an alert, `> [!CAUTION]` for high, `> [!WARNING]` for medium and low, with who fixes it, how severe it is, where it is, what it leads to, and what fixes it; it has nothing to decide, as an [`OpenQuestion`] has.

- status: approved
- type: ValueObject
- fields:
  - id: string(20), its ID in the series `I` of its project, e.g. `I-4`
  - name: string(255), what is wrong, its title after the ID
  - owner?: [`Item`], the Stakeholder of the Library who fixes it
  - severity?: one of `High`, `Medium`, `Low`; none when its alert has none that is known
  - path?: string(255), where it is in the code
  - consequence?: text(2000), what it leads to
  - fix?: text(2000), what fixes it

[`Project`]: Project.md
[`OpenQuestion`]: OpenQuestion.md
[`Item`]: Item.md
