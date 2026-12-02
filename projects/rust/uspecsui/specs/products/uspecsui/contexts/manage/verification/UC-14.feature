Feature: Check for updates

  @SC-28 @approved @UC-14-main
  Scenario: A newer uspecsui is out
    Given uspecsui 0.5.0, and npm has 0.6.0 as the latest
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that uspecsui 0.6.0 is out, and this is 0.5.0, with npm install -g uspecsui@latest to copy

  @SC-29 @approved @UC-14-2a
  Scenario: Npm cannot be reached
    Given the machine is offline
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that npm could not be reached, and why
