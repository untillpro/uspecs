# UC-1: Open a specification

The analyst opens a specification, one product or a hub of them, in the window.

- upstreams:
  - [G-1]
  - [KB-2]
  - [USPECSUI]
    - part: README.md, Run, and A specifications hub; npm/README.md, Run
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The analyst has a folder of products, or one product
- success_guarantee: The window shows the [`Hub`] whole, its [`Product`]s, and in a specifications hub its [`Library`], its [`Deliverable`]s, and its [`Project`]s, as it was closed on them
- minimal_guarantee: No file of the specification changes

## main

1. [`Analyst`] opens a folder with uspecsui, `npx uspecsui <folder>`, the current folder by default ([R-4])
2. System reads the [`Product`]s of the folder into a [`Hub`], each into its model, every file on a thread of its own ([Hub-BR-1], [R-1])
   - outcomes: new [`Hub`], new [`Product`]
3. System asks [`Git`] for the repo of the folder, and for its path in it ([BR-1])
4. System shows the window as the last run left it for the specification, or the Product page of the first [`Product`] when nothing is kept, or, in a hub with no product, the page that says so ([Hub-BR-1], [R-2], [R-5])

- ending: success

## 1a. The folder is not one

1. System says so in the terminal, `uspecsui: not a folder`, and stops with the exit code 1

- ending: fail

## 2a. A product is written in a newer version of SpecsHub

1. System opens the [`Product`] as far as it reads it, and says in a notification that uspecsui reads an older version, with the command that updates it to copy

- ending: back
- back_to: 3

## 2b. The folder is in a specifications hub

1. System reads what `hub.yml` names into the [`Hub`]: its [`Product`]s, its [`Library`], of `specs/library` when it names none, its [`Deliverable`]s, and its [`Project`]s, as `uspecs.py` reads them ([Hub-BR-2])
   - outcomes: new [`Library`], new [`Deliverable`], new [`Project`]

- ending: back
- back_to: 3

## 2c. A path of `hub.yml` of a specifications hub names no specification

1. System reads the rest of the [`Hub`], and shows a [`FormatError`] for the path, as `uspecs.py` reports it; the Library, when its folder does not exist, is shown with its kinds and their defaults, empty ([Library-BR-1])

- ending: back
- back_to: 3

[G-1]: ../../../goals/G-1.md
[KB-2]: ../../../knowledge/KB-2.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Hub`]: ../model/Hub.md
[`Product`]: ../model/Product.md
[`Library`]: ../model/Library.md
[`Deliverable`]: ../model/Deliverable.md
[`Project`]: ../model/Project.md
[R-4]: ../../../normative/R-4.md
[Hub-BR-1]: ../model/Hub.md#hub-br-1-its-products
[R-1]: ../../../normative/R-1.md
[`Git`]: ../../../actors/Git.md
[BR-1]: ../../../normative/BR-1.md
[R-2]: ../../../normative/R-2.md
[R-5]: ../../../normative/R-5.md
[Hub-BR-2]: ../model/Hub.md#hub-br-2-a-specifications-hub
[`FormatError`]: ../model/FormatError.md
[Library-BR-1]: ../model/Library.md#library-br-1-its-kinds-and-their-defaults-always
