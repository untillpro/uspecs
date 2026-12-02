Feature: Read the log

  @SC-24 @approved @UC-12-main
  Scenario: Output shows the lines of this run, live
    Given a window opened on a hub, and another window that writes to the same log
    When the analyst opens Output
    Then it shows the lines of this window since it started, its first line with its version, its folder, and its repo
    And a line that the window writes shows within a second

  @SC-25 @approved @UC-12-1a
  Scenario: Open Log Folder
    When the analyst picks Open Log Folder in the Manage menu
    Then the file manager shows the folder of the log, with a file a day

  @SC-26 @approved @UC-12-2a
  Scenario: Copy, for a report
    Given Output shows the errors of today
    When the analyst clicks Copy
    Then the clipboard holds the version of uspecsui and the folder of the window, then the errors shown
