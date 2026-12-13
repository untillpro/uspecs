# CartLine

An article a guest has chosen, with its options and its quantity.

- status: approved
- type: ValueObject
- fields:
  - article: string(100), its name
  - options*: string(100), the options chosen
  - quantity: integer, 1 or more
