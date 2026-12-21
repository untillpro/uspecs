# BR-8: The names of the LanguageItems are used exactly, each mention a link

The LanguageItems are the vocabulary: the Actors, the Channels, and the ModelElements of each context. Their names are used exactly, every mention of an item is a link, and a new term that is data, which a use case reads or writes, becomes a ModelElement first; an important term that is not, such as a brand, a mode, or a document, is a [Term](../metamodel/Term.md) of the glossary.

Every identifier in the text says whose it is: an item named by its ID is its link, `[UC-4]`; a part of a source names its source by its link in its line, `[PAY-SPEC], AUTH-03` or `AUTH-03 of [PAY-SPEC]`, as `part` does in an upstream; anything else outside the specification is an inline link to its page, and an ID that is only an example is in backticks. The checker, in one pass over the text, reports an item ID written bare, a part of an upstream whose line does not link its source, and a word of the form of the ID of an item that names none, in a line that links no origin; the file of an origin, which lists its own parts, and code aside. A name, such as Bill, stays with the agent.

- checked_by: tool, partly
- when: writing any text of the specification
- violation: "the guest pays the check", where the term is `Bill`, and no link; "as UC-4 says"; "AUTH-03 opens the screen", a part of a source with no source
- fix: "the [`TableGuest`] pays the [`Bill`]"; "as [UC-4] says"; "AUTH-03 of [PAY-SPEC] opens the screen"
