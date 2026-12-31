Feature: Open a specification

  @SC-1 @approved @UC-1-main @R-2 @R-4 @R-5
  Scenario: A hub opens as it was closed
    Given a folder with products/, which holds the products shop and kiosk, whose window was last closed on shop:UC-3, scrolled to its paths
    When the analyst runs npx uspecsui on the folder
    Then the terminal is free once the window opens
    And the window shows shop:UC-3 where it was left, with the tree of shop as the format lays it out

  @SC-2 @approved @implemented @UC-1-1a @R-4
  Scenario: A folder that is not one is told in the terminal
    When the analyst runs npx uspecsui not-there
    Then the terminal says uspecsui: not a folder: not-there
    And the exit code is 1

  @SC-3 @approved @implemented @UC-1-2a
  Scenario: A product of a newer SpecsHub opens with a notification
    Given a hub that names a newer SpecsHub than uspecsui reads, with the product shop
    When the analyst opens it
    Then the window shows shop as far as uspecsui reads it
    And a notification says that shop is written in the version of the hub, and that uspecsui reads an older one, with npm install -g uspecsui@latest to copy

  @SC-44 @approved @implemented @UC-1-2b @R-5
  Scenario: A specifications hub opens whole, its products, its Library, its deliverables, and its projects
    Given the specifications hub shop, whose hub.yml names specs/products, specs/deliverables, specs/projects, and specs/library
    When the analyst opens it
    Then the tree shows the line of the hub, shop, then the sections Products, Library, Deliverables, and Projects, each with its count
    And Products has a row per product, and no switch of a product is shown

  @SC-45 @approved @implemented @UC-1-2c
  Scenario: A specifications hub with no folder of its Library opens with the Library empty
    Given the specifications hub shop with no folder specs/library, and a path of hub.yml that names no specification
    When the analyst opens it
    Then the panel shows a problem for the path, as uspecs.py reports it
    And the Library shows Design systems, then the three kinds of rule sets, each with its default, muted and in italics, empty
