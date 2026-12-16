# UC-2: Follow the changes of a specification

The window shows the hub as its files are now, while the analyst, or an agent, writes them. // TODO([Maxim]): gap: what happens to a tab whose page is deleted or renamed while the window is open, as a switch of the branch does to many at once, and to Back when it reaches such a page ([UC-6])? Proposed: the tab closes, and comes back with the branch; Back skips the page

- upstreams:
  - [G-2]
  - [USPECSUI]
    - part: README.md, The window follows the files, and A specifications hub; src/watch.rs
- status: approved
- primary_actor: [`Analyst`]
- channels: [`Window`]
- precondition: The window is open on a [`Hub`]
- success_guarantee: The window shows the [`Hub`] as its files are now
- minimal_guarantee: The window shows the [`Hub`] as its files were last read

## main

1. [`Analyst`] changes files of the [`Hub`], of a product, of the Library, of a deliverable, or of a project, or its `hub.yml`, by hand or through a [`CodingAgent`]
2. System reads again, once the files have been quiet for 50 ms, only the files of a product that changed, and the Library, the deliverables, and the projects whole, but not for a change under a name that starts with a dot, such as `.git` or `.overview.md`, the `hub.yml` of the hub excepted, and shows the [`Hub`], with each [`Product`] in it, as it is now ([R-1])
   - outcomes: [`Hub`], [`Product`]

- ending: success

## 1a. A product comes or goes, by a pull or a switch of the branch

1. System adds the [`Product`] to the [`Hub`], with a model of its own, or drops it from the hub
   - outcomes: [`Hub`].products

- ending: success

[Maxim]: ../../../origins/Maxim.md
[UC-6]: ../../browse/uc/UC-6.md
[G-2]: ../../../goals/G-2.md
[USPECSUI]: ../../../origins/USPECSUI.md
[`Analyst`]: ../../../actors/Analyst.md
[`Window`]: ../../../channels/Window.md
[`Hub`]: ../model/Hub.md
[`CodingAgent`]: ../../../actors/CodingAgent.md
[`Product`]: ../model/Product.md
[R-1]: ../../../normative/R-1.md
