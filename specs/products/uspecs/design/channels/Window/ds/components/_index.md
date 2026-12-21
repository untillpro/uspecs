# Components

A component is a reusable part of the screens of the channels, drawn by a custom element and styled from the tokens.

## Window: the frame, its bars and tabs, and what floats over it

| ID                      | Name               | When                                                                                                               | Tag                | Status   |
| ----------------------- | ------------------ | ------------------------------------------------------------------------------------------------------------------ | ------------------ | -------- |
| [`Window/ContextMenu`]  | Right-click menu   | a thing in the window has commands of its own, which a right click on it asks for                                  | `win-context-menu` | approved |
| [`Window/EditorTabs`]   | Tabs               | several pages are open, and the person must see which one they are on, and move between them                       | `win-editor-tabs`  | approved |
| [`Window/FindBar`]      | Find in the page   | the person looks for a text within the page open, whatever page it is                                              | `win-find-bar`     | proposed |
| [`Window/Frame`]        | Window frame       | a screen of the channel is drawn, as everything else goes inside it                                                | `win-frame`        | approved |
| [`Window/ManageMenu`]   | Manage menu        | the person changes how uspecsui itself looks, or asks for its log or its updates, whatever page is open            | `win-manage-menu`  | approved |
| [`Window/Notification`] | Notification       | something about uspecsui itself, such as a newer version, must reach the person on any page, without stopping them | `win-notification` | approved |
| [`Window/PageWindow`]   | Page window        | the person opens a page that the checker wrote, an anatomy or a navigation map, to keep it beside the main window  | `win-page-window`  | approved |
| [`Window/PanelTabs`]    | Panel              | the person works through what is wrong or unanswered in the whole hub, or reads the log, while a page stays open   | `win-panel`        | approved |
| [`Window/ZoomBubble`]   | Zoom of the window | the zoom of the whole window changes, and the person may want it back at 100%                                      | `win-zoom-bubble`  | approved |

## Side bar: the tree of the hub, its search, and its worksets

| ID                    | Name               | When                                                                                       | Tag               | Status   |
| --------------------- | ------------------ | ------------------------------------------------------------------------------------------ | ----------------- | -------- |
| [`Window/SpecSearch`] | Search of the tree | the person looks for an item or a file anywhere in the hub, by its name or by a text in it | `win-spec-search` | approved |
| [`Window/SpecTree`]   | Tree               | the person browses the hub to find a page, or must see where the page open belongs         | `win-spec-tree`   | approved |
| [`Window/Worksets`]   | Bar of the tree    | the person wants the tree to show only what they work on, their starred items or a workset | `win-worksets`    | approved |

## Page: the parts of a page, of an item, of a file of a project, or of the glossary

| ID                         | Name                  | When                                                                                                                | Tag                    | Status   |
| -------------------------- | --------------------- | ------------------------------------------------------------------------------------------------------------------- | ---------------------- | -------- |
| [`Window/FieldsTable`]     | Fields table          | the person must know what data a model element holds, and of what type each field is                                | `win-fields-table`     | approved |
| [`Window/FileView`]        | File view             | the person opens a file of a project, not an item of a specification                                                | `win-file-view`        | approved |
| [`Window/GlossaryTerms`]   | Terms of the glossary | the person looks up what the words of a product mean, one of them or all                                            | `win-glossary`         | proposed |
| [`Window/ItemBody`]        | Item body             | an item or an index says more than its description and its fields, in paragraphs, lists, tables, or code            | `win-item-body`        | approved |
| [`Window/ItemHeader`]      | Item header           | a page opens, and the person must see first what it is about, and how far it is agreed and implemented              | `win-item-header`      | approved |
| [`Window/ItemTable`]       | Item table            | a page lists items, groups, or format errors that the thing of the page does not link itself, such as what links it | `win-item-table`       | approved |
| [`Window/OpenQuestion`]    | Open question         | the body of an item, a path, or a term of the glossary holds an open question or a decision                         | `win-open-question`    | approved |
| [`Window/PageSection`]     | Section of a page     | a page has a part with a subject of its own, which the person may want to fold away                                 | `win-page-section`     | approved |
| [`Window/PageSections`]    | Bar of the sections   | a page has two sections or more, and the person must get to one without scrolling for it                            | `win-page-sections`    | approved |
| [`Window/PartsTable`]      | Parts table           | the person must know which components an interaction context is made of, and what each does there                   | `win-parts-table`      | approved |
| [`Window/RequirementCard`] | Requirement card      | a requirement, a rule, or a grant is read in full on the page of what holds it, not on one of its own               | `win-requirement-card` | approved |
| [`Window/TraceLinks`]      | Links                 | the person must know what the item of the page comes from, or which items it names                                  | `win-trace-links`      | approved |

## Use cases and Scenarios: the paths of a use case, its Scenarios, and how far they are implemented

