Feature: Go through the open questions and the problems

  @SC-22 @approved @UC-11-main
  Scenario: The open questions of a workset, by who answers them
    Given the workset Payments is shown, and its items have 3 of the 12 open questions of shop, 2 of them for JaneDoe
    When the analyst opens Open questions, and picks JaneDoe
    Then the panel lists the 2 questions of JaneDoe in Payments, and says 3 of 12 before the filter

  @SC-23 @approved @UC-11-1a
  Scenario: The problems with the rule each breaks
    Given a use case of shop with a step that starts with no actor
    When the analyst opens Problems
    Then the panel lists its problem, with its file and line, ActionStep-BR-2, and its message
