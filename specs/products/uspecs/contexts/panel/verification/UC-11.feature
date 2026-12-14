Feature: Go through the open questions and the problems

  @SC-22 @approved @UC-11-main @UC-11-R1
  Scenario: The open questions of the hub, by who answers them, whatever the tree shows
    Given the specifications hub shop, with 12 open questions, 2 of them for JaneDoe, one in the product ordering and one in the project ordering-backend, and the workset Payments shown
    When the analyst opens Open questions, and picks JaneDoe
    Then the panel lists the 2 questions of JaneDoe, ordering › first, then ordering-backend ›, and says 2 of 12

  @SC-23 @approved @UC-11-1a
  Scenario: The problems with the rule each breaks
    Given a use case of shop with a step that starts with no actor
    When the analyst opens Problems
    Then the panel lists its problem, with its file and line, ActionStep-BR-2, and its message

  @SC-51 @approved @UC-11-1b @UC-11-R1 @R-5
  Scenario: The count of a row writes its specification into the filter of the panel
    Given the specifications hub shop, whose product ordering has 1 problem and whose project ordering-backend has 1
    When the analyst clicks !1 on the row ordering in the tree
    Then the panel opens on Problems, its filter ordering › , and lists the problem of ordering alone, not that of ordering-backend
    And typing BR-11 after it narrows the list further, and an emptied filter lists the 2 problems of the hub
