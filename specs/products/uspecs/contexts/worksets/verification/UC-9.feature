Feature: Star an item

  @SC-15 @approved @implemented @UC-9-main
  Scenario: A star on a row stars the item
    Given the tree shows the product shop, with nothing starred
    When the analyst clicks the star on the row of shop:UC-3
    Then Starred holds UC-3, and its row shows a filled star

  @SC-16 @approved @implemented @UC-9-1a
  Scenario: Starred only shows a starred group whole
    Given the analyst starred shop:UC-3 and the topic shop:actors/guests
    When the analyst turns Starred only on
    Then the tree shows UC-3 and every actor of actors/guests, with the groups that hold them, and nothing else

  @SC-58 @approved @implemented @UC-9-main @UC-9-1a
  Scenario: A star on the head of a section stars it whole
    Given the specifications hub shop, with nothing starred, and the projects ordering-backend and ordering-devops
    When the analyst clicks the star on the head of Projects, then turns Starred only on
    Then the tree shows Projects with ordering-backend and ordering-devops, each whole, and nothing of Products, the Library, or Deliverables
    And a project added to the specifications hub later shows under Projects too

  @SC-134 @approved @implemented @UC-9-main @UC-9-1a
  Scenario: A star on a repository stars it whole
    Given the specifications hub shop, with the repository kitchen, of the projects kitchen-web and kitchen-devops, and the repository shop, of the projects ordering-backend and ordering-devops
    When the analyst clicks the star of kitchen, and that of ordering-backend, then turns Starred only on
    Then the tree shows kitchen with kitchen-devops and kitchen-web, and shop with ordering-backend alone
    And a project added to kitchen later shows under it too
