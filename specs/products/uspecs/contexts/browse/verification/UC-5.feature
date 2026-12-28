Feature: Search the hub

  @SC-10 @approved @implemented @UC-5-main
  Scenario: Names filters the tree in place
    Given the tree shows the product shop
    When the analyst types pay in the search, by Names
    Then the tree shows only the items whose ID or name holds pay, under the groups that lead to them, open, with the count of the rows

  @SC-11 @approved @implemented @UC-5-1a
  Scenario: Contents finds the lines that match
    Given the tree shows the product shop
    When the analyst types kitchen in the search, by Contents
    Then each item whose text holds kitchen shows with its lines that match under it
    And the box counts the matches in the items, as 8 in 4 items

  @SC-50 @approved @UC-5-main @R-5
  Scenario: The search of the hub finds in every section
    Given the specifications hub shop, with the project ordering-backend, its closed subsystem Payments, and its component OrderBill, and the rule set default of its Library
    When the analyst types order in the search, by Names
    Then the tree shows the items of the products whose ID or name holds order, and ordering-backend under Projects
    And Architecture and Payments open by themselves to OrderBill, and close again when the search is cleared
    And a section with nothing found is not shown

  @SC-55 @approved @implemented @UC-5-main @UC-5-R1
  Scenario: Names finds the files of a project by their names
    Given the specifications hub shop, with the project ordering-backend, whose Scope takes tabs/tabs.go and tabs/tabs.md, and whose .gitignore ignores tabs/tabs.log
    When the analyst types tabs. in the search, by Names
    Then the tree shows tabs.go and tabs.md under tabs/, open, under the component Tabs, whose path it is, under the Architecture of ordering-backend, each once, with no row of Scope, and not tabs.log
    And the box counts the rows that match, then the files, as 0 · 2 files

  @SC-56 @approved @implemented @UC-5-1a @UC-5-R1
  Scenario: Contents finds the lines of the files that match
    Given the specifications hub shop, with the project ordering-backend, whose file tabs/tabs.go holds func OpenTab on its line 12
    When the analyst types opentab in the search, by Contents
    Then the tree shows tabs.go under tabs/, under the component Tabs of ordering-backend, with its line 12 under it, 12 before it, OpenTab marked
    And the box counts the lines in the files after the matches in the items, and while the search runs, a bar moves under the box

  @SC-57 @approved @implemented @UC-5-1b @UC-5-R1
  Scenario: A line found opens the file at it
    Given the search by Contents for opentab, which found the line 12 of tabs/tabs.go
    When the analyst picks the line 12 under tabs.go
    Then the preview tab shows the page of tabs/tabs.go, scrolled to its line 12, OpenTab on it selected

  @SC-94 @approved @UC-5-main
  Scenario: Names finds an item by the ID of its open question
    Given the tree shows the product shop, whose UC-2 has the open question Q-12, and whose BR-4 has the decision Q-1
    When the analyst types Q-12 in the search, by Names
    Then the tree shows UC-2 alone, under the groups that lead to it
    And Q-1 in the search shows BR-4, for its decision, and UC-2, as Q-12 holds it

  @SC-116 @approved @implemented @UC-5-main @R-5
  Scenario: The search by Names finds a component of a design system of the Library
    Given the design system brand of the Library of shop, closed in the tree, with the components Badge and Button
    When the analyst types butt in the search, by Names
    Then the tree shows Button under brand, which opens by itself, under Design systems of the Library, and not Badge
    And once the search is cleared, brand is closed again, as it was

  @SC-118 @approved @implemented @UC-5-1a
  Scenario: The search by Contents finds a component of a design system of the Library by its tag
    Given the design system brand of the Library of shop, with the components Badge and Button, whose tag is brand-button
    When the analyst types brand-button in the search, by Contents
    Then the tree shows Button under brand, with its line that holds brand-button under it, and not Badge

  @SC-133 @approved @implemented @UC-5-main @R-5
  Scenario: Names finds a repository, with its projects
    Given the specifications hub shop, with the repository kitchen, closed in the tree, of the projects kitchen-web and menu, and the repository shop, of the project ordering-backend
    When the analyst types kitchen in the search, by Names
    Then the tree shows kitchen, open, with kitchen-web and menu, and not the repository shop
    And menu in the search shows kitchen, open, with menu alone
    And once the search is cleared, kitchen is closed again, as it was
