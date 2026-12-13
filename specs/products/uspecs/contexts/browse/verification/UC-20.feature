Feature: Find in the page

  @SC-59 @proposed @UC-20-main
  Scenario: Ctrl+F marks every match on the page, and Escape takes the marks away
    Given the page of UC-5 in the active tab, the focus in the tree
    When the analyst presses Ctrl+F, and types "file"
    Then the box of Find shows at the top right of the editor, with "1 of 25"
    And every match is marked, the first under the top of the page stronger and in view
    And when the analyst presses Escape, the box and the marks are gone

  @SC-60 @proposed @UC-20-4a
  Scenario: Enter steps through the matches, and a folded section unfolds when its match is current
    Given the page of UC-5, its section Conditions folded
    When the analyst presses Ctrl+F, and types "minimal guarantee"
    Then the box shows "1 of 1"
    And Conditions unfolds, and its match is in view

  @SC-61 @proposed @UC-20-main
  Scenario: A match over the words of colored code is found
    Given the page of the file src/main.rs of the project uspecsui
    When the analyst presses Ctrl+F, and types "fn main"
    Then the box shows "1 of 1", and the line of fn main is in view, its match marked

  @SC-62 @proposed @UC-20-1a
  Scenario: Ctrl+Shift+F goes to the search of the tree by Contents
    Given the search of the tree by Names
    When the analyst presses Ctrl+Shift+F
    Then the search of the tree is by Contents, the focus in it
