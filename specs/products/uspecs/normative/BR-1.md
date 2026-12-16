# BR-1: The state of a specification by its repo

What the window keeps of a specification is kept by its repo, the URL of its remote `origin`, and by the path in it of the folder of the [`Hub`], which is found from the folder opened, so that every checkout of the repo shares it; outside a repo, by that folder.

- upstreams:
  - [USPECSUI]
    - part: README.md, The window opens as it was closed
- status: approved

The URL loses its scheme, its user, its port, and its `.git`, and its host goes to lower case, so that `git@github.com:o/r.git` and `https://github.com/o/r` are one repo, `github.com/o/r`. A clone and a worktree of a repo are two checkouts of it. A hub that is a folder of products, in no specifications hub, has a state of its own, apart from that of each of its products opened alone, as VS Code keeps a workspace of several folders apart from each folder. A state kept by the folder is taken over by the first run under its repo; two windows open on two checkouts of one repo keep one state, the one saved last winning.

[`Hub`]: ../contexts/hub/model/Hub.md
[USPECSUI]: ../origins/USPECSUI.md
