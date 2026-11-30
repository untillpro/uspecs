Feature: Open a specification

  @SC-1 @approved @UC-1-main @R-2 @R-4 @R-5
  Scenario: A hub opens as it was closed
    Given a folder with products/, which holds the products shop and kiosk, whose window was last closed on shop:UC-3, scrolled to its paths
    When the analyst runs npx uspecsui on the folder
    Then the terminal is free once the window opens
    And the window shows shop:UC-3 where it was left, with the tree of shop as the format lays it out

  @SC-2 @approved @UC-1-1a @R-4
  Scenario: A folder that is not one is told in the terminal
    When the analyst runs npx uspecsui not-there
    Then the terminal says uspecsui: not a folder: not-there
    And the exit code is 1

  @SC-3 @approved @UC-1-2a
  Scenario: A product of a newer specshub opens with a notification
    Given a product whose README.md names specshub 0.12
    When the analyst opens it
    Then the window shows it as far as uspecsui reads it
    And a notification says that uspecsui reads 0.11, with npm install -g uspecsui@latest to copy
