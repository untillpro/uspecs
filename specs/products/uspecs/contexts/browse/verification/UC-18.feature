Feature: Arrange the tabs

  @SC-39 @proposed @UC-18-main
  Scenario: A tab dragged onto a pinned tab is pinned there
    Given a pinned tab P, then three tabs, A, B, and C
    When the analyst drags C onto P
    Then the tabs are C, P, A, and B, C and P pinned

  @SC-40 @proposed @UC-18-1a
  Scenario: Pin from the menu, and unpin by the pin
    Given three tabs, A, B, and C, none pinned
    When the analyst right-clicks C, and chooses Pin
    Then the tabs are C, A, and B, and C has a pin in place of its ×
    And a click on the pin of C leaves the tabs C, A, and B, none pinned
