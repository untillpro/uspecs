# KB-1: POS bill API

Both POS systems expose the live open bill of a table, with its paid and outstanding amounts.

- upstreams:
  - [PRD]
    - part: §15, assumption 6
- status: approved

> The POS gives the open bill of a table, with its lines, and what is paid and what is outstanding ([PRD] 1.0, §15, assumption 6)

E.g. the open bill of table 12, as a POS returns it, after a first payment:

```json
{ "table": "12", "paid": 20.00, "outstanding": 34.50 }
```

[PRD]: ../origins/PRD.md
