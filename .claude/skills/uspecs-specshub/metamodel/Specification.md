# Specification

A list of SpecificationItems and of Specifications. It is abstract: a specification is a [ProductSpecification](ProductSpecification.md), the root of a product specification; a [ProjectSpecification](ProjectSpecification.md); a [Deliverable](Deliverable.md), a specification of one file; a [LibrarySpecification](LibrarySpecification.md), what the others share; or a [SpecificationsHub](SpecificationsHub.md), the specification of specifications at the root of a hub. It is neither a SpecificationItem nor traced.

## Fields

| Field                                   | Written | Meaning                                                                                       |
| --------------------------------------- | ------- | --------------------------------------------------------------------------------------------- |
| `items: SpecificationItem*` (derived)   | -       | The items it holds, by its fields                                                             |
| `specifications: Specification*` (derived) | -   | The specifications it holds: those of a SpecificationsHub; a ProductSpecification, a ProjectSpecification, a Deliverable, and a LibrarySpecification hold none |
