# Built-in types

The types that the type of an [Attribute](Attribute.md), or the `format` of a simple type, starts with ([Attribute-BR-2](Attribute.md#attribute-br-2-its-type-starts-with-what-it-holds), [SimpleType-BR-1](SimpleType.md#simpletype-br-1-its-format-starts-with-its-built-in-type)). Each says what the product sees, with its limit, so that no value is unbounded; how a value is stored is technical design. A limit or a unit that is not in the type follows in words.

- `string(n)`: one line, at most n characters, e.g. `name: string(40)`; a single-line input, and on screen it is cut or must fit
- `text(n)`: several lines, at most n characters, e.g. `comment?: text(500)`; a text area, and on screen it wraps
- `image(size)`: an image of at most that size, in KB, MB, or GB, its formats in words, e.g. `logo?: image(2 MB), PNG or SVG`
- `file(size)`: a file of at most that size, its formats in words
- `integer`: a whole number, its range in words, e.g. `quantity: integer, 1 or more`
- `decimal`: a number with decimal places, how many in words, e.g. `amount: decimal, 2 decimal places`
- `bool`: yes or no, e.g. `required: bool`
- `date`: a day of the calendar
- `time`: a time of day, e.g. `start: time, when ordering pauses`
- `datetime`: a day and a time of day
- `duration`: a length of time, e.g. `window: duration, 5 minutes`
- `one of`: one of the values that follow, each in backticks and in PascalCase, or linked, e.g. ``font: one of `Clean`, `Classic`, `Rounded` ``, ``channel: one of [`Kiosk`], [`TableQR`] ``; with `+` or `*`, several of them; values that two Attributes share are an enum element instead. They are values of the model, as those of an enum, not strings: how they are stored, and what a screen shows for them, are not the PRD's

A value that wraps is `text(n)`; one that must fit, such as on a tile, a receipt, or a field of an external system, or a code, a name, or an address, is `string(n)`. When n is not known yet, the type has a proposed n and an open question of the kind `gap` that asks for it ([BR-23](../rules/BR-23.md)); a limit that an external system sets and nobody has confirmed is Knowledge with `status: proposed`.

A value that no built-in type fits has parts: it is a value object, with typed fields. JSON is how a value is stored or sent, so the model does not describe it, but the structure. JSON that the product keeps as received, when a requirement asks for it, is a simple type of `text(n)` that links the specification of its source, e.g. `format: text(65535), JSON, as defined by the order API of the POS`.
