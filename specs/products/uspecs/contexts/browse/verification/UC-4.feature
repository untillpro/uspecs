Feature: Open an item

  @SC-7 @approved @UC-4-main @UC-4-R1 @UC-4-R2
  Scenario: A click opens an entity in the preview tab
    Given the preview tab shows shop:UC-3
    When the analyst clicks the entity Payment in the tree
    Then the preview tab shows Payment, with its fields as a table, its identity first, and its states with the use cases that set them
    And the page lists what Payment links and what links it, by context, then by ID
    And no tab shows UC-3

  @SC-8 @approved @UC-4-1a @UC-4-R3 @UC-4-R15
  Scenario: Ctrl+click opens the Product page in a new tab
    Given the active tab shows shop:UC-3
    And the goal shop:G-1 has the use cases UC-1, its two Scenarios flagged @implemented and each of its paths with one, and UC-2, one of its two Scenarios flagged
    When the analyst Ctrl+clicks the first crumb of the breadcrumbs, the product shop
    Then a new regular tab after it shows the Product page of shop, with SpecsHub 0.14, then the bar of its sections, Goals, Format errors, and Open questions
    And Goals says that 1 of 2 use cases is implemented, and shows G-1, a half-filled ring, partly implemented, folded, with 1 of 2 use cases
    And a click on G-1 opens it to UC-1, a check in a ring, implemented, and UC-2, a half-filled ring, with 1 of 2 Scenarios
    And a click on UC-2 opens it to its Scenarios, each with the path that it checks, one implemented and one not implemented
    And the tab of UC-3 stays

  @SC-9 @approved @implemented @UC-4-1b @UC-4-R4
  Scenario: --open opens the page of a topic
    Given a product shop with the topic actors/guests
    When the analyst runs uspecsui --open shop:actors/guests on its folder
    Then the active tab shows the page of actors/guests, with the text of its index, and not its items, which the tree shows under it

  @SC-31 @approved @UC-4-main @UC-4-R6
  Scenario: The page of an interaction context draws it
    Given a product shop whose design has the channel Web, its shell naming the themes light and dark, and its interaction context Checkout, with the named drawings Open and Paid
    When the analyst opens shop:Web/Checkout
    Then its page draws Checkout with the design systems of shop, its drawing Open, in the theme light
    And a click on dark draws it again in the theme dark
    And a click on Paid draws the drawing Paid, and Anatomy opens its anatomy at Paid
    And its parts list each component with what it does, its steps, and the fields it shows
    And Navigation map opens the navigation map of Web in a window of its own

  @SC-32 @approved @UC-4-main @UC-4-R6
  Scenario: The page of a component draws it
    Given the component Web/OrderLines of shop, which the drawings Open and Paid of Checkout place, and ds/Button, which only Web/OrderLines uses
    When the analyst opens shop:Web/OrderLines
    Then its page draws the lines of the order alone, as Checkout, Open, places them, in the face and the colours of the frame of the Web
    And a click on Checkout · Paid draws them as Paid places them
    And the page of ds/Button draws it inside Web/OrderLines, and says so

  @SC-41 @approved @UC-4-main @UC-4-R7
  Scenario: The inline links of a body open what they name
    Given the rule shop:BR-4, whose body links the term QR code of the glossary, the section payment of it, the Feature UC-2.feature, a page outside, https://example.com/cards, and design/ds/tokens.css
    When the analyst clicks QR code on the page of BR-4
    Then the preview tab shows the glossary at QR code, its row marked, its section open, and the search cleared
    And a click on the section payment shows the glossary at its heading, the section open
    And a click on UC-2.feature shows the page of the Feature UC-2
    And the page outside is in the accent with an icon after it, and its URL as its tooltip, and a click opens it in the browser of the system
    And design/ds/tokens.css is drawn as written, its path as its tooltip, and a click on it opens nothing
    And the links of BR-4 list none of them

  @SC-42 @approved @UC-4-main @UC-4-R8 @UC-4-R15
  Scenario: The page of a use case has its sections apart, its paths first among them
    Given the use case shop:UC-1, its main path of three steps, the extension 3a, which fails, and the extension 2a, which goes back to step 1
    And its Scenarios SC-1, of the main path, flagged @implemented, and SC-2, of 2a, not flagged, and none of 3a
    When the analyst opens shop:UC-1
    Then its page shows, after its head, the bar of its sections, Conditions, Paths, Requirements, Scenarios, Upstream, Downstream, Names, and Named by, each with its count, and Conditions, its precondition and its guarantees, under it
    And its head says, after its status, 1 of 2 Scenarios implemented, with a half-filled ring
    And Scenarios lists SC-1 with main, implemented, SC-2 with 2a, not implemented, and 3a, no Scenario, and Downstream lists neither SC-1 nor SC-2
    And Paths shows the main path, a card with its label on a dark pill, the chip 2a under step 2, grey, and the chip 3a under step 3, red, then the card of each extension, its rail in the colour of how it ends
    And a click on the chip 3a scrolls the page to the card of 3a, under the bar, which marks Paths as it stays over the page
    And a click on the head of 3a folds it, and the icon Collapse extensions, at the right end of the head of Paths, folds 2a too and becomes Expand extensions
    And a click on Requirements in the bar goes to the requirements of UC-1, a card each
    And the icon Collapse all sections at the end of the bar folds every section to its head and becomes Expand all sections
    And a click on Paths in the bar then opens Paths alone, 3a and 2a still folded
    And Collapse all sections again, then Expand all sections, unfolds every section, 3a and 2a still folded

  @SC-43 @approved @UC-4-main @UC-4-R1
  Scenario: The page of an item has its sections, with a bar of them when it has two or more
    Given the value object shop:Tip, with two fields and the rule Tip-BR-1, whose upstream is G-1 and which a field of Payment links, and the requirement shop:R-1, whose upstream is G-1 and which nothing links
    When the analyst opens shop:Tip
    Then its page shows, after its head and its fields, the bar of its sections, Fields, Rules, Upstream, and Named by, each with its count, none in bold, and under it each section under a rule, its heading in capitals and its count
    And Rules shows Tip-BR-1, a card, with no heading of its own over it
    And a click on the head of Fields folds it, and a click on Upstream in the bar goes to Upstream, under the bar, which stays over the page
    And the icon Collapse all sections folds every section to its head and becomes Expand all sections, which unfolds them all
    And the page of R-1 shows its body, then Upstream, a section under a rule, and no bar

  @SC-46 @approved @UC-4-1c @UC-4-R10
  Scenario: A link of the Rules of a project opens the rule set in the Library
    Given the project ordering-backend of the specifications hub shop, which takes code-rules/default of the Library and has its own rule CR-1 in payments.md
    When the analyst opens ordering-backend in the tree
    Then it opens to Architecture, its count that of its parts, then Rules, its count 1, with no row of Scope, Architecture opening to the files at the root of its Scope, then its parts by name, and its page shows its root, its stack, and its owner, a link, and its sections Parts, folded, and Flows first, then Scope, then Requires and the rest of its file, then Rules
    And Rules shows a link code-rules/default, then the topic Payments, and under it CR-1
    And a click on code-rules/default selects default under Code rule sets of the Library, opens the rows above it, and shows its page in the preview tab

  @SC-47 @approved @UC-4-1d @UC-4-R11 @UC-4-R12
  Scenario: A component opens its own page, with its paths
    Given the project ordering-backend of the specifications hub shop, with the component Tabs, `tabs/`, and a diagram of its flows
    When the analyst picks Tabs, CMP, under the Architecture of ordering-backend in the tree
    Then the preview tab shows the page of Tabs: keeps the open tab of each table and its orders, ordering-backend, and its path tabs/, a link, and no list of its folders and files
    And the row of Tabs opens to the folders and files of tabs/
    And the page of the Architecture of ordering-backend shows Parts folded, and, opened by a click on its head, Tabs a line, a link to its page

  @SC-64 @approved @UC-4-1d @UC-4-R11
  Scenario: A subsystem with a file opens its own Architecture, with its flows
    Given the project ordering-backend of the specifications hub shop, with the subsystem Payments, `subsystems/payments.md`, its components Bill and Provider, and a diagram of its flows
    When the analyst picks Payments, SUB, under the Architecture of ordering-backend in the tree
    Then the preview tab shows the page of Payments: a subsystem of ordering-backend, a link, its description, its path payments/, Parts folded, Bill and Provider a line each once it is opened, and its Flows, its principle and its diagram drawn
    And the row of Payments opens to its own folders and files, then Bill and Provider, by name, with no row of Components or Subsystems

  @SC-77 @approved @implemented @UC-4-1d @UC-4-R11
  Scenario: A node of the diagram of an Architecture opens its page
    Given the project uspecsui of the specifications hub uspecs, whose diagram has its component Hub, its subsystem App, the project uspecs3, which it uses, the external system GitHub, the actor Analyst, and the technology node Specifications
    When the analyst opens the Architecture of uspecsui, and clicks Hub in the diagram
    Then the preview tab shows the page of Hub
    And a click on App shows the page of App, in whose diagram the node Launcher, Installer opens nothing
    And a click on uspecs3 shows the page of the project uspecs3, and one with Ctrl shows it in a regular tab
    And a click on GitHub, Analyst, or Specifications opens nothing, and a drag that starts on Hub moves the diagram and opens nothing
    And a click on Hub in the diagram expanded closes it, and shows the page of Hub

  @SC-82 @approved @implemented @UC-4-1c @UC-4-R10 @UC-4-R19
  Scenario: The page of a project links its owner, and the owners of its parts
    Given the project ordering-backend of the specifications hub shop, whose owner is JaneDoe, a Stakeholder of the Library, and JohnRoe owns its subsystem Payments and its component Tabs, how a bill is paid and closed
    When the analyst opens ordering-backend, and clicks JaneDoe, its Owner
    Then JaneDoe is selected under Origins of the Library, and the preview tab shows the page of JaneDoe
    And the page of ordering-backend shows Part owners, JohnRoe, how a bill is paid and closed, and Payments and Tabs, each a link
    And a click on Tabs there shows the page of Tabs

  @SC-83 @approved @implemented @UC-4-1d @UC-4-R11 @UC-4-R12 @UC-4-R19
  Scenario: The page of a component or a subsystem names its one owner
    Given the project ordering-backend, whose owner is JaneDoe, and JohnRoe owns its subsystem Payments, which has the component Bill, and its component Tabs
    When the analyst picks Tabs, under the Architecture of ordering-backend in the tree
    Then its page shows the Owner JohnRoe, a link
    And the page of Payments, and that of Bill, which no owner of parts names, show the Owner JohnRoe
    And the page of Server, which no owner of parts names, shows the Owner JaneDoe

  @SC-84 @approved @implemented @UC-4-main @UC-4-R19
  Scenario: The page of a Stakeholder of the Library lists what they own
    Given the projects ordering-backend and kitchen-web, kitchen-web owned by JohnRoe, who owns Payments and Tabs of ordering-backend too, how a bill is paid and closed
    When the analyst picks JohnRoe under Origins of the Library in the tree
    Then the preview tab shows the page of JohnRoe, with the section Owns, its count 2
    And it lists kitchen-web, then ordering-backend with how a bill is paid and closed, and Payments and Tabs
    And a click on ordering-backend shows the page of the project, and one on Payments there the page of Payments

  @SC-52 @approved @UC-4-1f @UC-4-R12
  Scenario: A folder opens under its component when first opened, the files at the root of the Scope under the project
    Given the project ordering-backend, whose Scope leaves out tools/, with go.mod and README.md at its root, and the components Server, `cmd/server/`, and Tabs, `tabs/`
    When the analyst opens ordering-backend in the tree
    Then it shows Architecture, then Rules, and Architecture opens to go.mod and README.md, then Server and Tabs, with no row of Scope, of tabs/, of cmd/, or of tools/
    And a click on the arrow of tabs/ under Tabs reads tabs/ and opens it to its folders and files
    And a click on tabs/ opens or closes it, and shows no page, as a folder has none
    And a link Scope on the page of ordering-backend shows the page of Scope, the root code/backend/ and its patterns, and no list of its folders and files

  @SC-53 @approved @UC-4-1f @UC-4-R12
  Scenario: A file opens read-only, at most its first megabyte
    Given the file tabs/tabs.go of ordering-backend, of 2 KB, the file fixtures/menu.json, of 3 MB, and the script scripts/release
    When the analyst picks tabs.go under Tabs in the tree
    Then the preview tab shows tabs/tabs.go, Tabs, 2 KB, and its text, read-only, with its line numbers, colored as Go, its keywords, strings, and comments each in its color
    And its breadcrumbs are shop and Projects, then the repository shop, ordering-backend, Architecture, and Tabs, each a link, then tabs/ and tabs.go, with no Scope
    And a right click on it offers Open File on Remote and Open in Editor
    And the page of fixtures/menu.json warns that it is too large, and shows its first megabyte alone
    And the page of scripts/release, with no extension and #!/bin/sh as its first line, shows its text colored as Bash

  @SC-48 @approved @UC-4-1e @UC-4-R9
  Scenario: The placeholder of an empty default says what it would hold
    Given the specifications hub shop, whose Library has no folder product-spec-rules/default
    When the analyst picks default under Product specification rule sets
    Then the preview tab shows its page: Product specification rule set, specs/library/product-spec-rules/default not yet, all products, no rules, and that its first rule makes it
    And the search does not find it, and it has no star

  @SC-49 @approved @UC-4-main @UC-4-R9
  Scenario: The page of a rule names its rule set and what it applies to
    Given the rule CR-1 of the code rule set default of the Library of shop, which holds for every project
    When the analyst picks CR-1 under default, under its topic
    Then its page shows the chip of its rule set, default, and the Library, its ID, its statement, and its status, its When and Applies to as its fields, and its Violation and its Fix
    And the breadcrumbs read shop, Library, Code rule sets, default, its topic, CR-1

  @SC-54 @approved @UC-4-main @UC-4-R13 @UC-4-R10
  Scenario: A deliverable names the project that builds it, and the project the deliverable
    Given the deliverable uspecsui of the specifications hub uspecs, built from the project uspecsui, and built by the project uspecs3-devops
    When the analyst picks uspecsui under Deliverables
    Then its page shows Kind, Delivered, Built from uspecsui, Built by uspecs3-devops, and Builds, each project a link
    And a click on uspecs3-devops shows the page of the project, whose fields show Builds uspecsui, a link to the deliverable
    And the page of the project uspecsui shows Deliverables uspecsui

  @SC-63 @approved @UC-4-main @UC-4-R14
  Scenario: A block of Mermaid is drawn as its diagram, and its text when it cannot be
    Given the project uspecsui, whose `## Flows` holds a block of Mermaid with a classDef technology, and an item whose body holds a block of Mermaid with an error
    When the analyst opens the Architecture of uspecsui, then the item
    Then the Flows show the diagram, centred and no wider than the page, in the theme of Mermaid of the appearance, default or dark, as GitHub draws it, and Specifications in the fill of technology
    And a switch of the appearance draws the diagram again in its theme
    And the page of the item shows the text of the block as code, and under it, muted, The diagram could not be drawn, and why

  @SC-65 @approved @implemented @UC-4-main @UC-4-R14
  Scenario: A diagram expands over the window
    Given the Architecture of uspecsui open, its Flows drawn, and Zoom out, Zoom in, Fit, Expand, and Copy shown at the top right of the diagram while the pointer is over it
    When the analyst clicks Expand
    Then the diagram shows over the window, fit to it, with Zoom out, Zoom in, Fit, Copy, and its close
    And the wheel zooms it at the pointer, a drag moves it, and Fit fits it again
    And Escape closes it, as its close and a click outside it do
    And Copy puts the text of the block on the clipboard, and shows a check for a moment

  @SC-71 @approved @implemented @UC-4-main @R-5
  Scenario: An element of a model is under what it is a part of
    Given the model of sales in shop: the entity Order owns OrderLine, which alone holds the value object OrderOption, Order and Cart both hold the value object Money, and OrderStatus is an enum
    When the analyst opens Model of sales in the tree, and picks OrderOption
    Then the preview tab shows the page of OrderOption
    And the tree shows OrderLine under Order, and OrderOption under OrderLine, both open at first, and Money and OrderStatus among the elements under none, each once
    And the arrow of Order closes it with all under it, and a link of a page to OrderLine opens it again
    And the search for orderoption, by Names, shows OrderOption under OrderLine and Order, and counts 1

  @SC-72 @approved @implemented @UC-4-main @UC-4-R16
  Scenario: The page of a model shows its ER diagram, and a filter narrows it
    Given the model of sales in shop, with 5 entities, which link 4 of other Contexts by 7 lines, OrderLine linking menu/Article and menu/Choice
    When the analyst opens the page of the model, types orderline in the filter of its diagram, and clicks the box menu/Article
    Then the preview tab shows the page of Article, of menu
    And the filter had left 3 boxes, OrderLine with a thick border, menu/Article, and menu/Choice, and said 3 of 9 entities and 2 of 7 links
    And Back shows the page of the model with orderline still in its filter

  @SC-73 @approved @implemented @UC-4-main @UC-4-R17
  Scenario: A box in the window of an ER diagram opens its entity in the main window
    Given the page of the model of sales in shop, with "Order" in quotes in the filter of its ER diagram
    When the analyst clicks Open in a window, then the box payment/Bill in the window that it opens
    Then the main window shows the page of Bill, of payment
    And the window, sales · ER diagram · uspecsui, stays as it was, its filter "Order", with Order and the entities that it links, and no line to OrderLine, which Order owns
    And a filter cleared in the window leaves that of the page as it is
    And a field added to Order that links guests/Guest draws the diagram in the window again, with a line to guests/Guest

  @SC-79 @approved @implemented @UC-4-main @UC-4-R18
  Scenario: The page of a Feature shows what each Scenario verifies
    Given the Feature UC-1.feature of sales in shop, its SC-1 tagged @UC-1-main and @UC-1-R1, and its SC-4 tagged @UC-1-3a and @UC-1-R9, a requirement that UC-1 does not have
    When the analyst picks the Feature in the tree
    Then the preview tab shows its Scenarios, and under the name of SC-1 Verifies, then UC-1-main and UC-1-R1, each a link
    And the tooltip of UC-1-R1 is its name, and that of UC-1-main The main path of UC-1 Place an order
    And under the name of SC-4, UC-1-3a is a link, and UC-1-R9 is as written, dotted under it, and opens nothing
    And a click on UC-1-R1 shows its page
    And the page of SC-1 shows the same line under its head, over its sections

  @SC-85 @approved @implemented @UC-4-main @UC-4-R20
  Scenario: The page of a requirement shows what it contradicts in its source
    Given the requirement R-2 of shop, with the upstream PRD, its part R-QR-9, and under it contradicts, "R-QR-9 says 24 hours; no table is served for longer than 12"
    And the use case UC-1, whose requirement UC-1-R1 states a contradiction with the PRD too
    When the analyst picks R-2 in the tree
    Then its page shows the section Contradictions, 1, with PRD, a link, R-QR-9, "R-QR-9 says 24 hours", and "no table is served for longer than 12"
    And R-2 has the sign not equal on its row in the tree and after its status, its tooltip contradicts PRD R-QR-9, and an item with no contradiction has none
    And a click on PRD shows the page of the PRD, whose table of what comes from it shows the sign at R-2
    And the page of UC-1 shows Contradictions, 1, with a link to UC-1-R1, the sign on the card of UC-1-R1, and UC-1 has the sign on its row in the tree

  @SC-89 @approved @implemented @UC-4-1g
  Scenario: --open with an ID that is not there leaves the window as it was
    Given the hub shop, with no use case UC-99, whose window was last closed on shop:UC-3, with shop:UC-1 in the preview tab
    When the analyst runs uspecsui --open shop:UC-99 on its folder
    Then the window shows its tabs as they were left, that of UC-3 active
    And a notification says that the specification has no shop:UC-99, which --open names

  @SC-90 @approved @implemented @UC-4-2a
  Scenario: The row of a page that a filter hides is in view once the filter is off
    Given Starred only is on, with shop:UC-1 starred, and a regular tab has shop:UC-3
    When the analyst clicks the tab of UC-3
    Then the page of UC-3 shows, and the tree still shows UC-1 alone, under what holds it
    And once the analyst turns Starred only off, the tree is open down to the row of UC-3, which is selected and in view

  @SC-91 @approved @implemented @UC-4-R15
  Scenario: An item that no Scenario verifies shows the progress that it writes
    Given the requirement shop:R-ARCH-1, approved, which no Scenario names, with - progress: verified among its fields
    And the use case shop:UC-5, approved, with no Scenario, with - progress: implemented, the only use case of the goal shop:G-2
    When the analyst opens shop:R-ARCH-1
    Then its head says, after its status, verified, with a filled check, and its fields show no Progress
    And the row of R-ARCH-1 in the tree has the same sign, and so has its row in a table of links
    And the head of shop:UC-5 says implemented, no Scenarios, with a check in a ring, and its page has no section Scenarios
    And Goals of the Product page shows G-2, a check in a ring, with 1 of 1 use case

  @SC-93 @approved @implemented @UC-4-main @UC-4-R1 @UC-4-R21
  Scenario: An open question and a decision in the body of an item
    Given the rule shop:BR-4, whose body holds Q-4, an ambiguity of the severity high, its owner [JaneDoe], with a quote, its problem, two readings and `…`, and a proposed answer, then Q-5, a decision of [Maxim] on 2026-12-01, and Q-6, a decision of `agent`, derived from a line of a file at a commit and from [UC-3]
    When the analyst picks BR-4
    Then its body shows Q-4 as a box in the colour of a caution, red, Q-4, high, ambiguity, and JaneDoe in its head, then its question, its quote set off as a quote, its problem, its readings as a list, `…` last, and its proposed answer
    And Q-5 as a quieter box, its question, Decided by Maxim on 2026-12-01, and the decision
    And Q-6 so too, but Decided by agent, in the colour of its rail, and, after Derived from, its two sources, a link to the file, and one to UC-3
    And the section Open questions lists Q-4 alone, with its severity

  @SC-104 @approved @implemented @UC-4-main @UC-4-R9 @UC-4-R22
  Scenario: The page of a design system of the Library shows its components
    Given the design system brand of the Library of the specifications hub shop, taken by the product shop, with the components Badge, described as "The state of an order, a word on a ground of its colour; Open is blue.", whose when is "the state of an order must be seen at a glance", and Button, whose when is "the guest confirms an order or pays it"
    And the interaction context Web/Menu of shop places Badge and Button, and Web/Checkout places Button, in its drawings Open and Paid
    When the analyst picks brand under Design systems of the Library
    Then the preview tab shows its page, with Taken by shop, then the section Components, its count 2, and a search box
    And a card each, by name: Badge, its thumbnail, its name, its tag brand-badge in mono, The state of an order, a word on a ground of its colour, When the state of an order must be seen at a glance, and used by 1; then Button, When the guest confirms an order or pays it, and used by 2, as Checkout counts once for its two drawings
    And the thumbnail of Badge draws it as Web/Menu places it, and that of Button as Web/Checkout, Open, the first place of its page, places it, each shrunk to fit its box

  @SC-105 @approved @implemented @UC-4-R22 @UC-4-R26
  Scenario: The page of a design system of a product shows its components, inside other components or used by none
    Given the design system web of the product shop, design/ds/web, with the components Button, which only Web/OrderLines draws, and Tip, which no interaction context places and no component draws
    And the interaction context Web/Checkout places Web/OrderLines
    When the analyst opens the page of design/ds/web
    Then its section Components counts 2, Button, then Tip
    And the card of Button says inside other components, its thumbnail Button drawn inside Web/OrderLines, as Checkout places it
    And the card of Tip shows No interaction context uses it in its box, and no line of how it is used

  @SC-106 @approved @implemented @UC-4-R22
  Scenario: The extension of a channel shows its components, a wide one cut, one of a window of its own as a placeholder, and the frame empty
    Given the extension of the design system of the channel Web of the product shop, design/channels/Web/ds, with the components Frame, the frame of the channel, Map, which draws only in a window of its own, OrderLines, which Checkout places as wide as its page, and Tip
    When the analyst opens the page of design/channels/Web/ds
    Then its section Components counts 4, a card each, by name, case aside: Frame, Map, OrderLines, Tip
    And the card of OrderLines draws the lines shrunk into its box, their text and their shape still readable
    And the card of Map shows Drawn in a window of its own in its box
    And the card of Frame draws the frame of Web empty, as the page of Frame draws it

  @SC-107 @approved @implemented @UC-4-R24
  Scenario: The search narrows the cards to those that hold its text
    Given the page of design/channels/Web/ds of shop, its section Components counting 3: Badge, its tag web-badge, Bill, described as "The bill of a table, with a badge of its state.", and Tip
    When the analyst types Badge in the search box of Components
    Then the section shows the cards of Badge and Bill alone, and its count reads 2 of 3
    And badge is marked in the name and the tag of Badge, and in the clause of Bill

  @SC-119 @approved @implemented @UC-4-R22 @UC-4-R24
  Scenario: A card shows when to choose its component, and the search matches it
    Given the page of design/channels/Web/ds of shop, its section Components counting 2: Badge, whose when is "the state of an order must be seen at a glance", and Tip, whose when is "a guest leaves a tip with the payment"
    When the analyst types glance in the search box of Components
    Then the section shows the card of Badge alone, its when after the label When, under the clause of its description, glance marked in it, and its count reads 1 of 2

  @SC-120 @approved @implemented @UC-4-R26
  Scenario: The cards of a design system show under the groups of its index
    Given the design system web of shop, design/ds/web, whose index of components/ has the groups Buttons, with Button, and Small within it, with IconButton, then Signs, with Badge, and Tip in no group
    When the analyst opens the page of design/ds/web
    Then the bar of the sections of the page shows the pills Buttons 2 and Signs 1, and none for Ungrouped
    And its section Components shows the heading Buttons 2 with the card of Button, the heading Small 1 with that of IconButton, the heading Signs 1 with that of Badge, and last the heading Ungrouped 1 with that of Tip

  @SC-121 @approved @implemented @UC-4-R26
  Scenario: A click on the heading of a group folds it
    Given the page of design/ds/web of shop, whose index of components/ has the groups Buttons, with Button, and Small within it, with IconButton, then Signs, with Badge, and Tip in no group
    When the analyst clicks the heading Buttons
    Then Buttons shows its heading alone, its count 2, its twisty turned, and its cards and Small hidden, and Signs and Ungrouped stay as they were

  @SC-122 @approved @implemented @UC-4-R26
  Scenario: The groups folded stay so when the page of the design system shows again
    Given the page of design/ds/web of shop with its group Buttons folded, then the page of another item opened in its tab
    When the analyst opens the page of design/ds/web again
    Then Buttons shows folded, and Signs and Ungrouped open

  @SC-123 @approved @implemented @UC-4-R26
  Scenario: The pill of a group opens it and brings it into view
    Given the page of design/ds/web of shop, its group Signs folded and out of view
    When the analyst clicks the pill Signs in the bar of the sections
    Then Signs shows open, with the card of Badge, the page scrolls to its heading, under the bar, and the pill Signs is marked

  @SC-124 @approved @implemented @UC-4-R24 @UC-4-R26
  Scenario: The search leaves out the groups with no match and opens a folded one that holds a match
    Given the page of design/ds/web of shop, whose index of components/ has the groups Buttons, with Button, and Small within it, with IconButton, then Signs, with Badge, and Tip in no group, its group Buttons folded
    When the analyst types button in the search box of Components
    Then Buttons shows open, its heading and its pill reading 2 of 2, Signs and Ungrouped are left out, the pill of Signs dimmed, reading 0 of 1, and the count of the section reads 2 of 4
    And once the search is cleared, Buttons shows folded again

  @SC-125 @approved @implemented @UC-4-R26 @R-5
  Scenario: The tree shows the groups of the components of a design system of the Library
    Given the design system brand of the Library of shop, whose index of components/ has the group Buttons, with Button, and Badge in no group
    When the analyst opens the row of brand in the tree
    Then it shows the row Buttons, closed, its count 1, then the row of Badge
    And a pick of Button on the page of brand opens the tree down to it, Buttons open

  @SC-126 @approved @implemented @UC-4-R26
  Scenario: The cards of a design system of the Library show under its groups, those in no group last
    Given the design system brand of the Library of shop, whose index of components/ has the group Buttons, with Button, and Badge in no group
    When the analyst picks brand under Design systems of the Library
    Then the bar of the sections shows the pill Buttons 1, and its section Components the heading Buttons 1 with the card of Button, and last the heading Ungrouped 1 with that of Badge

  @SC-127 @approved @implemented @UC-4-R26
  Scenario: A subfolder of components/ is a group, by the title of its index
    Given the design system web of shop, design/ds/web, whose components/ holds Button and the subfolder forms, its index titled Forms, with Field
    When the analyst opens the page of design/ds/web
    Then the bar of the sections shows the pill Forms 1, and its section Components the heading Forms 1 with the card of Field, and last the heading Ungrouped 1 with that of Button

  @SC-128 @approved @implemented @UC-4-R26 @R-5
  Scenario: The tree shows the groups of the components of a design system of a product
    Given the design system web of shop, design/ds/web, whose index of components/ has the group Signs, with Badge, and Tip in no group
    When the analyst opens the row of web in the tree
    Then it shows the row Signs, closed, its count 1, then the row of Tip

  @SC-129 @approved @implemented @UC-4-R26 @R-5
  Scenario: A click on the row of a group in the tree opens the page of the design system at the group
    Given the design system web of shop, design/ds/web, whose index of components/ has the groups Buttons, with Button, then Signs, with Badge, Signs folded on its page, and the page of another item open
    When the analyst clicks the row Signs under web in the tree
    Then the page of design/ds/web shows, Signs open, with the card of Badge, scrolled to its heading, under the bar, and the pill Signs is marked

  @SC-110 @approved @implemented @UC-4-R24
  Scenario: A search that no component holds says so
    Given the page of design/channels/Web/ds of shop, its section Components counting 3
    When the analyst types zebra in the search box of Components
    Then the section shows no card, and says No component holds “zebra”, and its count reads 0 of 3

  @SC-108 @approved @implemented @UC-4-main @UC-4-R22
  Scenario: A click on a card opens the page of its component in the preview tab
    Given the page of design/channels/Web/ds of shop in a regular tab, the row of Design of shop closed in the tree
    When the analyst clicks the card of OrderLines
    Then the preview tab shows the page of Web/OrderLines, and the tree is open down to its row, selected

  @SC-111 @approved @implemented @UC-4-main @UC-4-R22
  Scenario: A double click on a card opens the page of its component in a regular tab
    Given the page of design/channels/Web/ds of shop in a regular tab, and the preview tab showing shop:UC-1
    When the analyst double-clicks the card of Tip
    Then a regular tab shows the page of Web/Tip, its row selected in the tree, and no tab shows UC-1

  @SC-112 @approved @implemented @UC-4-R25
  Scenario: A thumbnail in a drawing of the section Components is no use of its component
    Given the channel Window of the product uspecs, whose interaction context Panel places Window/ContextMenu directly, and whose interaction context DesignSystem places Window/ContextMenu only as a thumbnail inside its section Components, which Window/DesignComponents draws
    When the analyst opens the page of design/channels/Window/ds
    Then the card of ContextMenu says used by 1, and its thumbnail draws it as Panel places it
    And the switch of the drawing on the page of Window/ContextMenu has the places of Panel alone, and none of DesignSystem
    And the card of DesignComponents draws the section with its boxes empty

  @SC-109 @approved @implemented @UC-4-main @UC-4-R23 @R-5
  Scenario: A design system of the Library opens in the tree to its components, each with a page of its own
    Given the design system brand of the Library of shop, with the components Badge and Button, which the interaction contexts Checkout, in its drawing Open, and Menu of the product shop place
    When the analyst opens brand under Design systems of the Library in the tree, closed at first, and picks Button under it
    Then brand shows Badge and Button under it, by name, case aside, each with its tile, CMP, its ID, its title, and its status
    And the preview tab shows the page of Button, its tag and its description, and its drawing, Checkout · Open first, then Menu
    And its breadcrumbs read shop, Library, Design systems, brand, Button

  @SC-113 @approved @implemented @R-5
  Scenario: Collapse all closes a design system of the Library
    Given the design system brand of the Library of shop, opened in the tree to Badge and Button
    When the analyst clicks Collapse all
    Then brand is closed, and Design systems stays open, a row per design system

  @SC-114 @approved @implemented @UC-4-R22
  Scenario: A design system of the Library that no product takes shows no use of its components
    Given the design system draft of the Library of shop, which no product takes, as no design names draft in - ds:, with the component Banner
    When the analyst opens the page of draft
    Then its section Components shows the card of Banner, No interaction context uses it in its box, and no line of how it is used

  @SC-117 @approved @implemented @UC-4-main @UC-4-R23
  Scenario: The page of a component of a design system that no product takes has no drawing
    Given the design system draft of the Library of shop, with the component Banner, as no design names draft in - ds:
    When the analyst picks Banner under draft, under Design systems of the Library in the tree
    Then the preview tab shows the page of Banner, its head, its tag, and its description, and no drawing

  @SC-115 @approved @implemented @UC-4-R22
  Scenario: A design system with no components says None
    Given the design system uspecs of the Library of the specifications hub uspecs, whose components are all in the extension of the channel Window
    When the analyst opens the page of uspecs under Design systems of the Library
    Then its page shows Taken by uspecs, and the section Components, its count 0, None

  @SC-130 @approved @implemented @UC-4-main @R-5 @Repository-BR-1 @Repository-BR-2
  Scenario: The projects of a hub are under their repositories
    Given the specifications hub shop, whose repos.yml lists the repositories kitchen and payments, with the project ordering-backend, root code/backend/, and the projects kitchen-web and kitchen-devops, roots .repos/kitchen/web/ and .repos/kitchen/.github/, and no repository mounted
    When the analyst opens the section Projects of the tree
    Then it shows kitchen, its count 2, payments, greyed, with no arrow and no count, and shop, its count 1, each closed, with the icon of a repository
    And a click on the arrow of kitchen opens it to kitchen-devops and kitchen-web, one level deeper, and shows no page
    And Collapse all closes kitchen, and Projects stays open

  @SC-131 @approved @implemented @UC-4-main @UC-4-R27
  Scenario: The page of a repository links its projects
    Given the repository kitchen of the specifications hub shop, not mounted, whose URL is https://github.com/acme/kitchen and default branch main, with the projects kitchen-web and kitchen-devops, and the repository payments, with none
    When the analyst clicks kitchen in the tree
    Then the preview tab shows its page: the URL, a link that opens it in the browser, the default branch main, and the section Projects, kitchen-devops and kitchen-web, each a link to its page, with its description
    And the page of payments shows No project of this repository has a specification yet.

  @SC-132 @approved @implemented @UC-4-main @UC-4-R10 @R-5
  Scenario: The page of a project links its repository and its code
    Given the project kitchen-web of the specifications hub shop, whose root is .repos/kitchen/web/, and the repository kitchen, https://github.com/acme/kitchen, default branch main, closed in the tree
    When the analyst opens kitchen-web by a link of a page
    Then its page shows Repository kitchen, a link to the page of kitchen, and URL https://github.com/acme/kitchen/tree/main/web, a link that opens it in the browser
    And its breadcrumbs are shop, Projects, kitchen, a link, and kitchen-web
    And the tree shows kitchen open, and kitchen-web selected under it

  @SC-140 @approved @implemented @UC-4-main @UC-4-R15 @R-5 @Item-BR-2 @Item-BR-3
  Scenario: The goals are a tree, and a goal counts the use cases of those that refine it
    Given the goal shop:G-2, which G-1 refines, and which has no use case of its own, and the requirement shop:R-3, whose upstream is G-1
    And the use case shop:UC-1, implemented, which names G-1, and shop:UC-2, not implemented, which names R-3 and not G-1
    When the analyst opens the Product page of shop
    Then Goals lists G-2 alone, a half-filled ring, with 1 of 2 use cases, and a click on it opens it to G-1, with 1 of 2 use cases, and a click on G-1 to UC-1 and UC-2, UC-2 through R-3
    And the tree has G-1 under G-2, one level deeper, and the arrow of G-2 closes it
    And the page of G-2 has the section Sub-goals, with G-1, and does not list it in Downstream
    And the page of G-1 has the section Use cases, with UC-1 and UC-2

  @SC-142 @approved @implemented @UC-4-main @UC-4-R15 @R-5 @Item-BR-3
  Scenario: A goal that refines two goals is in the tree once, under the first that it names
    Given the goals shop:G-1 and shop:G-2, and shop:G-3, which refines both, G-1 named first
    When the analyst opens the page of G-3 by a link
    Then the row of G-3 is marked in the tree, under G-1, and G-3 is not under G-2 there
    And a search of the tree for the name of G-3 finds one row
    And Goals of the Product page of shop has G-3 under G-1 and under G-2
    And with G-2 named first, the tree has G-3 under G-2 alone

  @SC-143 @approved @implemented @UC-4-main @R-5 @Item-BR-3
  Scenario: A requirement is under the one that it refines, the first that it names of two
    Given the requirements shop:R-1 and shop:R-2, in two topics, shop:R-3, which refines R-1, in the topic of R-2, and shop:R-4, which names the goal shop:G-1, then R-2, then R-1
    When the analyst opens the page of R-4 by a link
    Then the row of R-4 is marked in the tree, under R-2, and R-4 is not under R-1 there
    And R-3 is under R-1, one level deeper, in the topic of R-1, and not in that of R-2
    And a search of the tree for the name of R-4 finds one row
    And the page of R-1 has R-4 in Downstream

  @SC-150 @approved @implemented @UC-4-main @UC-4-R8
  Scenario: A step on one channel of several shows it
    Given the use case shop:UC-1, on the channels Kiosk and TableQR, and the extension 1a, whose step names the channel Kiosk
    When the analyst opens shop:UC-1
    Then the step of 1a shows on Kiosk under its text, before its outcomes
    And a click on Kiosk opens the page of the channel
    And the steps of the main path, which name no channel, show none

  @SC-174 @approved @UC-4-main @UC-4-R7
  Scenario: A link to a guide opens the guide
    Given the use case shop:UC-1, whose step 3 links guides/change.md#stage-what-is-agreed, a file in the Scope of the project shop-skill
    When the analyst clicks the link on the page of UC-1
    Then the preview tab shows the page of guides/change.md, at the heading Stage what is agreed
    And a link to a heading that the file does not have opens it at its top
