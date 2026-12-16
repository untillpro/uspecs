Feature: A profile of its own

  @SC-87 @approved @implemented @R-8
  Scenario: A run with a profile leaves the files of the person as they are
    Given the window of the person in the look Warm, and a folder p1 whose settings.json has the appearance dark
    When a developer runs uspecsui --profile p1 on the hub shop, and picks Code editor under Themes
    Then the window opens dark, its title starts with uspecsui [p1], and it takes the look Code editor
    And p1 holds settings.json with the look code, state.json, and the log of the run
    And the settings, the state, and the log of the person are as they were
    And uspecsui --profile on a file, not a folder, ends with an error, and opens no window
