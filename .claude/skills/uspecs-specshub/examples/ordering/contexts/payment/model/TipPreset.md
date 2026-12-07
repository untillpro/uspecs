# TipPreset

The percentages that a guest picks a preset tip from, by the country of the venue.

- status: approved
- type: Lookup
- key: market
- fields:
  - market: one of `Austria`, `Portugal`
  - low: decimal, 2 decimal places, a percentage of the amount being paid
  - middle: decimal, 2 decimal places, a percentage of the amount being paid
  - high: decimal, 2 decimal places, a percentage of the amount being paid

| market     | low  | middle | high  |
| ---------- | ---- | ------ | ----- |
| `Austria`  | 5.00 | 10.00  | 15.00 |
| `Portugal` | 5.00 | 7.50   | 10.00 |
