Feature: Go through the open questions, the format errors, and the code issues

  @SC-22 @approved @implemented @UC-11-main @UC-11-R1
  Scenario: The open questions of the hub, by who answers them, whatever the tree shows
    Given the specifications hub shop, with 12 open questions, 2 of them for JaneDoe, both of the severity medium, one in the product ordering and one in the project ordering-backend, and the workset Payments shown
    When the analyst opens Open questions, and picks JaneDoe
    Then the panel lists the 2 questions of JaneDoe, Where ordering first, then Where ordering-backend, and says 2 of 12

  @SC-23 @approved @implemented @UC-11-1a
  Scenario: The format errors with the rule each breaks
    Given a use case of shop with a step that starts with no actor
    When the analyst opens Format errors
    Then the panel lists its format error, with its file and line, ActionStep-BR-2, and its message

  @SC-51 @approved @implemented @UC-11-1b @UC-11-R1 @R-5
  Scenario: The count of a row writes its specification into the filter of the panel
    Given the specifications hub shop, whose product ordering has 1 format error and whose project ordering-backend has 1
    When the analyst clicks !1 on the row ordering in the tree
    Then the panel opens on Format errors, its filter ordering › , and lists the format error of ordering alone, not that of ordering-backend
    And typing BR-11 after it narrows the list further, and an emptied filter lists the 2 format errors of the hub

  @SC-86 @approved @implemented @UC-11-main
  Scenario: An open question with the kind of its semantic problem
    Given UC-2 of shop with the open question "**Q-3**: which cards does the shop take?", its owner [JaneDoe], its kind gap, and its severity high, and BR-4 with Q-4, of the kind contradiction
    When the analyst opens Open questions, and types contradiction in its filter
    Then the panel lists Q-4 of BR-4 alone, its Kind contradiction
    And an emptied filter lists Q-3 of UC-2 too, its Severity high, its Kind gap, and its question "which cards does the shop take?", with no kind in it
    And a filter Q-3 lists Q-3 alone

  @SC-88 @approved @implemented @UC-11-4a @UC-11-R2
  Scenario: Open questions copied for an agent
    Given UC-2 of shop with the open question Q-3 in line 21 of its file, of the kind gap and the severity high, its owner [JaneDoe], its question "which cards does the shop take?", and its quote, and 2 more open questions, one of them of the kind gap
    When the analyst types gap in the filter of Open questions, right-clicks the line of UC-2, and picks Copy
    Then the clipboard has "Open question: shop › payment, UC-2, Q-3", its file and line, specs/products/shop/contexts/payment/uc/UC-2.md:21, its severity, its kind, who answers it, its question, and its quote, with no line Proposed
    And Copy All Shown (2) copies the 2 questions of the kind gap, an empty line between them

  @SC-92 @approved @UC-11-main
  Scenario: The open questions high first, by their ID, and no decision among them
    Given the product shop, whose BR-2 has Q-1 of the severity low, whose UC-3 has Q-10 of the severity high, whose UC-4 has Q-2 of the severity high, whose UC-2 has Q-3, a decision, and whose BR-4 has a mark of an open question of before 0.35
    When the analyst opens Open questions
    Then the panel lists Q-2, Q-10, Q-1, then the mark of BR-4, each line Where shop first, then its ID, Q-2 and Q-10 in the colour of a caution, and not Q-3, and says 4 of 4

  @SC-103 @approved @implemented @UC-11-1c
  Scenario: The code issues of the projects, high first
    Given the specifications hub shop, whose project ordering-backend has I-1, of the severity medium, its owner [PaymentsTeam], and I-2, of the severity high
    When the analyst opens Code issues
    Then the panel lists I-2, in the colour of a caution, then I-1, each line Where ordering-backend first, then its ID, with what is wrong, who fixes it, what it leads to, and what fixes it, and says 2 of 2
    And a click on the line of I-1 opens the page of ordering-backend

  @SC-141 @approved @implemented @UC-11-1a
  Scenario: An approved use case with an open question is a format error
    Given the approved use case shop:UC-3, whose path 1a holds the open question Q-3
    When the analyst opens Format errors
    Then the panel lists the line of UC-3, with the rule SpecificationItem-BR-12, and says that an approved item has no open question, and that UC-3 has 1
    And once Q-3 is decided, the panel lists it no more
