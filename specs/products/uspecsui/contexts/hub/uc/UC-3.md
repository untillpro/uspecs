# UC-3: List a specification

The analyst lists the items of a specification, and its problems, in the terminal, with no window, as a check does.

- upstreams:
  - [G-1]
  - [USPECSUI]
    - part: README.md, Run; src/main.rs
- status: approved
- primary_actor: [`Analyst`]
- channels: [`CommandLine`], [`NpmPackage`]
- precondition: The analyst has a folder of products, or one product
- success_guarantee: The terminal shows the items of each [`Product`] by kind, and its problems
- minimal_guarantee: No file of the specification changes

## main

1. [`Analyst`] runs `uspecsui --list` on a folder ([R-4])
2. System prints, for each [`Product`], how many [`Item`]s of each kind it has, its [`Problem`]s, and a line with how many items, links, problems, and open questions it has, and how many files it read in how long ([R-1])

- ending: success

[G-1]: ../../../goals/G-1.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`CommandLine`]: ../../../channels/CommandLine.md
[`NpmPackage`]: ../../../channels/NpmPackage.md
[`Product`]: ../model/Product.md
[R-4]: ../../../normative/R-4.md
[`Item`]: ../model/Item.md
[`Problem`]: ../model/Problem.md
[R-1]: ../../../normative/R-1.md
