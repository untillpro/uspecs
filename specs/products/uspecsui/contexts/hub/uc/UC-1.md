# UC-1: Open a specification

The analyst opens a specification, one product or a hub of them, in the window.

- upstreams:
  - [G-1]
  - [KB-2]
  - [USPECSUI]
    - part: README.md, Run, and A spec hub; npm/README.md, Run
- status: approved
- primary_actor: [`Analyst`]
- channels: [`NpmPackage`], [`CommandLine`], [`Window`]
- precondition: The analyst has a folder of products, or one product
- success_guarantee: The window shows the [`Product`]s of the [`Hub`], as it was closed on them
- minimal_guarantee: No file of the specification changes

## main

1. [`Analyst`] opens a folder with uspecsui, `npx uspecsui <folder>`, the current folder by default ([R-4])
2. System reads the [`Product`]s of the folder into a [`Hub`], each into its model, every file on a thread of its own ([Hub-BR-1], [R-1])
   - outcomes: new [`Hub`], new [`Product`]
3. System asks [`Git`] for the repo of the folder, and for its path in it ([BR-1])
4. System shows the window as the last run left it for the specification, or the Product page of the first [`Product`] when nothing is kept ([R-2], [R-5])

- ending: success

## 1a. The folder is not one

1. System says so in the terminal, `uspecsui: not a folder`, and stops with the exit code 1

- ending: fail

## 2a. A product is written in a newer version of specshub

1. System opens the [`Product`] as far as it reads it, and says in a notification that uspecsui reads an older version, with the command that updates it to copy

- ending: back
- back_to: 3

[G-1]: ../../../goals/G-1.md
[KB-2]: ../../../knowledge/KB-2.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`NpmPackage`]: ../../../channels/NpmPackage.md
[`CommandLine`]: ../../../channels/CommandLine.md
[`Window`]: ../../../channels/Window.md
[`Product`]: ../model/Product.md
[`Hub`]: ../model/Hub.md
[R-4]: ../../../normative/R-4.md
[Hub-BR-1]: ../model/Hub.md#hub-br-1-its-products
[R-1]: ../../../normative/R-1.md
[`Git`]: ../../../actors/Git.md
[BR-1]: ../../../normative/BR-1.md
[R-2]: ../../../normative/R-2.md
[R-5]: ../../../normative/R-5.md
