Feature: Fill the cart

  @SC-10 @proposed @UC-ORD-1-main
  Scenario: A guest adds two articles
    Given a menu with Tomato Soup at € 6.00 and Cheesecake at € 5.50
    When the guest adds one of each
    Then the cart holds both, and its total is € 11.50

  @SC-11 @proposed @UC-ORD-1-1a
  Scenario: The kiosk asks for the order type first
    Given the kiosk shows its start screen
    When the guest chooses to take away
    Then the kiosk shows the menu
    And the order type of the cart is to take away
