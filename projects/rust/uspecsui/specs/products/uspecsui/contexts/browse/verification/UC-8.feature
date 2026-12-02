Feature: Close a tab

  @SC-14 @approved @UC-8-main
  Scenario: Closing the active tab goes to the tab used before it
    Given three tabs, A, B, and C, used in that order, C active
    When the analyst middle-clicks C
    Then C is closed, and B is active
    And when only one tab is left, it has no ×
