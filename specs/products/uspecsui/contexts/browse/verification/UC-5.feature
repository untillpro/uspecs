Feature: Search the product shown

  @SC-10 @approved @UC-5-main
  Scenario: Names filters the tree in place
    Given the tree shows the product shop
    When the analyst types pay in the search, by Names
    Then the tree shows only the items whose ID or name holds pay, under the groups that lead to them, open, with the count of the rows

  @SC-11 @approved @UC-5-1a
  Scenario: Contents finds the lines that match
    Given the tree shows the product shop
    When the analyst types kitchen in the search, by Contents
    Then each item whose text holds kitchen shows with its lines that match under it
    And the box counts the matches in the items, as 8 in 4 items
