# Specification

A list of SpecificationItems and of Specifications. It is abstract: a specification is a [Product](Product.md), the root of a product specification; a [ProjectSpecification](ProjectSpecification.md); or a [Workspace](Workspace.md), the specification of specifications at the root of a uspecs workspace. It is neither a SpecificationItem nor traced.

## Fields

| Field                                   | Written | Meaning                                                                                       |
| --------------------------------------- | ------- | --------------------------------------------------------------------------------------------- |
| `items: SpecificationItem*` (derived)   | -       | The items it holds, by its fields                                                             |
| `specifications: Specification*` (derived) | -   | The specifications it holds: those of a Workspace; a Product and a ProjectSpecification hold none |
