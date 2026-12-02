Feature: Star an item

  @SC-15 @approved @UC-9-main
  Scenario: A star on a row stars the item
    Given the tree shows the product shop, with nothing starred
    When the analyst clicks the star on the row of shop:UC-3
    Then Starred holds UC-3, and its row shows a filled star

  @SC-16 @approved @UC-9-1a
  Scenario: Starred only shows a starred group whole
    Given the analyst starred shop:UC-3 and the topic shop:actors/guests
    When the analyst turns Starred only on
    Then the tree shows UC-3 and every actor of actors/guests, with the groups that hold them, and nothing else
