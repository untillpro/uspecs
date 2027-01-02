Feature: Start a change

  @SC-151 @approved @UC-23-R1
  Scenario: The worktrees of a change are linked in its folder
    Given the folder of the change shop-142-gift-cards, whose hubs are shop and bank, with no worktree yet
    When the coding agent runs uspecs.py branch for both hubs, with the folder of the change
    Then each hub has a worktree on the branch shop-142-gift-cards, outside the folder
    And .repos/shop and .repos/bank of the folder link to them
    And git status of the working folder lists nothing of .repos/

  @SC-152 @approved @UC-23-R1 @UC-23-4a
  Scenario: A hub that cannot be reached gets no worktree
    Given the folder of the change shop-142-gift-cards, whose hubs are shop and bank, and the repository of bank cannot be reached
    When the coding agent runs uspecs.py branch for bank, with the folder of the change
    Then the command says that the repository of bank cannot be reached, and why, and exits with 1
    And bank has neither a branch nor a worktree of the change, and .repos/ has no link to it
    And the documents of the change are as they were

  @SC-182 @approved @manual @UC-23-main
  Scenario: A change is started
    Given the hub shop, and no change for gift cards
    When the product team asks to start a change, so that guests pay by gift card
    Then the folder of the change is there, named by its ID, with its hubs, why it is wanted, and its outcome in _change.md
    And shop has a branch and a worktree, named by the ID
    And the default branch of shop is as it was
    And the coding agent proposes what to discuss first

  @SC-183 @approved @UC-23-1a
  Scenario: A change is started from an issue
    Given the issue 142 of the issue tracker, on gift cards
    When the product team asks to start a change for the issue 142
    Then the ID of the change has the number 142
    And why it is wanted, and its outcome, are taken from the issue

  @SC-184 @approved @UC-23-2a
  Scenario: The team goes on with a change that is there
    Given the change shop-142-gift-cards
    When the product team asks to start a change for gift cards, and then to go on with the one that is there
    Then no other change is made

  @SC-185 @approved @UC-23-2b
  Scenario: The team wants another change for something similar
    Given the change shop-142-gift-cards
    When the product team asks to start a change for gift cards as presents, and says how it differs from the one that is there
    Then a second change is there, with a folder and an ID of its own

  @SC-186 @approved @UC-23-3a
  Scenario: Why a change is wanted is not clear
    Given no change for gift cards
    When the product team asks to start a change for gift cards, and does not say why
    Then the coding agent proposes why it is wanted, and its outcome, in a sentence each
    And _change.md has what the team says is right
