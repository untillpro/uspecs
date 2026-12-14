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

  @SC-66 @approved @UC-14-2b
  Scenario: A newer alpha is out
    Given uspecsui 0.9.0-alpha, built from the commit 1111111, and the tag uspecsui-alpha on GitHub names the commit 2222222
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that a newer alpha is out, built from 2222222, and this one is built from 1111111, with the command that installs it to copy, and a button that opens the release page

  @SC-67 @approved @UC-14-2b
  Scenario: This alpha is the newest
    Given uspecsui 0.9.0-alpha, built from the commit that the tag uspecsui-alpha on GitHub names
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that this alpha is the newest

  @SC-68 @approved @UC-14-2b1a
  Scenario: A local build
    Given uspecsui 0.9.0-alpha, built on the machine
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that this is a local build, of no alpha, and that there is nothing to check, and GitHub is not asked

  @SC-69 @approved @UC-14-2b1b
  Scenario: GitHub cannot be reached
    Given uspecsui 0.9.0-alpha, built from a commit, and the machine is offline
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that GitHub could not be reached, and why

  @SC-70 @approved @UC-14-2b1c
  Scenario: No alpha is published now
    Given uspecsui 0.9.0-alpha, built from a commit, and the workflow has deleted the release uspecsui-alpha, to make it again
    When the analyst picks Check for Updates in the Manage menu
    Then a notification says that no alpha of uspecsui is published now, and to check again later
