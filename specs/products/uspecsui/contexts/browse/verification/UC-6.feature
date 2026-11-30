Feature: Go back or forward

  @SC-12 @approved @UC-6-main
  Scenario: Back returns to the page before, where it was left
    Given the analyst scrolled shop:UC-3 to its paths, then Ctrl+clicked the entity Payment
    When the analyst presses Alt+Left
    Then the tab of UC-3 is active, scrolled to its paths
    And Alt+Right shows Payment again
