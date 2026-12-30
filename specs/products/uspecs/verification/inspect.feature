Feature: Inspect

  @SC-136 @approved @implemented @R-UX-4
  Scenario: Shift and a right click inspects any element of a window
    Given a release build of uspecsui, the page of an item of shop open
    When the analyst right-clicks a heading of the page with Shift held, and picks Inspect
    Then the developer tools open with that heading selected
    And Shift and a right click on a row of the tree, on a tab, and on a drawing shows the menu of the webview too, and no menu of uspecsui

  @SC-139 @approved @implemented @R-UX-4
  Scenario: F12 opens the developer tools
    Given a release build of uspecsui, the page of an interaction context of shop open
    When the analyst presses F12
    Then the developer tools of the window open
    And they open too when the focus is in the drawing

  @SC-137 @approved @implemented @R-UX-4
  Scenario: A right click alone never shows the menu of the webview
    Given a release build of uspecsui, the page of an interaction context of shop open
    When the analyst right-clicks the page
    Then only the menu of uspecsui shows, with Back and Forward
    And a right click on the header, or on the drawing, shows no menu
