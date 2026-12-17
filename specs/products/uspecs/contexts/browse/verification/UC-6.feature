Feature: Go back or forward

  @SC-12 @approved @implemented @UC-6-main
  Scenario: Back returns to the page before, where it was left
    Given the analyst scrolled shop:UC-3 to its paths, then Ctrl+clicked the entity Payment
    When the analyst presses the key Back of the system, ⌘[ on macOS or Alt+Left elsewhere
    Then the tab of UC-3 is active, scrolled to its paths
    And the key Forward, ⌘] or Alt+Right, shows Payment again

  @SC-33 @proposed @UC-6-1
  Scenario: The menu of a right click on the page goes back
    Given the analyst opened shop:UC-3, then the entity Payment
    When the analyst right-clicks the page of Payment, and chooses Back, which names its key
    Then the page of UC-3 shows

  @SC-34 @proposed @UC-6-1a
  Scenario: A hold on Back lists the history, and a page of it is reached in one move
    Given the analyst opened shop:UC-1, then shop:UC-2, then shop:UC-3
    When the analyst holds the button Back, and picks UC-1, the second page of the list after UC-2
    Then the page of UC-1 shows
    And the list of Forward holds UC-2, then UC-3
