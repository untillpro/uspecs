Feature: Close a tab

  @SC-14 @approved @UC-8-main
  Scenario: Closing the active tab goes to the tab used before it
    Given three tabs, A, B, and C, used in that order, C active
    When the analyst middle-clicks C
    Then C is closed, and B is active
    And when only one tab is left, it has no ×

  @SC-37 @proposed @UC-8-1a
  Scenario: Close Others keeps the tab of the menu, and the pinned tabs, and shows the tab of the menu
    Given a pinned tab P, then three tabs, A, B, and C, C active
    When the analyst right-clicks A, and chooses Close Others
    Then P and A are open, and A is active
    And Back shows C again

  @SC-38 @proposed @UC-8-1a
  Scenario: Close to the Right keeps the active tab when it is not to the right
    Given four tabs, A, B, C, and D, B active
    When the analyst right-clicks C, and chooses Close to the Right
    Then A, B, and C are open, and B is still active
