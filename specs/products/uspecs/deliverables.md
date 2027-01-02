# Deliverables

## Overview

uspecs is delivered as an app, `uspecsui`, and a plugin, `specshub-plugin`. `uspecsui` is a desktop app on the machine of the analyst: it reads the files of the specifications from a folder, live as people and agents write them, and runs coding agents in terminals beside them; it asks git where a folder is on its remote, and npm whether a newer version is out, or GitHub whether a newer alpha build is. `specshub-plugin` is the plugin of the coding agents of the product team: it brings the skill, with the commands that the agent runs on the files of the specifications and on the code; most of what the skill does is not described yet.

## Reading

The analyst reads the specifications in the window, while agents write them.

```mermaid
flowchart TD
  analyst(["Analyst"]):::business
  agent["CodingAgent"]:::external
  app["uspecsui"]:::application
  files[("Specification files")]:::technology
  git["Git"]:::external
  npm["Npm"]:::external
  github["GitHub"]:::external
  analyst -->|clicks, searches, prompts| app
  app -->|prompts| agent
  agent -->|edits| files
  files -->|Markdown, changes| app
  git -->|remote, path| app
  npm -->|latest version| app
  github -->|commit of the newest alpha| app
  classDef business fill:#FFFFB5,color:#333
  classDef application fill:#B5FFFF,color:#333
  classDef technology fill:#C9E7B7,color:#333
  classDef external fill:#B5FFFF,color:#333,stroke-dasharray:5 5
```

## Commands

The coding agent runs the commands of the skill, for the product team.

```mermaid
flowchart TD
  team(["ProductTeam"]):::business
  agent["CodingAgent"]:::external
  plugin["specshub-plugin"]:::application
  files[("Specification files")]:::technology
  code[("Code of the projects")]:::technology
  git["Git"]:::external
  team -->|asks| agent
  agent -->|commands| plugin
  plugin -->|results, errors, what to do| agent
  files -->|Markdown| plugin
  code -->|files| plugin
  git -->|changes since the default branch| plugin
  classDef business fill:#FFFFB5,color:#333
  classDef application fill:#B5FFFF,color:#333
  classDef technology fill:#C9E7B7,color:#333
  classDef external fill:#B5FFFF,color:#333,stroke-dasharray:5 5
```

## Deliverables

- [uspecsui](../../deliverables/uspecsui.md): the window in which the analyst reads the specifications, and runs coding agents beside them; channels: Window
- [specshub-plugin](../../deliverables/specshub-plugin.md): brings the skill by which a coding agent works with specifications and code; channels: SpecsHubSkill
