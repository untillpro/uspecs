# BR-8: The names of the LanguageItems are used exactly, each mention a link

The LanguageItems are the vocabulary: the Actors, the Channels, and the ModelElements of each context. Their names are used exactly, every mention of an item is a link, and a new term that is data, which a use case reads or writes, becomes a ModelElement first; an important term that is not, such as a brand, a mode, or a document, is a [Term](../metamodel/Term.md) of the glossary.

- checked_by: agent
- when: writing any text of the specification
- violation: "the guest pays the check", where the term is `Bill`, and no link
- fix: "the [`TableGuest`] pays the [`Bill`]"
