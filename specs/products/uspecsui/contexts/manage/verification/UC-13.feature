Feature: Change the look

  @SC-27 @approved @UC-13-main
  Scenario: A look chosen applies at once, and stays
    Given the window in the look Warm, and a settings.json with a key of a later build
    When the analyst picks Code editor under Themes
    Then the window takes the look Code editor at once
    And settings.json has the look code, and the key of the later build still
