Feature: Go through the open questions and the problems

  @SC-22 @approved @implemented @UC-11-main @UC-11-R1
  Scenario: The open questions of the hub, by who answers them, whatever the tree shows
    Given the specifications hub shop, with 12 open questions, 2 of them for JaneDoe, one in the product ordering and one in the project ordering-backend, and the workset Payments shown
    When the analyst opens Open questions, and picks JaneDoe
    Then the panel lists the 2 questions of JaneDoe, ordering › first, then ordering-backend ›, and says 2 of 12

  @SC-23 @approved @implemented @UC-11-1a
  Scenario: The problems with the rule each breaks
    Given a use case of shop with a step that starts with no actor
    When the analyst opens Problems
    Then the panel lists its problem, with its file and line, ActionStep-BR-2, and its message

  @SC-51 @approved @implemented @UC-11-1b @UC-11-R1 @R-5
  Scenario: The count of a row writes its specification into the filter of the panel
    Given the specifications hub shop, whose product ordering has 1 problem and whose project ordering-backend has 1
    When the analyst clicks !1 on the row ordering in the tree
    Then the panel opens on Problems, its filter ordering › , and lists the problem of ordering alone, not that of ordering-backend
    And typing BR-11 after it narrows the list further, and an emptied filter lists the 2 problems of the hub

  @SC-86 @approved @implemented @UC-11-main
  Scenario: An open question with the kind of its semantic problem
    Given UC-2 of shop with the mark "// TODO([JaneDoe]): gap: which cards does the shop take?", and BR-4 with a mark of the kind contradiction
    When the analyst opens Open questions, and types contradiction in its filter
    Then the panel lists the question of BR-4 alone, its Kind contradiction
    And an emptied filter lists the question of UC-2 too, its Kind gap, and its question "which cards does the shop take?", with no kind in it

  @SC-88 @approved @implemented @UC-11-4a @UC-11-R2
  Scenario: Open questions copied for an agent
    Given UC-2 of shop with the mark "// TODO([JaneDoe]): gap: which cards does the shop take?" in line 21 of its file, and 2 more open questions, one of them of the kind gap
    When the analyst types gap in the filter of Open questions, right-clicks the line of UC-2, and picks Copy
    Then the clipboard has "Open question: shop › payment, UC-2", its file and line, specs/products/shop/contexts/payment/uc/UC-2.md:21, its kind, who answers it, and its question, with no line Proposed
    And Copy All Shown (2) copies the 2 questions of the kind gap, an empty line between them
