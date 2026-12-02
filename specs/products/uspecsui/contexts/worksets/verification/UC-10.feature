Feature: Manage the worksets

  @SC-17 @approved @UC-10-main
  Scenario: A click on a workset shows it, and a click again the whole tree
    Given the workset Payments holds shop:UC-3 and the context shop:contexts/payment, and Starred only is on
    When the analyst clicks Payments on the bar of the tree
    Then the tree shows UC-3 and the whole of payment, and Starred only is off
    And a click on Payments again shows the whole tree

  @SC-18 @approved @UC-10-1a
  Scenario: + makes a workset of the starred items
    Given the analyst starred shop:UC-3 and shop:UC-4
    When the analyst makes a workset named Checkout, on the bar
    Then Checkout is last on the bar, holds UC-3 and UC-4, and is shown
    And Starred is empty

  @SC-19 @approved @UC-10-1b
  Scenario: The right click adds the item open
    Given the page of shop:UC-5 is open, and the workset Checkout does not hold it
    When the analyst picks Add UC-5 in the menu of a right click on Checkout
    Then Checkout holds UC-5

  @SC-20 @approved @UC-10-1c
  Scenario: A workset renamed with a name taken replaces the other
    Given the worksets Checkout and Payments on the bar
    When the analyst renames Checkout to Payments
    Then one workset is named Payments, where Checkout was, with the items of Checkout

  @SC-21 @approved @UC-10-1d
  Scenario: Deleting a workset keeps its items
    Given the workset Checkout holds shop:UC-3
    When the analyst deletes Checkout
    Then no workset is named Checkout, and shop:UC-3 is still in the tree