| ID                           | Name                      | When                                                                                            | Tag                     | Status   |
| ---------------------------- | ------------------------- | ----------------------------------------------------------------------------------------------- | ----------------------- | -------- |
| [`Window/ProgressList`]      | List of the progress      | the person asks how far a product, a goal, or a use case is implemented, and what is missing    | `win-progress-list`     | approved |
| [`Window/Scenario`]          | Scenario of a Feature     | the page of a Feature must show one of its Scenarios whole, with what it verifies and its steps | `win-scenario`          | approved |
| [`Window/ScenarioSteps`]     | Steps of a Scenario       | the person reads what happens in a Scenario, step by step                                       | `win-scenario-steps`    | approved |
| [`Window/ScenarioVerifies`]  | What a Scenario verifies  | the person must know which paths and requirements a Scenario checks                             | `win-scenario-verifies` | approved |
| [`Window/ScenariosHeading`]  | Heading of the Scenarios  | the Scenarios of a Feature begin on its page, under its description                             | `win-scenarios-heading` | approved |
| [`Window/UseCaseConditions`] | Conditions of a use case  | the person must know what holds before a use case starts, and what it guarantees when it ends   | `win-uc-conditions`     | approved |
| [`Window/UseCasePath`]       | Use case path             | the person reads how a use case runs, its main path or one of its extensions, step by step      | `win-uc-path`           | approved |
| [`Window/UseCaseSubhead`]    | Heading of the extensions | the main path of a use case ends on its page, and its extensions begin                          | `win-uc-subhead`        | approved |

## Drawings and diagrams: what draws an interaction context, a design system, or a diagram

| ID                          | Name                           | When                                                                                                                       | Tag                     | Status   |
| --------------------------- | ------------------------------ | -------------------------------------------------------------------------------------------------------------------------- | ----------------------- | -------- |
| [`Window/DesignComponents`] | Components of a design system  | a design system is read, and the person must see its components side by side, as each looks, to find one                   | `win-design-components` | approved |
| [`Window/Diagram`]          | a diagram of Mermaid, expanded | a text of the specification holds a block of Mermaid                                                                       | `win-diagram`           | approved |
| [`Window/Drawing`]          | Drawing                        | the person must see how an interaction context or a component of the product looks, in its themes, layouts, and situations | `win-drawing`           | approved |
| [`Window/ERDiagram`]        | ER diagram in its window       | the person studies how the entities of a model are linked, beside the page they read, in a window of its own               | `win-er-diagram`        | approved |
| [`Window/ERPreview`]        | Preview of an ER diagram       | the page of a model must show at a glance how its entities are linked, before the person opens the diagram in a window     | `win-er-preview`        | approved |

## Signs: the small marks of what an item is, and how it stands

| ID                         | Name                    | When                                                                                                                             | Tag                    | Status   |
| -------------------------- | ----------------------- | -------------------------------------------------------------------------------------------------------------------------------- | ---------------------- | -------- |
| [`Window/ContradictsSign`] | Sign of a contradiction | an item is listed, or heads its page, and it departs from one of its sources on purpose                                          | `win-contradicts-sign` | approved |
| [`Window/KindTile`]        | Kind tile               | an item or a folder is named where things of several kinds are mixed, and its kind must be told at a glance                      | `win-kind-tile`        | approved |
| [`Window/ProgressSign`]    | Sign of the progress    | one goal, use case, Scenario, path, or item that writes its progress is named, and how far it is implemented must show beside it | `win-progress-sign`    | approved |
| [`Window/StatusBadge`]     | Status badge            | the status of an item or the ending of a path must be told at a glance                                                           | `win-status-badge`     | approved |

[`Window/ContextMenu`]: ContextMenu.md
[`Window/EditorTabs`]: EditorTabs.md
[`Window/FindBar`]: FindBar.md
[`Window/Frame`]: Frame.md
[`Window/ManageMenu`]: ManageMenu.md
[`Window/Notification`]: Notification.md
[`Window/PageWindow`]: PageWindow.md
[`Window/PanelTabs`]: PanelTabs.md
[`Window/ZoomBubble`]: ZoomBubble.md
[`Window/SpecSearch`]: SpecSearch.md
[`Window/SpecTree`]: SpecTree.md
[`Window/Worksets`]: Worksets.md
[`Window/FieldsTable`]: FieldsTable.md
[`Window/FileView`]: FileView.md
[`Window/GlossaryTerms`]: GlossaryTerms.md
[`Window/ItemBody`]: ItemBody.md
[`Window/ItemHeader`]: ItemHeader.md
[`Window/ItemTable`]: ItemTable.md
[`Window/OpenQuestion`]: OpenQuestion.md
[`Window/PageSection`]: PageSection.md
[`Window/PageSections`]: PageSections.md
[`Window/PartsTable`]: PartsTable.md
[`Window/RequirementCard`]: RequirementCard.md
[`Window/TraceLinks`]: TraceLinks.md
[`Window/ProgressList`]: ProgressList.md
[`Window/Scenario`]: Scenario.md
[`Window/ScenarioSteps`]: ScenarioSteps.md
[`Window/ScenarioVerifies`]: ScenarioVerifies.md
[`Window/ScenariosHeading`]: ScenariosHeading.md
[`Window/UseCaseConditions`]: UseCaseConditions.md
[`Window/UseCasePath`]: UseCasePath.md
[`Window/UseCaseSubhead`]: UseCaseSubhead.md
[`Window/DesignComponents`]: DesignComponents.md
[`Window/Diagram`]: Diagram.md
[`Window/Drawing`]: Drawing.md
[`Window/ERDiagram`]: ERDiagram.md
[`Window/ERPreview`]: ERPreview.md
[`Window/ContradictsSign`]: ContradictsSign.md
[`Window/KindTile`]: KindTile.md
[`Window/ProgressSign`]: ProgressSign.md
[`Window/StatusBadge`]: StatusBadge.md
