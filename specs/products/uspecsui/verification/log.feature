Feature: The log

  @SC-30 @approved @R-3
  Scenario: The log keeps 7 days, and at most 5 MB a day
    Given the folder of the log holds the files of the last 9 days, and the file of today holds nearly 5 MB
    When the analyst opens a specification, and the window writes more than is left of the 5 MB
    Then the files of the 2 oldest days are gone
    And one line says that the log of today has its 5 MB, and no line of today follows it
