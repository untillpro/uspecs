# Settings

What the analyst chooses for every window of uspecsui: its look, its appearance, the colours of the icons of the folders, and its zoom.

- status: approved
- type: Entity
- identity: one per user of the machine
- fields:
  - look: one of `Warm`, `CodeEditor`; `Warm` at first
  - appearance: one of `System`, `Light`, `Dark`; `System` at first, which is dark when the system says nothing
  - folder_icons: one of `Muted`, `ByRealm`; `Muted` at first
  - zoom: integer, how large the windows show everything, in percent, from 50 to 300; 100 at first

Kept apart from the state, so that a setting is never lost with the state of a window, nor the state taken for a setting.

## Rules

### Settings-BR-1: A setting missing takes its default

A setting missing, or of a value that uspecsui does not know, takes its default; a file of settings missing, or unreadable, is all defaults.

- upstreams:
  - [USPECSUI]
    - part: src/settings.rs, Settings
- status: approved

### Settings-BR-2: A setting changed, and the other runs

A setting changed applies at once to every window of its run of uspecsui, and to every run started after it; a run already open keeps its own.

- upstreams:
  - [Maxim]
- status: approved

A save writes the setting changed alone, so that another setting, which another run saved meanwhile, stays.

[USPECSUI]: ../../../origins/USPECSUI.md
[Maxim]: ../../../origins/Maxim.md
