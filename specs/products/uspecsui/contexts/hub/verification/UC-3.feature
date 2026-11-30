Feature: List a specification

  @SC-6 @approved @UC-3-main @R-1 @R-4
  Scenario: The items are listed as check.py counts them
    Given a product for which check.py reports 98 items and 0 errors
    When the analyst runs uspecsui --list on it
    Then the terminal shows its items by kind, 98 in all, and 0 problems
    And the terminal is free once they are printed
