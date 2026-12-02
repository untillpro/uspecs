Feature: Follow the changes of a specification

  @SC-4 @approved @UC-2-main @R-1
  Scenario: A file changed by an agent shows at once
    Given the window shows shop:UC-3
    When an agent renames UC-3 in its file
    Then the page of UC-3 shows its new name, and only that file is read again

  @SC-5 @approved @UC-2-1a
  Scenario: A product that a pull brings joins the hub
    Given the window is open on a hub with the product shop
    When a pull adds the product kiosk to the hub
    Then the switch of the heading Products lists kiosk too
