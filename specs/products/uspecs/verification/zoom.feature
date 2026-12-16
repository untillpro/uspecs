Feature: The zoom

  @SC-74 @approved @implemented @R-UX-3
  Scenario: The keys of the zoom zoom every window, and the zoom stays
    Given the window of the hub shop at 100%, and the ER diagram of sales open in its window
    When the analyst presses Ctrl and + twice in the window of the hub
    Then both windows show everything at 125%, and settings.json has the zoom 125
    And Ctrl and - in the window of the diagram shows both at 110%
    And uspecsui started again shows its window at 110%
    And Ctrl and 0 shows it at 100%

  @SC-76 @approved @implemented @R-UX-3
  Scenario: The wheel with Ctrl zooms the window, and a bubble shows the zoom
    Given the page of the model of sales in shop, the window at 100%
    When the analyst turns the wheel up one notch over the tree with Ctrl held
    Then the window shows everything at 110%, settings.json has the zoom 110, and a bubble at the top right says 110%
    And turned on with no pause, the wheel zooms the window, also once the ER diagram is under the pointer
    And the bubble goes 3 seconds after the last notch, but not while the pointer is on it
    And its Reset shows the window at 100%
    And the wheel with Ctrl over the ER diagram, after a pause, zooms the diagram alone, with no bubble

  @SC-78 @approved @implemented @R-UX-3
  Scenario: A right-click menu stays whole in a window zoomed
    Given the page of the model of sales in shop, the window at 200%
    When the analyst right-clicks the page near its bottom right corner, and points at Open on Remote
    Then the menu and its submenu are whole in the window
    And so they are for a right click on a row of the tree, at the left of the window, and at 300%
    And at 100%, with room around the point clicked, the top left corner of the menu is at it

  @SC-75 @approved @implemented @R-UX-3
  Scenario: A diagram on a page is zoomed in its place
    Given the page of the model of sales in shop, its ER diagram fit to the width of the page
    When the analyst turns the wheel up over the diagram with Ctrl held
    Then the diagram is larger, the point under the pointer where it was, and the page has not scrolled
    And a drag moves the diagram in its place, and opens nothing
    And Fit shows it whole again
    And the wheel alone over it scrolls the page
    And a diagram of Mermaid in the text of an item is zoomed in the same way, by the same buttons
